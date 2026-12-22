use egui::{ColorImage, TextureHandle, TextureOptions};

use crate::engine::{world::World, Tile};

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

    pub fn init_texture(&mut self, ctx: &egui::Context) {
        if self.texture.is_none() {
            let empty_image = egui::ColorImage::filled(
                [self.width_pixels, self.height_pixels],
                egui::Color32::BLACK,
            );
            self.texture =
                Some(ctx.load_texture("viewport_image", empty_image, TextureOptions::default()));
        }
    }

    /// The world tile under a viewport pixel. Floor division keeps tiles `scale` pixels wide
    /// on both sides of the origin.
    pub fn screen_to_tile(&self, pixel_x: isize, pixel_y: isize) -> (isize, isize) {
        let scale = self.scale as isize;
        ((pixel_x + self.offset_x).div_euclid(scale), (pixel_y + self.offset_y).div_euclid(scale))
    }

    pub fn render_rgba<T: Tile>(&self, world: &World<T>) -> Vec<u8> {
        let mut buffer = vec![0u8; self.width_pixels * self.height_pixels * 4];
        for pixel_y in 0..self.height_pixels {
            for pixel_x in 0..self.width_pixels {
                let (world_tile_x, world_tile_y) =
                    self.screen_to_tile(pixel_x as isize, pixel_y as isize);

                let tile = world.tile(world_tile_x, world_tile_y).unwrap_or(T::EMPTY);
                let mut color = tile.rgba();
                color[3] = shade(color, world_tile_x, world_tile_y);

                let dst_idx = (pixel_y * self.width_pixels + pixel_x) * 4;
                buffer[dst_idx..dst_idx + 4].copy_from_slice(&color);
            }
        }

        buffer
    }

    pub fn set_texture_from_world<T: Tile>(&mut self, ui: &egui::Ui, world: &World<T>) {
        let viewport_pixels = self.render_rgba(world);

        let image = ColorImage::from_rgba_unmultiplied(
            [self.width_pixels, self.height_pixels],
            &viewport_pixels,
        );

        if let Some(texture) = &mut self.texture {
            texture.set(image, egui::TextureOptions::default()); // ✅ update instead of re-allocating
        } else {
            // in case init_texture was never called
            self.texture = Some(ui.ctx().load_texture(
                "viewport_image",
                image,
                TextureOptions::default(),
            ));
        }
    }
}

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
    use crate::sims::falling_sand::SandTile;

    fn rgb_row(viewport: &Viewport, world: &World<SandTile>) -> Vec<[u8; 3]> {
        let buffer = viewport.render_rgba(world);
        (0..viewport.width_pixels).map(|x| [buffer[x * 4], buffer[x * 4 + 1], buffer[x * 4 + 2]]).collect()
    }

    #[test]
    fn negative_offset_renders_each_tile_exactly_scale_pixels_wide() {
        let mut world: World<SandTile> = World::new(4, 4, 1, 1);
        world.get_or_create_chunk(-1, 0);
        world.set_tile(-1, 0, SandTile::Stone);
        let mut viewport = Viewport::new(8, 4, 4, 0);
        viewport.offset_x = -4;
        let stone = &SandTile::Stone.rgba()[..3];
        let empty = &SandTile::Empty.rgba()[..3];
        let row = rgb_row(&viewport, &world);
        for (x, px) in row.iter().enumerate() {
            let expected = if x < 4 { stone } else { empty };
            assert_eq!(&px[..], expected, "pixel {x}");
        }
    }
}
