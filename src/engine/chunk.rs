use crate::{
    engine::{
        action::Action,
        neighborhood::{ChunkGrid, Neighborhood},
        world::ChunkCoord,
    },
    tiles::tile_kind::TileKind,
};

/// A change produced by a tick, resolved to concrete tile positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Set { idx: usize, tile: TileKind },
    Swap { idx: usize, to: (ChunkCoord, usize) },
}

pub struct Chunk {
    pub tiles: Vec<TileKind>, // row-major order
    dirty: bool,
    pub width: usize,
    pub height: usize,
    pub x: i32,
    pub y: i32,
}

impl Chunk {
    pub fn new(width: usize, height: usize, x: i32, y: i32) -> Self {
        Self {
            tiles: vec![TileKind::Empty; width * height],
            width,
            height,
            x,
            y,
            dirty: true,
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Run each tile's rules against `grid` (this chunk at its centre). The first rule
    /// that acts wins for that tile.
    pub fn update(&self, grid: &ChunkGrid) -> Vec<Change> {
        let mut changes = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let n = Neighborhood::new(grid, x, y);
                let idx = y * self.width + x;
                for rule in self.tiles[idx].rules() {
                    match rule(&n) {
                        Action::None => continue,
                        Action::Become(tile) => changes.push(Change::Set { idx, tile }),
                        Action::Swap { dx, dy } => {
                            if let Some(to) = n.resolve(dx, dy) {
                                changes.push(Change::Swap { idx, to });
                            }
                        }
                    }
                    break;
                }
            }
        }
        changes
    }
}
