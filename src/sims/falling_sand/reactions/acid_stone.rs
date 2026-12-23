use crate::sims::falling_sand::{Element, Particle, behaviours::reaction::Reaction};

/// Acid is used up eating stone, which fizzes into hydrogen.
pub const ACID_STONE: Reaction<Particle> = Reaction {
    a: Particle::at_rest(Element::Acid),
    b: Particle::at_rest(Element::Stone),
    a_becomes: Particle::at_rest(Element::Empty),
    b_becomes: Particle::at_rest(Element::Hydrogen),
    chance: 0.02,
};
