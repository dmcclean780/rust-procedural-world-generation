mod acid;
mod alcohol;
mod empty;
mod gravel;
mod hydrogen;
mod mercury;
mod oil;
mod rubber;
mod sand;
mod snow;
mod spirit;
mod steam;
mod stone;
mod water;
mod weak_acid;

pub use acid::Acid;
pub use alcohol::Alcohol;
pub use empty::Empty;
pub use gravel::Gravel;
pub use hydrogen::Hydrogen;
pub use mercury::Mercury;
pub use oil::Oil;
pub use rubber::Rubber;
pub use sand::Sand;
pub use snow::Snow;
pub use spirit::Spirit;
pub use steam::Steam;
pub use stone::Stone;
pub use water::Water;
pub use weak_acid::WeakAcid;

use super::Particle;
use crate::engine::Rule;

/// What defines an element: its brush label, its colour, and the behaviours it follows.
pub trait Material {
    const LABEL: &'static str;
    const RGBA: [u8; 4];
    /// Tried in order each tick; the first that acts wins.
    const RULES: &'static [Rule<Particle>];
    /// Heavier elements sink through lighter ones (see `Tile::density`); gases sit below Empty.
    const DENSITY: u8;
    /// Liquid thickness (see `Tile::viscosity`); None for anything that isn't a liquid.
    const VISCOSITY: Option<u8> = None;
    /// How easily gas passes into it (see `Tile::permeability`); sealed by default.
    const PERMEABILITY: u8 = 0;
    /// Momentum (see `Tile::gravity` and the rest); only elements with `momentum::fly` read these.
    const GRAVITY: i8 = 0;
    const MAX_SPEED: u8 = 0;
    const ELASTICITY: u8 = 0;
    const FRICTION: u8 = u8::MAX;
    /// Chance out of 255 of sliding off a slope (see `Tile::slide_chance`); always by default.
    const SLIDE_CHANCE: u8 = u8::MAX;
}
