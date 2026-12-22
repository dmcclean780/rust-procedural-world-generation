use rand::rngs::StdRng;

use crate::engine::{
    neighborhood::{ChunkGrid, Neighborhood},
    world::ChunkCoord,
    Action, Tile,
};

/// A change produced by a tick, resolved to concrete tile positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change<T> {
    Set { idx: usize, tile: T },
    Swap { idx: usize, to: (ChunkCoord, usize) },
}

pub struct Chunk<T> {
    pub tiles: Vec<T>, // row-major order
    dirty: bool,
    pub width: usize,
    pub height: usize,
    pub x: i32,
    pub y: i32,
}

impl<T: Tile> Chunk<T> {
    pub fn new(width: usize, height: usize, x: i32, y: i32) -> Self {
        Self {
            tiles: vec![T::EMPTY; width * height],
            width,
            height,
            x,
            y,
            dirty: false,
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    /// Run each tile's rules against `grid` (this chunk at its centre). The first rule
    /// that acts wins for that tile.
    pub fn update(&self, grid: &ChunkGrid<T>, rng: &mut StdRng) -> Vec<Change<T>> {
        let mut changes = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let n = Neighborhood::new(grid, x, y);
                let idx = y * self.width + x;
                for rule in self.tiles[idx].rules() {
                    match rule(&n, rng) {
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
