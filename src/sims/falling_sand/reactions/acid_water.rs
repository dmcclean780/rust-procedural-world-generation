use crate::sims::falling_sand::{Element, behaviours::reaction::Reaction};

/// Water dilutes acid into weak acid, two in two out.
pub const ACID_WATER: Reaction<Element> = Reaction {
    a: Element::Acid,
    b: Element::Water,
    a_becomes: Element::WeakAcid,
    b_becomes: Element::WeakAcid,
    chance: 0.05,
};
