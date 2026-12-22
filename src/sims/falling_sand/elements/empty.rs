use super::Material;
use crate::{engine::Rule, sims::falling_sand::Element};

pub struct Empty;

impl Material for Empty {
    const LABEL: &'static str = "Empty";
    const RGBA: [u8; 4] = [0, 0, 0, 255];
    const DENSITY: u8 = 0;
    const RULES: &'static [Rule<Element>] = &[];
}
