use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Element, Particle,
        behaviours::{liquid, momentum, powder},
    },
};

/// Alcohol and water mixed: between the two in weight and thickness.
pub struct Spirit;

impl Material for Spirit {
    const LABEL: &'static str = "Spirit";
    const RGBA: [u8; 4] = [120, 170, 235, 255];
    const DENSITY: u8 = 85;
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, powder::fall_diagonal, liquid::flow];
    const VISCOSITY: Option<u8> = Some(9);
    const PERMEABILITY: u8 = 255;
    const GRAVITY: i8 = 2;
    const MAX_SPEED: u8 = 96;
    const ELASTICITY: u8 = 110;
    const FRICTION: u8 = 20;
    const ABOVE: Option<(i16, Element)> = Some((300, Element::Fire));
}
