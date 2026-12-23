use crate::sims::falling_sand::{Element, Particle, behaviours::reaction::Reaction};

/// Water douses fire: the flame chokes into smoke and the water flashes into steam.
pub const FIRE_WATER: Reaction<Particle> = Reaction {
    a: Particle::at_rest(Element::Fire),
    b: Particle::at_rest(Element::Water),
    a_becomes: Particle::at_rest(Element::Smoke),
    b_becomes: Particle::at_rest(Element::Steam),
    chance: 0.5,
};
