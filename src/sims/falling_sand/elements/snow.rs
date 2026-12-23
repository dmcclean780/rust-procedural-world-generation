use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Element, Particle,
        behaviours::{momentum, powder},
    },
};

/// Light flakes that drift down, land dead and pile steeply.
pub struct Snow;

impl Material for Snow {
    const LABEL: &'static str = "Snow";
    const RGBA: [u8; 4] = [236, 240, 248, 255];
    /// Lighter than water, so it floats on it.
    const DENSITY: u8 = 90;
    const RULES: &'static [Rule<Particle>] = &[momentum::fly, powder::fall_diagonal];
    /// Loosely packed: gas seeps through more easily than through sand.
    const PERMEABILITY: u8 = 60;
    /// Drifts: accelerates slowly to a low top speed.
    const GRAVITY: i8 = 1;
    const MAX_SPEED: u8 = 32;
    /// Keeps nothing on impact and stops dead: no scatter.
    const ELASTICITY: u8 = 0;
    const FRICTION: u8 = u8::MAX;
    /// Slides off a slope one time in six: steep piles that still slump.
    const SLIDE_CHANCE: u8 = 40;
    const TEMPERATURE: i16 = -5;
    /// Fluffy: insulates.
    const CONDUCTIVITY: u8 = 15;
    const ABOVE: Option<(i16, Element)> = Some((0, Element::Water));
}
