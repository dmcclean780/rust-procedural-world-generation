pub mod chunk;
pub mod grid_math;
pub mod neighborhood;
pub mod world;

use neighborhood::Neighborhood;
use rand::rngs::StdRng;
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

    /// How thick this tile is as a liquid, or None if it isn't one. Only liquid behaviours
    /// read it: higher viscosity spreads less far sideways.
    fn viscosity(self) -> Option<u8> {
        None
    }
}

/// A rule gets its tile's surroundings and a deterministic RNG for any random choice.
pub type Rule<T> = fn(&Neighborhood<T>, &mut StdRng) -> Action<T>;

/// What a rule wants to happen to its tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action<T> {
    None,
    /// Replace this tile.
    Become(T),
    /// Swap this tile with the one at offset (dx, dy).
    Swap { dx: isize, dy: isize },
}
