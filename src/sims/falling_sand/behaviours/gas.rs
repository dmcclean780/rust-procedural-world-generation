use rand::rngs::StdRng;

use super::{may_rise, random_sides, spread_sideways, try_rise};
use crate::engine::{Action, Tile, neighborhood::Neighborhood};

/// Rise straight up into a heavier, permeable tile.
pub fn rise_up<T: Tile>(n: &Neighborhood<T>, rng: &mut StdRng) -> Action<T> {
    try_rise(n, 0, -1, rng)
}

/// Rise up-left or up-right into a heavier, permeable tile: a random side first, else the other.
pub fn rise_diagonal<T: Tile>(n: &Neighborhood<T>, rng: &mut StdRng) -> Action<T> {
    let me = n.tile();
    match random_sides(rng)
        .into_iter()
        .find(|&dx| may_rise(me, n.get(dx, -1)))
    {
        Some(dx) => try_rise(n, dx, -1, rng),
        None => Action::None,
    }
}

/// Spread sideways like a liquid, but through heavier, permeable tiles.
pub fn spread<T: Tile>(n: &Neighborhood<T>, rng: &mut StdRng) -> Action<T> {
    spread_sideways(n, rng, may_rise, try_rise)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Rule, chunk::Chunk, neighborhood::ChunkGrid};
    use rand::SeedableRng;

    /// Two gases below air, a half-permeable liquid and a sealed wall.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum G {
        Empty,
        Light,
        Heavy,
        Liquid,
        Wall,
    }

    impl Tile for G {
        const EMPTY: Self = G::Empty;
        const PALETTE: &'static [(Self, &'static str)] = &[];
        const DEFAULT_BRUSH: Self = G::Heavy;
        fn rgba(self) -> [u8; 4] {
            [0; 4]
        }
        fn rules(self) -> &'static [Rule<Self>] {
            &[]
        }
        fn density(self) -> u8 {
            match self {
                G::Light => 10,
                G::Heavy => 30,
                G::Empty => 50,
                G::Liquid => 100,
                G::Wall => 255,
            }
        }
        fn permeability(self) -> u8 {
            match self {
                G::Liquid => 128,
                G::Wall => 0,
                _ => 255,
            }
        }
        fn viscosity(self) -> Option<u8> {
            match self {
                G::Light | G::Heavy => Some(10), // spreads 5
                _ => None,
            }
        }
    }

    /// An 8x4 chunk (alone, so beyond its edges is unloaded) with `cells` set.
    fn chunk(cells: &[(usize, usize, G)]) -> Chunk<G> {
        let mut c = Chunk::new(8, 4, 0, 0);
        for &(x, y, t) in cells {
            c.tiles[y * 8 + x] = t;
        }
        c
    }

    /// Every distinct action `rule` takes for the tile at (x, y) over 64 seeds.
    fn outcomes(c: &Chunk<G>, x: usize, y: usize, rule: Rule<G>) -> Vec<Action<G>> {
        let mut g: ChunkGrid<G> = [None; 9];
        g[4] = Some(c);
        let n = Neighborhood::new(&g, x, y);
        let mut seen = Vec::new();
        for seed in 0..64 {
            let a = rule(&n, &mut StdRng::seed_from_u64(seed));
            if !seen.contains(&a) {
                seen.push(a);
            }
        }
        seen
    }

    /// How often a `gas` at (1, 2) rises into `above` at (1, 1), over 1000 seeds.
    fn rise_rate(gas: G, above: G) -> f64 {
        let c = chunk(&[(1, 2, gas), (1, 1, above)]);
        let mut g: ChunkGrid<G> = [None; 9];
        g[4] = Some(&c);
        let n = Neighborhood::new(&g, 1, 2);
        let moved = (0..1000)
            .filter(|&seed| {
                rise_up(&n, &mut StdRng::seed_from_u64(seed)) == Action::Swap { dx: 0, dy: -1 }
            })
            .count();
        moved as f64 / 1000.0
    }

    #[test]
    fn rise_chance_is_density_gap_scaled_by_permeability() {
        let near = |rate: f64, want: f64| assert!((rate - want).abs() < 0.05, "{rate} vs {want}");
        near(rise_rate(G::Heavy, G::Empty), 0.4); // (50 - 30) / 50
        near(rise_rate(G::Light, G::Heavy), 2.0 / 3.0); // (30 - 10) / 30
        near(rise_rate(G::Heavy, G::Liquid), 0.7 * 128.0 / 255.0); // (100 - 30) / 100 x 128/255
    }

    #[test]
    fn never_rises_into_a_sealed_lighter_or_equal_tile() {
        assert_eq!(rise_rate(G::Heavy, G::Wall), 0.0);
        assert_eq!(rise_rate(G::Heavy, G::Light), 0.0);
        assert_eq!(rise_rate(G::Heavy, G::Heavy), 0.0);
    }

    #[test]
    fn a_missed_roll_waits_and_no_room_does_nothing() {
        let open = chunk(&[(1, 2, G::Heavy)]);
        let mut seen = outcomes(&open, 1, 2, rise_up);
        seen.sort_by_key(|a| *a == Action::Wait);
        assert_eq!(seen, vec![Action::Swap { dx: 0, dy: -1 }, Action::Wait]);
        let top = chunk(&[(1, 0, G::Heavy)]);
        assert_eq!(
            outcomes(&top, 1, 0, rise_up),
            vec![Action::None],
            "unloaded above"
        );
    }

    #[test]
    fn rise_diagonal_picks_both_sides_and_only_open_ones() {
        let open = chunk(&[(1, 2, G::Heavy)]);
        let seen = outcomes(&open, 1, 2, rise_diagonal);
        assert!(seen.contains(&Action::Swap { dx: -1, dy: -1 }));
        assert!(seen.contains(&Action::Swap { dx: 1, dy: -1 }));
        let left_sealed = chunk(&[(1, 2, G::Heavy), (0, 1, G::Wall)]);
        assert!(
            outcomes(&left_sealed, 1, 2, rise_diagonal)
                .iter()
                .all(|a| matches!(a, Action::Swap { dx: 1, dy: -1 } | Action::Wait))
        );
        let both = chunk(&[(1, 2, G::Heavy), (0, 1, G::Wall), (2, 1, G::Light)]);
        assert_eq!(outcomes(&both, 1, 2, rise_diagonal), vec![Action::None]);
    }

    #[test]
    fn spread_reaches_the_farthest_permeable_tile_and_stops_at_walls() {
        let c = chunk(&[(1, 2, G::Wall), (3, 2, G::Heavy)]);
        let mut moves: Vec<_> = outcomes(&c, 3, 2, spread)
            .into_iter()
            .filter(|a| *a != Action::Wait)
            .collect();
        moves.sort_by_key(|a| match a {
            Action::Swap { dx, .. } => *dx,
            _ => 0,
        });
        // left: (2, 2) then the wall; right: air up to the chunk edge at x = 7
        assert_eq!(
            moves,
            vec![
                Action::Swap { dx: -1, dy: 0 },
                Action::Swap { dx: 4, dy: 0 }
            ]
        );
    }
}
