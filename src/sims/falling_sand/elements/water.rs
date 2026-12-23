use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Particle,
        behaviours::{liquid, powder},
    },
};

pub struct Water;

impl Material for Water {
    const LABEL: &'static str = "Water";
    const RGBA: [u8; 4] = [40, 100, 220, 255];
    const DENSITY: u8 = 100;
    /// Falls and slides like a powder; spreads sideways only when it can't fall.
    const RULES: &'static [Rule<Particle>] =
        &[powder::fall_down, powder::fall_diagonal, liquid::flow];
    const VISCOSITY: Option<u8> = Some(10);
    /// Slightly resists gas bubbling through.
    const PERMEABILITY: u8 = 220;
}
