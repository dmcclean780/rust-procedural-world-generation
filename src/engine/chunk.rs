use rand::rngs::StdRng;

use crate::engine::{
    Action, Tile,
    neighborhood::{ChunkGrid, Neighborhood},
    world::ChunkCoord,
};

/// A change produced by a tick, resolved to concrete tile positions. `seen` records what
/// the rule observed; the world applies the change only if those tiles are unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change<T> {
    Set {
        idx: usize,
        seen: T,
        tile: T,
    },
    /// Two tiles set together (a swap or a reaction); applied only if both are unchanged.
    Pair {
        idx: usize,
        seen: T,
        tile: T,
        to: (ChunkCoord, usize),
        to_seen: T,
        to_tile: T,
    },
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
                        Action::Become(tile) => changes.push(Change::Set {
                            idx,
                            seen: n.tile(),
                            tile,
                        }),
                        Action::Swap { dx, dy } => {
                            if let Some(to_seen) = n.get(dx, dy) {
                                changes.extend(pair(&n, idx, dx, dy, to_seen, n.tile()));
                            }
                        }
                        Action::Pair {
                            dx,
                            dy,
                            tile,
                            other,
                        } => changes.extend(pair(&n, idx, dx, dy, tile, other)),
                    }
                    break;
                }
            }
        }
        ChunkUpdate { changes, waiting }
    }
}

/// Resolve "this tile becomes `tile`, the one at (dx, dy) becomes `to_tile`"; None if
/// that neighbour isn't loaded.
fn pair<T: Tile>(
    n: &Neighborhood<T>,
    idx: usize,
    dx: isize,
    dy: isize,
    tile: T,
    to_tile: T,
) -> Option<Change<T>> {
    let (to, to_seen) = (n.resolve(dx, dy)?, n.get(dx, dy)?);
    Some(Change::Pair {
        idx,
        seen: n.tile(),
        tile,
        to,
        to_seen,
        to_tile,
    })
}
