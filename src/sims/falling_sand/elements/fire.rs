use rand::{Rng, rngs::StdRng};

use super::Material;
use crate::{
    engine::{Action, Rule, neighborhood::Neighborhood},
    sims::falling_sand::{
        Element, Particle,
        behaviours::{gas, wait},
        reactions::react,
    },
};

/// A flame held at 800°C: it lights what it heats, licks slowly upward and burns out.
pub struct Fire;

impl Material for Fire {
    const LABEL: &'static str = "Fire";
    const RGBA: [u8; 4] = [255, 120, 20, 255];
    /// Only just lighter than air, so it moves about one tick in 25 and lingers on its fuel.
    const DENSITY: u8 = 48;
    /// Burn out first: it moves most ticks, so a roll after movement would rarely be reached.
    /// `react` before movement: a missed rise waits, which would starve dousing.
    /// The final `wait` keeps a boxed-in flame's chunk awake until it burns out.
    const RULES: &'static [Rule<Particle>] =
        &[burn_out, react, gas::rise_diagonal, gas::spread, wait];
    /// Flickers sideways up to 3 tiles.
    const VISCOSITY: Option<u8> = Some(12);
    const PERMEABILITY: u8 = 255;
    const TEMPERATURE: i16 = 800;
    const CONDUCTIVITY: u8 = 60;
    const FIXED: bool = true;
}

/// About one tick in 30, the flame goes out: into smoke one time in three, else nothing.
fn burn_out(_: &Neighborhood<Particle>, rng: &mut StdRng) -> Action<Particle> {
    if !rng.random_bool(1.0 / 30.0) {
        return Action::None;
    }
    let left = if rng.random_bool(1.0 / 3.0) {
        Element::Smoke
    } else {
        Element::Empty
    };
    Action::Become(left.into())
}
