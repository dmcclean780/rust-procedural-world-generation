mod alcohol_water;

use super::{
    Element,
    behaviours::reaction::{self, Reaction},
};
use crate::engine::{Action, neighborhood::Neighborhood};
use rand::rngs::StdRng;

/// Every reaction, each declared once in its own file. The first element of a recipe carries `react`.
const REACTIONS: &[Reaction<Element>] = &[alcohol_water::ALCOHOL_WATER];

/// The reaction rule for falling sand's elements (rules are plain fns, so the table is fixed here).
pub fn react(n: &Neighborhood<Element>, rng: &mut StdRng) -> Action<Element> {
    reaction::react(REACTIONS, n, rng)
}
