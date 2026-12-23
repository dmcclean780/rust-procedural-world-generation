use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Element, Particle,
        behaviours::{liquid, momentum, powder},
    },
};

pub struct Oil;

impl Material for Oil {
    const LABEL: &'static str = "Oil";
    const RGBA: [u8; 4] = [130, 90, 30, 255];
    /// Lighter than water, so it floats on it.
    const DENSITY: u8 = 80;
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, powder::fall_diagonal, liquid::flow];
    /// Thicker than water: spreads 3 tiles a tick instead of 5.
    const VISCOSITY: Option<u8> = Some(12);
    /// Thick: gas bubbles through slowly.
    const PERMEABILITY: u8 = 150;
    const GRAVITY: i8 = 2;
    const MAX_SPEED: u8 = 80;
    const ELASTICITY: u8 = 60;
    const FRICTION: u8 = 60;
    const ABOVE: Option<(i16, Element)> = Some((250, Element::Fire));
}
