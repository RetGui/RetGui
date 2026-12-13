pub mod image;
mod presentation;
mod render_context;
pub mod text;

use std::sync::Arc;

use peniko::kurbo::Affine;

use retgui_primitives::geometry::Rectangle;
use retgui_primitives::{Color, ImageSource};

use retgui_resource_manager::ResourceManager;

use vello_common::TextureId;
use vello_common::draw::{FillDraw, Layer, StrokeDraw};
use vello_common::reset::ResetOptions;

use vello_gpu::{
    ClearSettings, RenderOptions, RenderTarget, Renderer as VelloRenderer, Resources, Scene, TargetInit,
    TextureBindings,
};

use wgpu::{CurrentSurfaceTexture, TextureFormat};

use winit::window::Window;

use crate::TextDraw;
use crate::image_cache::ImageCache;
use crate::redraw::request_redraw;
use crate::render_list::RenderList;
use crate::renderer::Renderer;
use crate::vello_draw::VelloScene;
use crate::vello_gpu::image::upload_image;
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
    render_options: RenderOptions<'static>,

    images: ImageCache,

    window: Arc<dyn Window>,

    texture_bindings: TextureBindings,
    frame_textures: Vec<TextureId>,
    presentation: presentation::WindowPresentation,
}

fn background(list: &RenderList, color: Color) -> (RenderOptions<'static>, Option<Color>) {
    let mut options = RenderOptions::default();
    if list.needs_backdrop || color.components[3] != 1.0 || color != Color::from(color.to_rgba8()) {
        (options, Some(color))
    } else {
        options.target_init = TargetInit::Clear(ClearSettings::Viewport { color });
        (options, None)
    }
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

        for id in self.frame_textures.drain(..) {
            self.texture_bindings.remove(id);
        }

        // Get the RenderSurface (surface + config)
        let surface = &render_state.surface;

        let (_renderer, resources) = self.renderers[surface.dev_id].as_mut().unwrap();
        let device_handle = &self.context.devices[surface.dev_id];

        let resolve_image = |source: &ImageSource| {
            self.images.resolve(source, &resource_manager, |id, image| {
                let id = TextureId(id);
                let texture = upload_image(device_handle, &mut self.texture_bindings, id, image)?;
                if matches!(source, ImageSource::Frame(_)) {
                    self.frame_textures.push(id);
                }
                Some(texture)
            })
        };
        let (options, backdrop) = background(render_list, self.surface_clear_color);
        self.render_options = options;
        self.scene
            .replay(render_list, resources, backdrop, &window, resolve_image);

        self.images.finish_frame(|id| {
            self.texture_bindings.remove(TextureId(id));
        });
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
                self.render_options,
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
            render_options: RenderOptions::default(),
            images: ImageCache::default(),
            window: window.clone(),
            texture_bindings: Default::default(),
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
}

fn present_mode_for_vsync(enabled: bool) -> wgpu::PresentMode {
    if enabled {
        wgpu::PresentMode::AutoVsync
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}

impl VelloScene for Scene {
    type Resources = Resources;

    fn size(&self) -> (u16, u16) {
        (self.width(), self.height())
    }

    fn fill(&mut self, draw: FillDraw<'_>) {
        self.fill(draw);
    }

    fn stroke(&mut self, draw: StrokeDraw<'_>) {
        self.stroke(draw);
    }

    fn push_layer(&mut self, layer: Layer<'_>, transform: Affine) {
        self.push_layer(layer, transform);
    }

    fn pop_layer(&mut self) {
        self.pop_layer();
    }

    fn text(&mut self, draw: &TextDraw, resources: &mut Resources, window: &Rectangle) {
        draw_text(draw, self, resources, window);
    }
}
