mod acid;
mod alcohol;
mod cryo;
mod empty;
mod fire;
mod gravel;
mod hydrogen;
mod ice;
mod lava;
mod mercury;
mod oil;
mod rubber;
mod sand;
mod smoke;
mod snow;
mod spirit;
mod steam;
mod stone;
mod water;
mod weak_acid;
mod wood;

pub use acid::Acid;
pub use alcohol::Alcohol;
pub use cryo::Cryo;
pub use empty::Empty;
pub use fire::Fire;
pub use gravel::Gravel;
pub use hydrogen::Hydrogen;
pub use ice::Ice;
pub use lava::Lava;
pub use mercury::Mercury;
pub use oil::Oil;
pub use rubber::Rubber;
pub use sand::Sand;
pub use smoke::Smoke;
pub use snow::Snow;
pub use spirit::Spirit;
pub use steam::Steam;
pub use stone::Stone;
pub use water::Water;
pub use weak_acid::WeakAcid;
pub use wood::Wood;

use super::{Element, Particle, heat::AMBIENT};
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
    /// °C when painted, and what a tile drifts back to; a FIXED element always holds it.
    const TEMPERATURE: i16 = AMBIENT;
    /// How readily heat passes in and out, 0 (insulator) to 255; a pair uses the lower of the two.
    const CONDUCTIVITY: u8 = 40;
    /// Hotter than this (°C) it becomes that element: melting, boiling, igniting.
    const ABOVE: Option<(i16, Element)> = None;
    /// Colder than this (°C) it becomes that element: freezing, condensing, setting.
    const BELOW: Option<(i16, Element)> = None;
    /// Always at TEMPERATURE: a heat source or sink the heat pass never changes.
    const FIXED: bool = false;
}
