use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{Particle, behaviours::powder},
};

pub struct Sand;

impl Material for Sand {
    const LABEL: &'static str = "Sand";
    const RGBA: [u8; 4] = [194, 178, 128, 255];
    const DENSITY: u8 = 160;
    const RULES: &'static [Rule<Particle>] = &[powder::fall_down, powder::fall_diagonal];
    /// Gas seeps slowly between the grains.
    const PERMEABILITY: u8 = 40;
}
