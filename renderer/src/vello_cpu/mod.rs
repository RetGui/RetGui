pub mod image;
pub mod text;

use std::num::{NonZero, NonZeroU32};
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use image::upload_image;

use peniko::Color;
use peniko::kurbo::Affine;

use retgui_primitives::ImageSource;
use retgui_primitives::geometry::Rectangle;

use retgui_resource_manager::ResourceManager as RetGuiResourceManager;

use softbuffer::Buffer;

use text::draw_text;

use vello_common::draw::{FillDraw, Layer, StrokeDraw};
use vello_common::reset::ResetOptions;

use vello_cpu::{Pixmap, RenderContext, Resources};

use winit::window::Window;

use crate::TextDraw;
use crate::helpers::rgba_to_encoded_u32;
use crate::image_cache::ImageCache;
use crate::render_list::RenderList;
use crate::renderer::Renderer;
use crate::screenshot::Screenshot;
use crate::vello_draw::VelloScene;

pub(crate) struct VelloCpuRenderer {
    scene: RenderContext,
    pixmap: Pixmap,
    surface: Option<Surface>,
    clear_color: Color,
    window_width: u16,
    window_height: u16,
    resources: Resources,
    images: ImageCache,
}

pub struct Surface {
    inner_surface: softbuffer::Surface<Arc<dyn Window>, Arc<dyn Window>>,
}

impl Surface {
    // Constructor for the SurfaceWrapper
    pub fn new(window: Arc<dyn Window>) -> Self {
        let context = softbuffer::Context::new(window.clone()).expect("Failed to create softbuffer context");
        Self {
            inner_surface: softbuffer::Surface::new(&context, window.clone()).expect("Failed to create surface"),
        }
    }
}

#[cfg(target_arch = "wasm32")]
unsafe impl Send for Surface {}

// Implement Deref to expose all methods from the inner Surface
impl Deref for Surface {
    type Target = softbuffer::Surface<Arc<dyn Window>, Arc<dyn Window>>;

    fn deref(&self) -> &Self::Target {
        &self.inner_surface
    }
}

// Implement DerefMut to expose mutable methods from the inner Surface
impl DerefMut for Surface {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner_surface
    }
}

impl VelloScene for RenderContext {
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

impl VelloCpuRenderer {
    pub fn new(window: Arc<dyn Window>) -> Self {
        let width = window.surface_size().width as u16;
        let height = window.surface_size().height as u16;

        let render_context = RenderContext::new(width, height);

        let pixmap = Pixmap::new(width, height);

        let mut surface = Surface::new(window.clone());
        surface
            .resize(
                NonZeroU32::new(width as u32).unwrap_or(NonZero::new(1).unwrap()),
                NonZeroU32::new(height as u32).unwrap_or(NonZero::new(1).unwrap()),
            )
            .expect("TODO: panic message");

        Self {
            scene: render_context,
            pixmap,
            surface: Some(surface),
            clear_color: Color::WHITE,
            window_width: width,
            window_height: height,
            resources: Resources::new(),
            images: ImageCache::default(),
        }
    }

    pub fn new_headless(width: u16, height: u16) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        Self {
            scene: RenderContext::new(width, height),
            pixmap: Pixmap::new(width, height),
            surface: None,
            clear_color: Color::WHITE,
            window_width: width,
            window_height: height,
            resources: Resources::new(),
            images: ImageCache::default(),
        }
    }
}

impl Renderer for VelloCpuRenderer {
    fn surface_width(&self) -> f32 {
        self.window_width as f32
    }

    fn surface_height(&self) -> f32 {
        self.window_height as f32
    }

    fn resize_surface(&mut self, width: f32, height: f32) {
        let width = width.max(1.0);
        let height = height.max(1.0);
        self.window_width = width as u16;
        self.window_height = height as u16;
        if let Some(surface) = &mut self.surface {
            surface
                .resize(
                    NonZeroU32::new(width as u32).unwrap(),
                    NonZeroU32::new(height as u32).unwrap(),
                )
                .expect("TODO: panic message");
        }
        self.pixmap = Pixmap::new(self.window_width, self.window_height);
        self.scene.reset_with(ResetOptions {
            size: Some((self.window_width, self.window_height)),
            ..Default::default()
        });
    }

    fn surface_set_clear_color(&mut self, color: Color) {
        self.clear_color = color;
    }

    fn prepare(
        &mut self,
        render_list: &mut RenderList,
        resource_manager: Arc<RetGuiResourceManager>,
        window: Rectangle,
    ) {
        let resolve_image = |source: &ImageSource| self.images.resolve(source, &resource_manager, upload_image);
        self.scene.replay(
            render_list,
            &mut self.resources,
            Some(self.clear_color),
            &window,
            resolve_image,
        );

        self.images.finish_frame(|_| {});
    }

    fn submit(&mut self) {
        self.scene.flush();
        self.scene.render(&mut self.pixmap, &mut self.resources);
        if let Some(surface) = &self.surface {
            let window = Arc::clone(surface.window());
            let buffer = self.copy_pixmap_to_softbuffer(self.pixmap.width() as usize, self.pixmap.height() as usize);

            /*
                This has to be called before present. Current only works on Wayland.
                https://github.com/gfx-rs/wgpu/blob/bfa9aff16046e7e248e58129369d4bffeeb33d8d/examples/standalone/02_hello_window/src/main.rs#L144
                It throttles the redraw event to the compositor refresh rate, but still allows for other events to be processed.
                TODO: Don't call this when the F3 menu is enabled / VSync is off.
            */
            window.pre_present_notify();
            buffer.present().expect("Failed to present buffer");
        }
        self.scene.reset();
    }

    fn screenshot(&self) -> Screenshot {
        Screenshot {
            width: self.pixmap.width(),
            height: self.pixmap.height(),
            pixels: self.pixmap.data_as_u8_slice().to_vec(),
        }
    }
}

impl VelloCpuRenderer {
    fn copy_pixmap_to_softbuffer(
        &mut self,
        width: usize,
        height: usize,
    ) -> Buffer<'_, Arc<dyn Window>, Arc<dyn Window>> {
        let mut buffer = self.surface.as_mut().unwrap().buffer_mut().unwrap();

        let pixmap = &self.pixmap.data_as_u8_slice();

        for offset in 0..(width * height) {
            let red = pixmap[4 * offset];
            let green = pixmap[4 * offset + 1];
            let blue = pixmap[4 * offset + 2];
            let alpha = pixmap[4 * offset + 3];

            buffer[offset] = rgba_to_encoded_u32(red as u32, green as u32, blue as u32, alpha as u32);
        }

        buffer
    }
}
