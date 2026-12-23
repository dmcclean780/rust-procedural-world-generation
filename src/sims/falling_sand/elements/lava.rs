use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Element, Particle,
        behaviours::{liquid, momentum, powder},
    },
};

/// Molten rock at 1200°C: creeps, sets things alight, and sets into stone when it cools.
pub struct Lava;

impl Material for Lava {
    const LABEL: &'static str = "Lava";
    const RGBA: [u8; 4] = [230, 80, 20, 255];
    const DENSITY: u8 = 200;
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, powder::fall_diagonal, liquid::flow];
    /// Very thick: spreads 1 tile a tick.
    const VISCOSITY: Option<u8> = Some(14);
    const PERMEABILITY: u8 = 50;
    const GRAVITY: i8 = 1;
    const MAX_SPEED: u8 = 32;
    const FRICTION: u8 = 200;
    const TEMPERATURE: i16 = 1200;
    const CONDUCTIVITY: u8 = 20;
    /// Below stone's melting point, so lava and stone don't flicker at one threshold.
    const BELOW: Option<(i16, Element)> = Some((1000, Element::Stone));
}
