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
                        action => changes.extend(change_for(&n, idx, action)),
                    }
                    break;
                }
            }
        }
        ChunkUpdate { changes, waiting }
    }

    /// Run one heat step on every tile against `grid`; returns the tiles that changed.
    pub fn heat(&self, grid: &ChunkGrid<T>) -> Vec<(usize, T)> {
        (0..self.tiles.len())
            .filter_map(|idx| {
                let n = Neighborhood::new(grid, idx % self.width, idx / self.width);
                let tile = T::heated(&n);
                (tile != self.tiles[idx]).then_some((idx, tile))
            })
            .collect()
    }
}

/// The concrete change an action asks for at `idx`; None if it reaches an unloaded tile
/// or changes nothing.
fn change_for<T: Tile>(n: &Neighborhood<T>, idx: usize, action: Action<T>) -> Option<Change<T>> {
    let seen = n.tile();
    let (dx, dy, tile, to_tile) = match action {
        Action::None | Action::Wait => return None,
        Action::Become(tile) => return Some(Change::Set { idx, seen, tile }),
        Action::Swap { dx, dy } => (dx, dy, n.get(dx, dy)?, seen),
        Action::Pair {
            dx,
            dy,
            tile,
            other,
        } => (dx, dy, tile, other),
    };
    let (to, to_seen) = (n.resolve(dx, dy)?, n.get(dx, dy)?);
    Some(Change::Pair {
        idx,
        seen,
        tile,
        to,
        to_seen,
        to_tile,
    })
}
