use rand::{Rng, rngs::StdRng};

use crate::engine::{Action, Tile, neighborhood::Neighborhood};

/// A recipe: when `a` touches `b`, with `chance` per tick, `a` becomes `a_becomes` and
/// `b` becomes `b_becomes`. Only `a` carries the rule, so each pair rolls once.
pub struct Reaction<T> {
    pub a: T,
    pub b: T,
    pub a_becomes: T,
    pub b_becomes: T,
    pub chance: f64,
}

/// Up, down, left, right: reactions need a shared side, not a corner.
const SIDES: [(isize, isize); 4] = [(0, 1), (0, -1), (-1, 0), (1, 0)];

/// Roll each side neighbour some recipe pairs this tile with, in turn; react with the first
/// that hits. A miss on every one waits, so the chunk stays awake while partners still touch.
pub fn react<T: Tile>(recipes: &[Reaction<T>], n: &Neighborhood<T>, rng: &mut StdRng) -> Action<T> {
    // Recipes name tiles at rest; a moving tile reacts the same.
    let me = n.tile().with_velocity((0, 0));
    let mut touching = false;
    for &(dx, dy) in &SIDES {
        let Some(other) = n.get(dx, dy).map(|t| t.with_velocity((0, 0))) else {
            continue;
        };
        let Some(r) = recipes.iter().find(|r| r.a == me && r.b == other) else {
            continue;
        };
        touching = true;
        if rng.random_bool(r.chance) {
            return Action::Pair {
                dx,
                dy,
                tile: r.a_becomes,
                other: r.b_becomes,
            };
        }
    }
    if touching { Action::Wait } else { Action::None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Rule, chunk::Chunk, neighborhood::ChunkGrid};
    use rand::SeedableRng;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum R {
        Empty,
        A,
        B,
        AOut,
        BOut,
    }

    impl Tile for R {
        const EMPTY: Self = R::Empty;
        const PALETTE: &'static [(Self, &'static str)] = &[];
        const DEFAULT_BRUSH: Self = R::A;
        fn rgba(self) -> [u8; 4] {
            [0; 4]
        }
        fn rules(self) -> &'static [Rule<Self>] {
            &[]
        }
    }

    fn recipe(chance: f64) -> [Reaction<R>; 1] {
        [Reaction {
            a: R::A,
            b: R::B,
            a_becomes: R::AOut,
            b_becomes: R::BOut,
            chance,
        }]
    }

    /// What the A at the centre of a 3x3 chunk does with `partner` at offset (dx, dy).
    fn act(partner: R, dx: isize, dy: isize, chance: f64) -> Action<R> {
        let mut c = Chunk::new(3, 3, 0, 0);
        c.tiles[4] = R::A;
        c.tiles[((1 + dy) * 3 + 1 + dx) as usize] = partner;
        let mut g: ChunkGrid<R> = [None; 9];
        g[4] = Some(&c);
        react(
            &recipe(chance),
            &Neighborhood::new(&g, 1, 1),
            &mut StdRng::seed_from_u64(0),
        )
    }

    #[test]
    fn reacts_with_a_partner_on_any_side() {
        for (dx, dy) in SIDES {
            assert_eq!(
                act(R::B, dx, dy, 1.0),
                Action::Pair {
                    dx,
                    dy,
                    tile: R::AOut,
                    other: R::BOut
                }
            );
        }
    }

    #[test]
    fn every_touching_partner_gets_its_own_roll() {
        // B below is found first; C above must still react, not be starved by B's misses
        let recipes = [
            Reaction {
                a: R::A,
                b: R::B,
                a_becomes: R::AOut,
                b_becomes: R::BOut,
                chance: 0.5,
            },
            Reaction {
                a: R::A,
                b: R::Empty,
                a_becomes: R::AOut,
                b_becomes: R::AOut,
                chance: 0.5,
            },
        ];
        let mut c = Chunk::new(3, 3, 0, 0);
        c.tiles[4] = R::A;
        c.tiles[7] = R::B; // (1, 2): below
        let mut g: ChunkGrid<R> = [None; 9];
        g[4] = Some(&c);
        let n = Neighborhood::new(&g, 1, 1);
        let upward = (0..64)
            .filter(|&seed| {
                matches!(
                    react(&recipes, &n, &mut StdRng::seed_from_u64(seed)),
                    Action::Pair { dy: -1, .. }
                )
            })
            .count();
        assert!(upward > 0, "the partner above never reacted");
    }

    #[test]
    fn ignores_a_partner_on_a_corner() {
        assert_eq!(act(R::B, 1, 1, 1.0), Action::None);
    }

    #[test]
    fn waits_on_a_missed_roll() {
        assert_eq!(act(R::B, 1, 0, 0.0), Action::Wait);
    }

    #[test]
    fn does_nothing_without_a_partner() {
        assert_eq!(act(R::Empty, 1, 0, 1.0), Action::None);
        assert_eq!(
            act(R::A, 1, 0, 1.0),
            Action::None,
            "the recipe is one-way: A seeks B"
        );
    }
}
