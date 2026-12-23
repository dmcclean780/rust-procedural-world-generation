use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Element, Particle,
        behaviours::{liquid, momentum, powder},
    },
};

pub struct Water;

impl Material for Water {
    const LABEL: &'static str = "Water";
    const RGBA: [u8; 4] = [40, 100, 220, 255];
    const DENSITY: u8 = 100;
    /// Falls and slides like a powder; spreads sideways only when it can't fall.
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, powder::fall_diagonal, liquid::flow];
    const VISCOSITY: Option<u8> = Some(10);
    /// Slightly resists gas bubbling through.
    const PERMEABILITY: u8 = 220;
    const GRAVITY: i8 = 2;
    const MAX_SPEED: u8 = 96;
    const ELASTICITY: u8 = 110;
    const FRICTION: u8 = 20;
    const CONDUCTIVITY: u8 = 60;
    const ABOVE: Option<(i16, Element)> = Some((100, Element::Steam));
    const BELOW: Option<(i16, Element)> = Some((0, Element::Ice));
}
