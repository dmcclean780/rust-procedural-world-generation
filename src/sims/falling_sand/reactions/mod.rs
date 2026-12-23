mod acid_stone;
mod acid_water;
mod alcohol_water;
mod fire_water;
mod weak_acid_stone;

use super::{
    Particle,
    behaviours::reaction::{self, Reaction},
};
use crate::engine::{Action, neighborhood::Neighborhood};
use rand::rngs::StdRng;

/// Every reaction, each declared once in its own file. The first element of a recipe carries `react`.
const REACTIONS: &[Reaction<Particle>] = &[
    alcohol_water::ALCOHOL_WATER,
    acid_stone::ACID_STONE,
    acid_water::ACID_WATER,
    weak_acid_stone::WEAK_ACID_STONE,
    fire_water::FIRE_WATER,
];

/// The reaction rule for falling sand's elements (rules are plain fns, so the table is fixed here).
pub fn react(n: &Neighborhood<Particle>, rng: &mut StdRng) -> Action<Particle> {
    reaction::react(REACTIONS, n, rng)
}
