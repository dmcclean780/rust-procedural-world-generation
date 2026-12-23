use crate::sims::falling_sand::{Element, Particle, behaviours::reaction::Reaction};

/// Water dilutes acid into weak acid, two in two out.
pub const ACID_WATER: Reaction<Particle> = Reaction {
    a: Particle::at_rest(Element::Acid),
    b: Particle::at_rest(Element::Water),
    a_becomes: Particle::at_rest(Element::WeakAcid),
    b_becomes: Particle::at_rest(Element::WeakAcid),
    chance: 0.05,
};
