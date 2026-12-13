use glifo::Glyph;
use retgui_primitives::geometry::Rectangle;
use vello_gpu::{Resources, Scene};

use crate::{TextDraw, helpers};

pub(crate) fn draw_text(cmd: &TextDraw, scene: &mut Scene, resources: &mut Resources, window: &Rectangle) {
    helpers::draw_text(scene, cmd, window, |scene, item, paint, transform| {
        scene
            .glyph_run(resources, &item.font, paint, transform)
            .atlas_cache(cmd.use_glyph_cache)
            .font_size(item.font_size)
            .normalized_coords(&item.normalized_coords)
            .fill_glyphs(item.glyphs.iter().map(|glyph| Glyph {
                id: glyph.id,
                x: glyph.x,
                y: glyph.y,
            }))
            .ok();
    });
}
