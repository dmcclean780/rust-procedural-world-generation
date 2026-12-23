use egui::{ColorImage, TextureHandle, TextureOptions};

use crate::engine::{Tile, world::World};

pub struct Viewport {
    pub width_pixels: usize,
    pub height_pixels: usize,
    pub width_tiles: usize,
    pub height_tiles: usize,
    pub scale: usize, // pixels per tile
    pub texture: Option<TextureHandle>,
    pub offset_x: isize,      // pixels
    pub offset_y: isize,      // pixels
    pub buffer_chunks: usize, // number of chunks to buffer around the viewport
}

impl Viewport {
    pub fn new(
        width_pixels: usize,
        height_pixels: usize,
        scale: usize,
        buffer_chunks: usize,
    ) -> Self {
        let width_tiles = width_pixels / scale;
        let height_tiles = height_pixels / scale;
        Self {
            width_pixels,
            height_pixels,
            width_tiles,
            height_tiles,
            scale,
            texture: None,
            offset_x: 0,
            offset_y: 0,
            buffer_chunks,
        }
    }

    /// Texels in the tile texture: every tile any view pixel can touch, including partial
    /// tiles on both edges when the offset isn't tile-aligned.
    pub fn texture_size(&self) -> [usize; 2] {
        [
            self.width_pixels.div_ceil(self.scale) + 1,
            self.height_pixels.div_ceil(self.scale) + 1,
        ]
    }

    pub fn init_texture(&mut self, ctx: &egui::Context) {
        if self.texture.is_none() {
            let empty = ColorImage::filled(self.texture_size(), egui::Color32::BLACK);
            self.texture = Some(ctx.load_texture("viewport_image", empty, TEXTURE_OPTIONS));
        }
    }

    /// The world tile under a viewport pixel. Floor division keeps tiles `scale` pixels wide
    /// on both sides of the origin.
    pub fn screen_to_tile(&self, pixel_x: isize, pixel_y: isize) -> (isize, isize) {
        let scale = self.scale as isize;
        (
            (pixel_x + self.offset_x).div_euclid(scale),
            (pixel_y + self.offset_y).div_euclid(scale),
        )
    }

    /// One RGBA texel per visible tile, row-major, starting at the tile under pixel (0, 0).
    /// Each chunk is looked up once per row it covers, not once per tile.
    pub fn render_tiles<T: Tile>(&self, world: &World<T>) -> Vec<u8> {
        let [tex_w, tex_h] = self.texture_size();
        let (origin_x, origin_y) = self.screen_to_tile(0, 0);
        let (cw, ch) = (world.chunk_width as isize, world.chunk_height as isize);
        let mut buffer = vec![0u8; tex_w * tex_h * 4];
        for row in 0..tex_h {
            let y = origin_y + row as isize;
            let local_y = y.rem_euclid(ch) as usize;
            let mut col = 0;
            while col < tex_w {
                let x = origin_x + col as isize;
                let local_x = x.rem_euclid(cw) as usize;
                let run = (world.chunk_width - local_x).min(tex_w - col);
                let chunk = world.get(&(x.div_euclid(cw) as i32, y.div_euclid(ch) as i32));
                for k in 0..run {
                    let tile = chunk.map_or(T::EMPTY, |c| c.tiles[local_y * c.width + local_x + k]);
                    let mut color = tile.rgba();
                    color[3] = shade(color, x + k as isize, y);
                    let i = (row * tex_w + col + k) * 4;
                    buffer[i..i + 4].copy_from_slice(&color);
                }
                col += run;
            }
        }
        buffer
    }

    pub fn set_texture_from_world<T: Tile>(&mut self, ui: &egui::Ui, world: &World<T>) {
        let image =
            ColorImage::from_rgba_unmultiplied(self.texture_size(), &self.render_tiles(world));
        match &mut self.texture {
            Some(texture) => texture.set(image, TEXTURE_OPTIONS),
            None => {
                self.texture = Some(
                    ui.ctx()
                        .load_texture("viewport_image", image, TEXTURE_OPTIONS),
                )
            }
        }
    }

    /// Draw the tile texture into `rect`: `scale` points per texel, shifted by the offset's
    /// sub-tile remainder and clipped to the view.
    pub fn paint(&self, ui: &egui::Ui, rect: egui::Rect) {
        let Some(texture) = &self.texture else {
            return;
        };
        let s = self.scale as isize;
        let shift = egui::vec2(
            self.offset_x.rem_euclid(s) as f32,
            self.offset_y.rem_euclid(s) as f32,
        );
        let [tw, th] = self.texture_size();
        let size = egui::vec2((tw * self.scale) as f32, (th * self.scale) as f32);
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        ui.painter_at(rect).image(
            texture.id(),
            egui::Rect::from_min_size(rect.min - shift, size),
            uv,
            egui::Color32::WHITE,
        );
    }
}

/// Nearest-neighbour scaling keeps each tile a crisp `scale`x`scale` block.
const TEXTURE_OPTIONS: TextureOptions = TextureOptions::NEAREST;

/// Per-tile alpha in 180..=255, a cheap deterministic hash so flat areas look grainy.
fn shade(rgba: [u8; 4], x: isize, y: isize) -> u8 {
    let hash = (x as u32).wrapping_mul(374761393)
        ^ (y as u32).wrapping_mul(668265263)
        ^ u32::from_le_bytes(rgba).wrapping_mul(362437);
    180 + (hash % 76) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sims::falling_sand::{Element, Particle};

    /// The per-pixel renderer the app used before tile-resolution textures: the reference
    /// the new renderer must match exactly.
    fn reference_pixels<T: Tile>(v: &Viewport, world: &World<T>) -> Vec<u8> {
        let mut buffer = vec![0u8; v.width_pixels * v.height_pixels * 4];
        for py in 0..v.height_pixels {
            for px in 0..v.width_pixels {
                let (tx, ty) = v.screen_to_tile(px as isize, py as isize);
                let tile = world.tile(tx, ty).unwrap_or(T::EMPTY);
                let mut color = tile.rgba();
                color[3] = shade(color, tx, ty);
                let i = (py * v.width_pixels + px) * 4;
                buffer[i..i + 4].copy_from_slice(&color);
            }
        }
        buffer
    }

    /// Scale the tile texture up the way the GPU draws it: shifted left/up by the offset's
    /// sub-tile remainder, `scale` pixels per texel, clipped to the view.
    fn upscale(v: &Viewport, texels: &[u8]) -> Vec<u8> {
        let [tw, _] = v.texture_size();
        let s = v.scale as isize;
        let (sx, sy) = (v.offset_x.rem_euclid(s), v.offset_y.rem_euclid(s));
        let mut out = vec![0u8; v.width_pixels * v.height_pixels * 4];
        for py in 0..v.height_pixels {
            for px in 0..v.width_pixels {
                let (cx, cy) = ((px as isize + sx) / s, (py as isize + sy) / s);
                let src = (cy as usize * tw + cx as usize) * 4;
                let dst = (py * v.width_pixels + px) * 4;
                out[dst..dst + 4].copy_from_slice(&texels[src..src + 4]);
            }
        }
        out
    }

    /// A world with a recognisable pattern across four chunks, including negative ones.
    fn patterned_world() -> World<Particle> {
        let mut w: World<Particle> = World::new(4, 4, 1, 1);
        for (cx, cy) in [(-1, -1), (0, -1), (-1, 0), (1, 0), (0, 1)] {
            w.get_or_create_chunk(cx, cy);
        }
        let kinds = [
            Element::Sand,
            Element::Stone,
            Element::Water,
            Element::Empty,
        ];
        for y in -4..8 {
            for x in -4..8 {
                w.set_tile(x, y, kinds[(x * 7 + y * 3).rem_euclid(4) as usize]);
            }
        }
        w
    }

    #[test]
    fn tile_texture_matches_per_pixel_rendering_at_any_offset() {
        let world = patterned_world();
        for (w, h, scale) in [(20, 12, 4), (21, 13, 4), (9, 7, 3)] {
            for (ox, oy) in [(0, 0), (-4, 0), (-5, -3), (3, 6), (-17, 9), (1, -1)] {
                let mut v = Viewport::new(w, h, scale, 0);
                v.offset_x = ox;
                v.offset_y = oy;
                assert_eq!(
                    upscale(&v, &v.render_tiles(&world)),
                    reference_pixels(&v, &world),
                    "view {w}x{h} scale {scale} offset ({ox},{oy})"
                );
            }
        }
    }

    #[test]
    fn negative_offset_renders_each_tile_exactly_scale_pixels_wide() {
        let mut world: World<Particle> = World::new(4, 4, 1, 1);
        world.get_or_create_chunk(-1, 0);
        world.set_tile(-1, 0, Element::Stone);
        let mut viewport = Viewport::new(8, 4, 4, 0);
        viewport.offset_x = -4;
        let pixels = upscale(&viewport, &viewport.render_tiles(&world));
        for x in 0..8 {
            let expected = if x < 4 {
                Element::Stone
            } else {
                Element::Empty
            }
            .rgba();
            assert_eq!(&pixels[x * 4..x * 4 + 3], &expected[..3], "pixel {x}");
        }
    }

    #[test]
    fn texture_covers_partial_tiles_on_both_edges() {
        assert_eq!(Viewport::new(1280, 720, 4, 0).texture_size(), [321, 181]);
        assert_eq!(Viewport::new(21, 13, 4, 0).texture_size(), [7, 5]);
    }
}
