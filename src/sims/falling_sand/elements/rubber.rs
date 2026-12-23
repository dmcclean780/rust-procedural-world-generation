use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Particle,
        behaviours::{momentum, powder},
    },
};

/// Springy pellets that bounce several times before they settle.
pub struct Rubber;

impl Material for Rubber {
    const LABEL: &'static str = "Rubber";
    const RGBA: [u8; 4] = [200, 60, 90, 255];
    /// A little lighter than sand.
    const DENSITY: u8 = 150;
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, powder::fall_diagonal];
    /// Pellets pack tightly: gas barely seeps through.
    const PERMEABILITY: u8 = 20;
    const GRAVITY: i8 = 2;
    const MAX_SPEED: u8 = 112;
    /// Keeps most of its speed on impact, so it hops again and again.
    const ELASTICITY: u8 = 220;
    const FRICTION: u8 = 30;
}
