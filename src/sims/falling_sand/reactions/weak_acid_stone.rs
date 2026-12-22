use crate::sims::falling_sand::{Element, behaviours::reaction::Reaction};

/// Weak acid eats stone like acid, at a quarter of the rate.
pub const WEAK_ACID_STONE: Reaction<Element> = Reaction {
    a: Element::WeakAcid,
    b: Element::Stone,
    a_becomes: Element::Empty,
    b_becomes: Element::Hydrogen,
    chance: 0.005,
};
