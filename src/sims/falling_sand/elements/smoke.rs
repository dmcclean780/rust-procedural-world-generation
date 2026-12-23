use rand::{Rng, rngs::StdRng};

use super::Material;
use crate::{
    engine::{Action, Rule, Tile, neighborhood::Neighborhood},
    sims::falling_sand::{
        Particle,
        behaviours::{gas, momentum, wait},
    },
};

/// What a flame leaves: a gas that rises and thins away.
pub struct Smoke;

impl Material for Smoke {
    const LABEL: &'static str = "Smoke";
    const RGBA: [u8; 4] = [70, 70, 75, 255];
    const DENSITY: u8 = 40;
    /// Fade first, as Fire burns out first; `wait` keeps trapped smoke fading.
    const RULES: &'static [Rule<Particle>] = &[
        dissipate,
        momentum::fly,
        gas::rise_diagonal,
        gas::spread,
        wait,
    ];
    const VISCOSITY: Option<u8> = Some(10);
    const PERMEABILITY: u8 = 255;
    const GRAVITY: i8 = -1;
    const MAX_SPEED: u8 = 16;
    const ELASTICITY: u8 = 40;
    const CONDUCTIVITY: u8 = 2;
}

/// About one tick in 60, the smoke is gone.
fn dissipate(_: &Neighborhood<Particle>, rng: &mut StdRng) -> Action<Particle> {
    if rng.random_bool(1.0 / 60.0) {
        Action::Become(Particle::EMPTY)
    } else {
        Action::None
    }
}
