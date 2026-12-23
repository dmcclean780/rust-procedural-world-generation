use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Particle,
        behaviours::{gas, momentum},
    },
};

/// A gas lighter than air: rises, and bubbles up through liquids.
pub struct Steam;

impl Material for Steam {
    const LABEL: &'static str = "Steam";
    const RGBA: [u8; 4] = [210, 210, 220, 255];
    const DENSITY: u8 = 30;
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, gas::rise_diagonal, gas::spread];
    /// Spreads 5 tiles a tick.
    const VISCOSITY: Option<u8> = Some(10);
    const PERMEABILITY: u8 = 255;
    const GRAVITY: i8 = -1;
    const MAX_SPEED: u8 = 24;
    const ELASTICITY: u8 = 40;
}
