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

    /// How heavy this tile is. Moving behaviours only displace strictly lighter tiles; by
    /// default only EMPTY (0) is lighter than anything else (255).
    fn density(self) -> u8 {
        if self == Self::EMPTY { 0 } else { u8::MAX }
    }

    /// How easily a gas passes into this tile, 0 (sealed) to 255 (open). Only gas
    /// behaviours read it; by default only EMPTY is open.
    fn permeability(self) -> u8 {
        if self == Self::EMPTY { u8::MAX } else { 0 }
    }

    /// (vx, vy) in 1/16 tile per tick. Tiles without momentum are always at rest.
    fn velocity(self) -> (i8, i8) {
        (0, 0)
    }

    /// This tile moving at `v`; tiles without momentum ignore it.
    fn with_velocity(self, _v: (i8, i8)) -> Self {
        self
    }

    /// Added to vy every tick, in 1/16 tile per tick; negative rises. Only momentum reads it.
    fn gravity(self) -> i8 {
        0
    }

    /// The most either velocity axis can reach, in 1/16 tile per tick.
    fn max_speed(self) -> u8 {
        0
    }

    /// Share of speed kept on impact, 0 (dead stop) to 255 (all of it).
    fn elasticity(self) -> u8 {
        0
    }

    /// Share of sideways speed lost each tick while resting on something, 0 to 255.
    fn friction(self) -> u8 {
        u8::MAX
    }

    /// Chance out of 255 that a tile slides off a slope when it can; lower piles steeper.
    fn slide_chance(self) -> u8 {
        u8::MAX
    }

    /// Whether tiles carry a temperature: the world runs a heat pass each tick only if so.
    const HAS_TEMPERATURE: bool = false;

    /// This tile after one heat step against its surroundings; unchanged by default.
    fn heated(n: &Neighborhood<Self>) -> Self {
        n.tile()
    }

    /// This tile's temperature in °C, or None if tiles have no temperature.
    fn temperature(self) -> Option<i16> {
        None
    }

    /// This tile set to temperature `t` in °C; tiles without temperature ignore it.
    fn with_temperature(self, _t: i16) -> Self {
        self
    }

    /// What recipes match on: the tile stripped of motion and anything else that varies.
    fn kind(self) -> Self {
        self.with_velocity((0, 0))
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
    Swap {
        dx: isize,
        dy: isize,
    },
    /// Set this tile to `tile` and the one at offset (dx, dy) to `other`: both or neither.
    Pair {
        dx: isize,
        dy: isize,
        tile: T,
        other: T,
    },
    /// Change nothing this tick but try again next tick (e.g. a move that lost a random
    /// roll), so the chunk stays awake instead of resting.
    Wait,
}
