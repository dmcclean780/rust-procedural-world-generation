pub mod chunk;
pub mod grid_math;
pub mod neighborhood;
pub mod world;

use neighborhood::Neighborhood;
use std::fmt::Debug;

/// One cell type of a simulation. Each simulation defines its own tile enum.
pub trait Tile: Copy + Eq + Debug + Send + Sync + 'static {
    /// The tile that fills new chunks and unloaded space.
    const EMPTY: Self;
    /// Tiles offered in the brush menu, with their labels.
    const PALETTE: &'static [(Self, &'static str)];
    const DEFAULT_BRUSH: Self;

    fn rgba(self) -> [u8; 4];
    /// Rules tried in order each tick; the first that returns an action wins.
    fn rules(self) -> &'static [Rule<Self>];
}

pub type Rule<T> = fn(&Neighborhood<T>) -> Action<T>;

/// What a rule wants to happen to its tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action<T> {
    None,
    /// Replace this tile.
    Become(T),
    /// Swap this tile with the one at offset (dx, dy).
    Swap { dx: isize, dy: isize },
}
