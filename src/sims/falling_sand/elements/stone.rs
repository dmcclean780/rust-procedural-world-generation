use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{Element, Particle},
};

pub struct Stone;

impl Material for Stone {
    const LABEL: &'static str = "Stone";
    const RGBA: [u8; 4] = [128, 128, 128, 255];
    const DENSITY: u8 = 255;
    const RULES: &'static [Rule<Particle>] = &[];
    const ABOVE: Option<(i16, Element)> = Some((1200, Element::Lava));
}
