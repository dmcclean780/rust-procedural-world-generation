use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Particle,
        behaviours::{liquid, momentum, powder},
    },
};

/// A heavy, runny metal: splashes widely and sinks through everything but stone.
pub struct Mercury;

impl Material for Mercury {
    const LABEL: &'static str = "Mercury";
    const RGBA: [u8; 4] = [180, 185, 195, 255];
    /// Heavier than anything that moves, so it sinks through them all.
    const DENSITY: u8 = 240;
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, powder::fall_diagonal, liquid::flow];
    /// Runnier than water: spreads 8 tiles a tick.
    const VISCOSITY: Option<u8> = Some(7);
    const PERMEABILITY: u8 = 220;
    /// Falls fast and keeps much of its speed on impact: wide, high splashes.
    const GRAVITY: i8 = 3;
    const MAX_SPEED: u8 = 127;
    const ELASTICITY: u8 = 180;
    const FRICTION: u8 = 10;
    /// A metal: carries heat far better than anything else.
    const CONDUCTIVITY: u8 = 200;
}
