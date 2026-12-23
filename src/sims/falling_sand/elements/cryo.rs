use super::Material;
use crate::{engine::Rule, sims::falling_sand::Particle};

/// A block held at -100°C: freezes what it touches and never runs out.
pub struct Cryo;

impl Material for Cryo {
    const LABEL: &'static str = "Cryo";
    const RGBA: [u8; 4] = [140, 220, 255, 255];
    const DENSITY: u8 = 255;
    const RULES: &'static [Rule<Particle>] = &[];
    const TEMPERATURE: i16 = -100;
    const CONDUCTIVITY: u8 = 60;
    const FIXED: bool = true;
}
