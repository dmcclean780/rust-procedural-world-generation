use crate::sims::falling_sand::{Element, Particle, behaviours::reaction::Reaction};

/// Weak acid eats stone like acid, at a quarter of the rate.
pub const WEAK_ACID_STONE: Reaction<Particle> = Reaction {
    a: Particle::at_rest(Element::WeakAcid),
    b: Particle::at_rest(Element::Stone),
    a_becomes: Particle::at_rest(Element::Empty),
    b_becomes: Particle::at_rest(Element::Hydrogen),
    chance: 0.005,
};
