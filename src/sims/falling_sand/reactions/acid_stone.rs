use crate::sims::falling_sand::{Element, behaviours::reaction::Reaction};

/// Acid is used up eating stone, which fizzes into hydrogen.
pub const ACID_STONE: Reaction<Element> = Reaction {
    a: Element::Acid,
    b: Element::Stone,
    a_becomes: Element::Empty,
    b_becomes: Element::Hydrogen,
    chance: 0.02,
};
