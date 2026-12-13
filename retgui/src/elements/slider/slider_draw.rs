use retgui_primitives::geometry::borders::CssRoundedRect;
use retgui_primitives::geometry::{TrblRectangle, Vec2};

use retgui_renderer::RenderList;

use crate::elements::slider::slider_element::SliderDirection;
use crate::elements::{ElementData, ElementInternals, SliderInner};
use crate::layout::layout::{CssComputedBorder, draw_borders_generic};
use crate::{Color, NonNegativeF32};

fn border_radius_to_vec_radius(border_radius: [(f32, f32); 4]) -> [Vec2; 4] {
    let br = border_radius;
    [
        Vec2::new(br[0].0 as f64, br[0].1 as f64),
        Vec2::new(br[1].0 as f64, br[1].1 as f64),
        Vec2::new(br[2].0 as f64, br[2].1 as f64),
        Vec2::new(br[3].0 as f64, br[3].1 as f64),
    ]
}

impl SliderInner {
    pub(super) fn draw_track(&mut self, render_list: &mut RenderList, scale_factor: f64) {
        if let Some(track_color) = self.get_track_brush() {
            let mut track = self.element_data().layout.local_box().border_rectangle();

            let range = self.get_max() - self.get_min();
            let normalized_value = if range == 0.0 {
                0.0f32
            } else {
                ((self.get_value() - self.get_min()) / range) as f32
            };

            if self.get_direction() == SliderDirection::Horizontal {
                let width = NonNegativeF32::new(normalized_value * track.width().get()).unwrap();
                track.set_width(width);
            } else {
                let height = NonNegativeF32::new(normalized_value * track.height().get()).unwrap();
                track.set_y(track.bottom() - height.get());
                track.set_height(height);
            }

            // Use the specified border radius or default to the slider's border radius.
            let track_radii = if let Some(br) = self.get_track_border_radius() {
                border_radius_to_vec_radius(br)
            } else {
                border_radius_to_vec_radius(self.style().get_border_radius())
            };

            let css_rounded_rect = CssRoundedRect::new(track.to_kurbo(), [0.0, 0.0, 0.0, 0.0], track_radii);
            let mut computed_border_spec = CssComputedBorder::new(css_rounded_rect);
            computed_border_spec.scale(scale_factor);

            let color_rect = TrblRectangle::new_all(Color::WHITE).to_array();
            draw_borders_generic(render_list, &computed_border_spec, color_rect, track_color);
        }
    }

    pub(super) fn draw_thumb(&mut self, render_list: &mut RenderList, scale_factor: f64) {
        let thumb_rect = self.local_thumb_rect(self.get_value());
        let thumb_background_color = self.get_thumb_brush();

        // Use the specified border radius or default to 50% (a circle).
        let thumb_radii = if let Some(br) = self.get_thumb_border_radius() {
            border_radius_to_vec_radius(br)
        } else {
            let half_size = self.get_thumb_size() / 2.0;
            let half_size = Vec2::new(half_size, half_size);
            [half_size, half_size, half_size, half_size]
        };

        let css_rounded_rect = CssRoundedRect::new(thumb_rect.to_kurbo(), [0.0, 0.0, 0.0, 0.0], thumb_radii);
        let mut computed_border_spec = CssComputedBorder::new(css_rounded_rect);
        computed_border_spec.scale(scale_factor);
        let color_rect = TrblRectangle::new_all(Color::WHITE).to_array();
        draw_borders_generic(render_list, &computed_border_spec, color_rect, thumb_background_color);
    }
}
