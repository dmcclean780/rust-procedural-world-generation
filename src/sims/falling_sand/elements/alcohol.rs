use super::Material;
use crate::{
    engine::Rule,
    sims::falling_sand::{
        Particle,
        behaviours::{liquid, powder},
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
    const RULES: &'static [Rule<Particle>] = &[
        powder::fall_down,
        powder::fall_diagonal,
        liquid::flow,
        react,
    ];
    /// Runnier than water: spreads 7 tiles a tick.
    const VISCOSITY: Option<u8> = Some(8);
    const PERMEABILITY: u8 = 255;
}
