use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{Element, Particle},
};

/// Frozen water: a solid that melts back above 0°C.
pub struct Ice;

impl Material for Ice {
    const LABEL: &'static str = "Ice";
    const RGBA: [u8; 4] = [170, 210, 240, 255];
    const DENSITY: u8 = 255;
    const RULES: &'static [Rule<Particle>] = &[];
    const TEMPERATURE: i16 = -5;
    const CONDUCTIVITY: u8 = 60;
    const ABOVE: Option<(i16, Element)> = Some((0, Element::Water));
}
