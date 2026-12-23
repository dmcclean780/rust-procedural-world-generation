use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Element, Particle,
        behaviours::{gas, momentum},
    },
};

/// The lightest gas: rises through steam as well as air.
pub struct Hydrogen;

impl Material for Hydrogen {
    const LABEL: &'static str = "Hydrogen";
    const RGBA: [u8; 4] = [235, 225, 255, 255];
    const DENSITY: u8 = 10;
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, gas::rise_diagonal, gas::spread];
    /// Runnier than steam: spreads 8 tiles a tick.
    const VISCOSITY: Option<u8> = Some(7);
    const PERMEABILITY: u8 = 255;
    const GRAVITY: i8 = -2;
    const MAX_SPEED: u8 = 32;
    const ELASTICITY: u8 = 40;
    const ABOVE: Option<(i16, Element)> = Some((500, Element::Fire));
}
