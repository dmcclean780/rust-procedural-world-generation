use rand::rngs::StdRng;

use crate::engine::{
    neighborhood::{ChunkGrid, Neighborhood},
    world::ChunkCoord,
    Action, Tile,
};

/// A change produced by a tick, resolved to concrete tile positions. `seen` records what
/// the rule observed; the world applies the change only if those tiles are unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change<T> {
    Set { idx: usize, seen: T, tile: T },
    Swap { idx: usize, seen: T, to: (ChunkCoord, usize), to_seen: T },
}

/// What one chunk wants to do this tick.
pub struct ChunkUpdate<T> {
    pub changes: Vec<Change<T>>,
    /// Some tile returned `Action::Wait`: keep the chunk awake even if nothing changes.
    pub waiting: bool,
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
    pub fn update(&self, grid: &ChunkGrid<T>, rng: &mut StdRng) -> ChunkUpdate<T> {
        let mut changes = Vec::new();
        let mut waiting = false;
        for y in 0..self.height {
            for x in 0..self.width {
                let n = Neighborhood::new(grid, x, y);
                let idx = y * self.width + x;
                for rule in self.tiles[idx].rules() {
                    match rule(&n, rng) {
                        Action::None => continue,
                        Action::Wait => waiting = true,
                        Action::Become(tile) => {
                            changes.push(Change::Set { idx, seen: n.tile(), tile })
                        }
                        Action::Swap { dx, dy } => {
                            if let (Some(to), Some(to_seen)) = (n.resolve(dx, dy), n.get(dx, dy)) {
                                changes.push(Change::Swap { idx, seen: n.tile(), to, to_seen });
                            }
                        }
                    }
                    break;
                }
            }
        }
        ChunkUpdate { changes, waiting }
    }
}
