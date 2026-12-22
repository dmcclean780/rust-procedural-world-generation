mod empty;
mod sand;
mod stone;

pub use empty::Empty;
pub use sand::Sand;
pub use stone::Stone;

use super::Element;
use crate::engine::Rule;

/// What defines an element: its brush label, its colour, and the behaviours it follows.
pub trait Material {
    const LABEL: &'static str;
    const RGBA: [u8; 4];
    /// Tried in order each tick; the first that acts wins.
    const RULES: &'static [Rule<Element>];
}
