use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Element, Particle,
        behaviours::{liquid, momentum, powder},
        reactions::react,
    },
};

pub struct Alcohol;

impl Material for Alcohol {
    const LABEL: &'static str = "Alcohol";
    const RGBA: [u8; 4] = [210, 225, 245, 255];
    /// The lightest liquid: floats on oil and water.
    const DENSITY: u8 = 70;
    /// Moves before it mixes, so it only reacts once it comes to rest (see `reactions`).
    const RULES: &'static [Rule<Particle>] =
        &[momentum::fly, powder::fall_diagonal, liquid::flow, react];
    /// Runnier than water: spreads 7 tiles a tick.
    const VISCOSITY: Option<u8> = Some(8);
    const PERMEABILITY: u8 = 255;
    const GRAVITY: i8 = 2;
    const MAX_SPEED: u8 = 96;
    const ELASTICITY: u8 = 110;
    const FRICTION: u8 = 20;
    const ABOVE: Option<(i16, Element)> = Some((350, Element::Fire));
}
