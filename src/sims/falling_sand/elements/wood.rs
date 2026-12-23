use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{Element, Particle},
};

/// A solid that stays put until it is heated past 300°C, then burns.
pub struct Wood;

impl Material for Wood {
    const LABEL: &'static str = "Wood";
    const RGBA: [u8; 4] = [110, 70, 35, 255];
    const DENSITY: u8 = 255;
    const RULES: &'static [Rule<Particle>] = &[];
    const ABOVE: Option<(i16, Element)> = Some((300, Element::Fire));
}
