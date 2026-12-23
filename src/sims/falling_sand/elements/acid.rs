use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Particle,
        behaviours::{liquid, powder},
        reactions::react,
    },
};

/// Eats stone, fizzing it into hydrogen; water dilutes it.
pub struct Acid;

impl Material for Acid {
    const LABEL: &'static str = "Acid";
    const RGBA: [u8; 4] = [120, 230, 50, 255];
    /// Heavier than water, so it sinks under it.
    const DENSITY: u8 = 120;
    /// `react` last: a missed roll waits, which would freeze acid touching stone.
    const RULES: &'static [Rule<Particle>] = &[
        powder::fall_down,
        powder::fall_diagonal,
        liquid::flow,
        react,
    ];
    const VISCOSITY: Option<u8> = Some(11);
    const PERMEABILITY: u8 = 220;
}
