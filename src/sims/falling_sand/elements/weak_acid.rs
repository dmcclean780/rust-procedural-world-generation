use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Particle,
        behaviours::{liquid, momentum, powder},
        reactions::react,
    },
};

/// Acid diluted by water: eats stone more slowly, and no longer dilutes.
pub struct WeakAcid;

impl Material for WeakAcid {
    const LABEL: &'static str = "Weak Acid";
    const RGBA: [u8; 4] = [160, 220, 130, 255];
    /// Between water and acid.
    const DENSITY: u8 = 110;
    /// `react` last, as for acid.
    const RULES: &'static [Rule<Particle>] =
        &[momentum::fly, powder::fall_diagonal, liquid::flow, react];
    const VISCOSITY: Option<u8> = Some(10);
    const PERMEABILITY: u8 = 220;
    const GRAVITY: i8 = 2;
    const MAX_SPEED: u8 = 96;
    const ELASTICITY: u8 = 110;
    const FRICTION: u8 = 20;
}
