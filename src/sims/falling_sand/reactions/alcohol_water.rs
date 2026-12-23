use crate::sims::falling_sand::{Element, Particle, behaviours::reaction::Reaction};

/// Alcohol mixes with water into spirit, two in two out.
pub const ALCOHOL_WATER: Reaction<Particle> = Reaction {
    a: Particle::at_rest(Element::Alcohol),
    b: Particle::at_rest(Element::Water),
    a_becomes: Particle::at_rest(Element::Spirit),
    b_becomes: Particle::at_rest(Element::Spirit),
    chance: 0.05,
};
