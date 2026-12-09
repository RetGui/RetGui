pub mod image;
mod render_context;
mod presentation;
pub mod text;

use std::collections::HashSet;
use std::sync::Arc;

use kurbo::{Affine, Stroke};

use peniko::kurbo::Shape;
use peniko::{BlendMode, Compose, Fill, Mix};

use retgui_primitives::Color;
use retgui_primitives::geometry::{Rectangle, TOLERANCE};

use retgui_resource_manager::ResourceManager;

use vello_common::filter_effects::{Filter, FilterFunction};
use vello_common::reset::ResetOptions;
use vello_common::{TextureId, kurbo, peniko};

use vello_gpu::{ClearSettings, RenderOptions, RenderTarget, Renderer as VelloRenderer, Resources, Scene, TargetInit, TextureBindings};

use wgpu::{CurrentSurfaceTexture, TextureFormat};

use winit::window::Window;

use crate::RenderCommand;
use crate::helpers::brush_to_paint;
use crate::redraw::request_redraw;
use crate::render_command::{BoxShadowCmd, DrawCircleCmd, DrawCircleOutlineCmd, DrawRectCmd, DrawRectOutlineCmd, FillBezPathCmd, PushLayerCmd, StrokeBezPathCmd};
use crate::render_list::RenderList;
use crate::renderer::Renderer;
use crate::resource_mapper::{RendererResourceId, ResourceMapper};
#[cfg(feature = "video")]
use crate::vello_gpu::image::draw_image_frame;
use crate::vello_gpu::image::{draw_image, upload_image};
use crate::vello_gpu::render_context::{RenderContext, RenderSurface, create_vello_renderer};
use crate::vello_gpu::text::draw_text;

pub struct ActiveRenderState {
    // The fields MUST be in this order, so that the surface is dropped before the window
    surface: RenderSurface<'static>,
    window_width: f32,
    window_height: f32,
}

// This enum is only a few hundred bytes.
#[allow(clippy::large_enum_variant)]
enum RenderState {
    Active(ActiveRenderState),
    Suspended,
}

pub struct VelloGpuRenderer {
    // The vello RenderContext which is a global context that lasts for the
    // lifetime of the application
    context: RenderContext,

    // An array of renderers, one per wgpu device
    renderers: Vec<Option<(VelloRenderer, Resources)>>,

    // State for our example where we store the winit Window and the wgpu Surface
    state: RenderState,

    // A vello Scene which is a data structure which allows one to build up a
    // description a scene to be drawn (with paths, fills, images, text, etc.)
    // which is then passed to a renderer for rendering
    scene: Scene,
    surface_clear_color: Color,

    resource_mapper: ResourceMapper,
    resources_seen: HashSet<RendererResourceId>,

    window: Arc<dyn Window>,

    texture_bindings: TextureBindings,
    #[cfg(feature = "video")]
    frame_textures: Vec<TextureId>,
    presentation: presentation::WindowPresentation,

}

impl Renderer for VelloGpuRenderer {
    fn surface_width(&self) -> f32 {
        match &self.state {
            RenderState::Active(active_render_state) => active_render_state.window_width,
            RenderState::Suspended => 0.0,
        }
    }

    fn surface_height(&self) -> f32 {
        match &self.state {
            RenderState::Active(active_render_state) => active_render_state.window_height,
            RenderState::Suspended => 0.0,
        }
    }

    fn resize_surface(&mut self, width: f32, height: f32) {
        let render_state = match &mut self.state {
            RenderState::Active(state) => state,
            _ => return,
        };
        render_state.window_height = height;
        render_state.window_width = width;
        self.context
            .resize_surface(&mut render_state.surface, width as u32, height as u32);
        self.scene.reset_with(ResetOptions {
            size: Some((width as u16, height as u16)),
            ..Default::default()
        });
    }

    fn surface_set_clear_color(&mut self, color: Color) {
        self.surface_clear_color = color;
    }

    fn set_vsync(&mut self, enabled: bool) {
        let render_state = match &mut self.state {
            RenderState::Active(state) => state,
            RenderState::Suspended => return,
        };

        render_state.surface.config.present_mode = present_mode_for_vsync(enabled);
        self.context.configure_surface(&render_state.surface);
        crate::redraw::request_redraw(&self.window);
    }

    fn prepare(&mut self, render_list: &mut RenderList, resource_manager: Arc<ResourceManager>, window: Rectangle) {
        let render_state = match &mut self.state {
            RenderState::Active(state) => state,
            _ => panic!("!!!"),
        };

        self.resources_seen.clear();
        #[cfg(feature = "video")]
        for id in self.frame_textures.drain(..) {
            self.texture_bindings.remove(id);
        }

        // Get the RenderSurface (surface + config)
        let surface = &render_state.surface;

        self.scene.set_transform(Affine::IDENTITY);

        let (_renderer, resources) = self.renderers[surface.dev_id].as_mut().unwrap();
        let device_handle = &self.context.devices[surface.dev_id];

        for command in render_list.commands() {
            match command {
                RenderCommand::DrawCircle(cmd) => draw_circle(&mut self.scene, cmd),
                RenderCommand::DrawCircleOutline(cmd) => draw_circle_outline(&mut self.scene, cmd),
                RenderCommand::DrawRect(cmd) => draw_rect(&mut self.scene, cmd),
                RenderCommand::DrawRectOutline(cmd) => draw_rect_outline(&mut self.scene, cmd),
                RenderCommand::DrawImage(cmd) => {
                    if let Some(resource_id) = upload_image(
                        cmd,
                        resource_manager.clone(),
                        &mut self.resource_mapper,
                        &mut self.texture_bindings,
                        device_handle,
                    ) {
                        draw_image(cmd, &mut self.scene, resource_manager.clone(), resource_id);
                    }

                    // Track the resources used.
                    if let Some(resource) = self.resource_mapper.get(&cmd.resource_id) {
                        self.resources_seen.insert(resource);
                    }
                }
                #[cfg(feature = "video")]
                RenderCommand::DrawImageFrame(cmd) => {
                    let id = TextureId(u64::MAX - self.frame_textures.len() as u64);
                    if draw_image_frame(cmd, &mut self.scene, id, &mut self.texture_bindings, device_handle).is_some() {
                        self.frame_textures.push(id);
                    }
                }
                RenderCommand::DrawText(cmd) => {
                    draw_text(cmd, &mut self.scene, resources, &window);
                }
                RenderCommand::PushLayer(cmd) => {
                    push_layer(cmd, &mut self.scene);
                }
                RenderCommand::PopLayer => {
                    pop_layer(&mut self.scene);
                }
                RenderCommand::FillBezPath(cmd) => {
                    draw_filled_bez_path(cmd, &mut self.scene);
                }
                RenderCommand::StrokeBezPath(cmd) => {
                    draw_stroked_bez_path(cmd, &mut self.scene);
                }
                RenderCommand::BoxShadowCmd(cmd) => draw_box_shadow(&mut self.scene, cmd),
            }
        }

        let has_unseen_resources = self
            .resource_mapper
            .get_all_renderer_resource_ids()
            .any(|resource_id| !self.resources_seen.contains(resource_id));
        if has_unseen_resources {
            Self::delete_unseen_resources(
                &mut self.resources_seen,
                &mut self.texture_bindings,
                &mut self.resource_mapper,
            );
        }
    }

    fn submit_frame(&mut self, synchronize_with_window: bool) -> Option<crate::renderer::Presentation> {
        self.presentation.begin_frame(synchronize_with_window);
        self.submit();
        self.presentation.finish_frame()
    }

    fn submit(&mut self) {
        let render_state = match &mut self.state {
            RenderState::Active(state) => state,
            _ => panic!("Todo: Handle a suspended render state."),
        };

        // Get the RenderSurface (surface + config)
        let surface = &render_state.surface;

        // Get the window size
        let _width = surface.config.width;
        let _height = surface.config.height;

        // Get a handle to the device
        let device_handle = &self.context.devices[surface.dev_id];

        self.presentation.configure(surface);

        // Get the surface's texture
        let surface_texture = match surface.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            CurrentSurfaceTexture::Outdated => {
                self.context.configure_surface(surface);
                request_redraw(&self.window);
                self.scene.reset();
                return;
            }
            CurrentSurfaceTexture::Suboptimal(current_surface) => {
                // We must drop the current surface before configuring a new one.
                // This bug only happens on Cosmic currently: https://github.com/gfx-rs/wgpu/issues/9360
                // https://github.com/gfx-rs/wgpu/blob/bfa9aff16046e7e248e58129369d4bffeeb33d8d/examples/standalone/02_hello_window/src/main.rs#L91
                drop(current_surface);
                self.context.configure_surface(surface);
                request_redraw(&self.window);
                self.scene.reset();
                return;
            }
            CurrentSurfaceTexture::Occluded | CurrentSurfaceTexture::Timeout => {
                request_redraw(&self.window);
                self.scene.reset();
                return;
            }
            CurrentSurfaceTexture::Lost => panic!("Surface was lost"),
            CurrentSurfaceTexture::Validation => {
                panic!("Validation error getting surface")
            }
        };

        let mut encoder = device_handle
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Vello Render to Surface pass"),
            });
        let texture_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut options = RenderOptions::default();
        options.target_init = TargetInit::Clear(ClearSettings::Viewport {
            color: self.surface_clear_color,
        });

        let (renderer, resources) = self.renderers[surface.dev_id].as_mut().unwrap();
        renderer
            .render(
                &self.scene,
                resources,
                &mut encoder,
                RenderTarget {
                    view: &texture_view,
                    depth_view: None,
                },
                &self.texture_bindings,
                options,
            )
            .unwrap();

        device_handle.queue.submit([encoder.finish()]);

        /*
            This has to be called before present. Current only works on Wayland.
            https://github.com/gfx-rs/wgpu/blob/bfa9aff16046e7e248e58129369d4bffeeb33d8d/examples/standalone/02_hello_window/src/main.rs#L144
            It throttles the redraw event to the compositor refresh rate, but still allows for other events to be processed.
            TODO: Don't call this when the F3 menu is enabled / VSync is off.
        */
        self.window.pre_present_notify();

        // Queue the texture to be presented on the surface
        self.presentation.present(&device_handle.queue, surface_texture);

        self.scene.reset();
    }
}

impl VelloGpuRenderer {
    pub(crate) async fn new(window: Arc<dyn Window>) -> VelloGpuRenderer {
        // Create a vello Surface
        let surface_size = window.surface_size();

        let width = surface_size.width.max(1);
        let height = surface_size.height.max(1);

        let mut vello_renderer = VelloGpuRenderer {
            context: RenderContext::new(),
            renderers: vec![],
            state: RenderState::Suspended,
            scene: Scene::new(width as u16, height as u16),
            surface_clear_color: Color::WHITE,
            resource_mapper: ResourceMapper::new(),
            resources_seen: HashSet::with_capacity(20),
            window: window.clone(),
            texture_bindings: Default::default(),
            #[cfg(feature = "video")]
            frame_textures: Vec::new(),
            presentation: Default::default(),
        };

        let surface = vello_renderer
            .context
            .create_surface(
                window.clone(),
                width,
                height,
                present_mode_for_vsync(true),
                #[cfg(feature = "vello_gpu_renderer_webgl")]
                TextureFormat::Rgba8Unorm,
                #[cfg(not(feature = "vello_gpu_renderer_webgl"))]
                TextureFormat::Bgra8Unorm,
            )
            .await;

        // Create a vello Renderer for the surface (using its device id)
        vello_renderer
            .renderers
            .resize_with(vello_renderer.context.devices.len(), || None);
        vello_renderer.renderers[0].get_or_insert_with(|| create_vello_renderer(&vello_renderer.context, &surface));

        // Save the Window and Surface to a state variable
        vello_renderer.state = RenderState::Active(ActiveRenderState {
            surface,
            window_width: width as f32,
            window_height: height as f32,
        });

        vello_renderer
    }

    pub(crate) fn delete_unseen_resources(
        resources_seen: &mut HashSet<RendererResourceId>,
        texture_bindings: &mut TextureBindings,
        resource_mapper: &mut ResourceMapper,
    ) {
        resource_mapper.resources.retain(|_key, value| {
            if resources_seen.contains(value) {
                true
            } else {
                texture_bindings.remove(TextureId(value.0));

                false
            }
        });
    }
}

fn present_mode_for_vsync(enabled: bool) -> wgpu::PresentMode {
    if enabled {
        wgpu::PresentMode::AutoVsync
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}

fn draw_circle(scene: &mut Scene, cmd: &DrawCircleCmd) {
    scene.set_transform(cmd.transform);
    scene.reset_paint_transform();
    scene.set_paint(brush_to_paint(cmd.circle.bounding_box(), &cmd.brush));
    scene.fill_path(&cmd.circle.to_kurbo().to_path(TOLERANCE));
}

fn draw_rect(scene: &mut Scene, cmd: &DrawRectCmd) {
    scene.set_transform(cmd.transform);
    scene.reset_paint_transform();
    scene.set_paint(brush_to_paint(cmd.rect, &cmd.brush));
    scene.fill_rect(&cmd.rect.to_kurbo());
}

fn draw_box_shadow(scene: &mut Scene, cmd: &BoxShadowCmd) {
    let radius = cmd.box_shadow.blur_radius / 2.0;
    let filter = Some(Filter::from_function(FilterFunction::Blur {
        radius: cmd.box_shadow.blur_radius as f32,
    }));

    if cmd.box_shadow.inset {
        scene.set_transform(cmd.transform);

        let mut clip_path = kurbo::BezPath::new();
        let outline_rect = cmd.box_shadow.border_box.expand((radius * 3.0) as f32).to_kurbo();
        clip_path.extend(&outline_rect.to_path(0.1));
        clip_path.extend(&cmd.box_shadow.path);
        scene.push_layer(Some(&cmd.box_shadow.outline), None, None, None, filter);
        scene.set_fill_rule(Fill::EvenOdd);
        scene.set_paint(cmd.box_shadow.color);
        scene.fill_path(&clip_path);
        scene.pop_layer();
        scene.set_fill_rule(Fill::NonZero);
    } else {
        scene.push_layer(
            None,
            Some(BlendMode::new(Mix::Normal, Compose::SrcOver)),
            None,
            None,
            filter,
        );

        scene.set_transform(cmd.transform * Affine::translate(cmd.box_shadow.offset));
        scene.set_paint(cmd.box_shadow.color);
        scene.fill_path(&cmd.box_shadow.path);
        scene.set_transform(cmd.transform);

        scene.set_blend_mode(BlendMode::new(Mix::Normal, Compose::DestOut));
        scene.set_paint(Color::WHITE);
        scene.fill_path(&cmd.box_shadow.outline);
        scene.set_blend_mode(BlendMode::new(Mix::Normal, Compose::SrcOver));

        scene.pop_layer();
    }
}

fn draw_circle_outline(scene: &mut Scene, cmd: &DrawCircleOutlineCmd) {
    scene.set_transform(cmd.transform);
    scene.reset_paint_transform();
    scene.set_stroke(Stroke::new(cmd.thickness as f64));
    scene.set_paint(brush_to_paint(cmd.circle.bounding_box(), &cmd.outline_brush));
    scene.stroke_path(&cmd.circle.to_kurbo().to_path(TOLERANCE));
}

fn draw_rect_outline(scene: &mut Scene, cmd: &DrawRectOutlineCmd) {
    scene.set_transform(cmd.transform);
    scene.reset_paint_transform();
    scene.set_stroke(Stroke::new(cmd.thickness));
    scene.set_paint(brush_to_paint(cmd.rect, &cmd.outline_brush));
    scene.stroke_rect(&cmd.rect.to_kurbo());
}

fn push_layer(cmd: &PushLayerCmd, scene: &mut Scene) {
    match cmd {
        PushLayerCmd::BezPath(path, transform) => {
            scene.set_transform(*transform);
            scene.push_layer(Some(path), None, None, None, None);
        }
        PushLayerCmd::Rect(rect, transform) => {
            scene.set_transform(*transform);
            let clip_path = &rect.to_kurbo().into_path(0.1);
            scene.push_layer(Some(clip_path), None, None, None, None);
        }
    };
}

fn pop_layer(scene: &mut Scene) {
    scene.pop_layer();
}

fn draw_filled_bez_path(cmd: &FillBezPathCmd, scene: &mut Scene) {
    scene.set_transform(cmd.transform);
    scene.reset_paint_transform();
    scene.set_paint(brush_to_paint(
        Rectangle::from_kurbo(cmd.path.bounding_box()),
        &cmd.brush,
    ));
    scene.fill_path(&cmd.path);
}

fn draw_stroked_bez_path(cmd: &StrokeBezPathCmd, scene: &mut Scene) {
    scene.set_transform(cmd.transform);
    scene.reset_paint_transform();
    scene.set_paint(brush_to_paint(
        Rectangle::from_kurbo(cmd.path.bounding_box()),
        &cmd.brush,
    ));
    scene.stroke_path(&cmd.path);
}
