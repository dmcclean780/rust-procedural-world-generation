use crate::sims::falling_sand::{Element, behaviours::reaction::Reaction};

/// Alcohol mixes with water into spirit, two in two out.
pub const ALCOHOL_WATER: Reaction<Element> = Reaction {
    a: Element::Alcohol,
    b: Element::Water,
    a_becomes: Element::Spirit,
    b_becomes: Element::Spirit,
    chance: 0.05,
};
