use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Particle,
        behaviours::{momentum, powder},
    },
};

pub struct Sand;

impl Material for Sand {
    const LABEL: &'static str = "Sand";
    const RGBA: [u8; 4] = [194, 178, 128, 255];
    const DENSITY: u8 = 160;
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, powder::fall_diagonal];
    /// Gas seeps slowly between the grains.
    const PERMEABILITY: u8 = 40;
    const GRAVITY: i8 = 2;
    const MAX_SPEED: u8 = 96;
    const ELASTICITY: u8 = 100;
    const FRICTION: u8 = 30;
}
