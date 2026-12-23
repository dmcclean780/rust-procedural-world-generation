use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Particle,
        behaviours::{momentum, powder},
    },
};

/// Heavy grains that thud down and skid far across the ground.
pub struct Gravel;

impl Material for Gravel {
    const LABEL: &'static str = "Gravel";
    const RGBA: [u8; 4] = [118, 108, 98, 255];
    /// Heavier than sand, so it sinks through it.
    const DENSITY: u8 = 200;
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, powder::fall_diagonal];
    /// Coarse: gas seeps through a little less easily than through sand.
    const PERMEABILITY: u8 = 30;
    /// Falls faster than sand and lands with a short hop, then skids on low friction.
    const GRAVITY: i8 = 3;
    const MAX_SPEED: u8 = 127;
    const ELASTICITY: u8 = 80;
    const FRICTION: u8 = 5;
}
