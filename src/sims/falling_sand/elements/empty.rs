use super::Material;
use crate::{engine::Rule, sims::falling_sand::Particle};

pub struct Empty;

impl Material for Empty {
    const LABEL: &'static str = "Empty";
    const RGBA: [u8; 4] = [0, 0, 0, 255];
    /// Above the gases, so they rise through it.
    const DENSITY: u8 = 50;
    const PERMEABILITY: u8 = 255;
    const RULES: &'static [Rule<Particle>] = &[];
    /// Insulates: heat leaks into air only slowly.
    const CONDUCTIVITY: u8 = 2;
}
