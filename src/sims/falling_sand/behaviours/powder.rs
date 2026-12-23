use rand::{Rng, rngs::StdRng};

use super::{lighter, random_sides, try_displace};
use crate::engine::{Action, Tile, neighborhood::Neighborhood};

/// Fall down-left or down-right into a lighter tile: a random side first, else the other.
/// Only `slide_chance` of the time; a missed roll waits, so steep piles still slump.
pub fn fall_diagonal<T: Tile>(n: &Neighborhood<T>, rng: &mut StdRng) -> Action<T> {
    let me = n.tile();
    match random_sides(rng)
        .into_iter()
        .find(|&dx| lighter(me, n.get(dx, 1)))
    {
        Some(_) if !rng.random_bool(me.slide_chance() as f64 / u8::MAX as f64) => Action::Wait,
        Some(dx) => try_displace(n, dx, 1, rng),
        None => Action::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Rule, Tile, chunk::Chunk, neighborhood::ChunkGrid};
    use rand::SeedableRng;

    /// A tile type unrelated to falling sand, proving the behaviours are generic.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum T {
        Empty,
        Grain,
        /// Slides off a slope one time in four.
        Sticky,
        Wall,
    }

    impl Tile for T {
        const EMPTY: Self = T::Empty;
        const PALETTE: &'static [(Self, &'static str)] = &[];
        const DEFAULT_BRUSH: Self = T::Grain;
        fn rgba(self) -> [u8; 4] {
            [0; 4]
        }
        fn rules(self) -> &'static [Rule<Self>] {
            &[]
        }
        fn slide_chance(self) -> u8 {
            match self {
                T::Sticky => 64,
                _ => u8::MAX,
            }
        }
    }

    /// Chunk (0, 0) with a grain at (1, 1), the cell the tests move.
    fn chunks() -> Vec<Chunk<T>> {
        let mut centre = Chunk::new(4, 4, 0, 0);
        centre.tiles[5] = T::Grain;
        vec![centre]
    }

    fn grid(chunks: &[Chunk<T>]) -> ChunkGrid<'_, T> {
        let mut g: ChunkGrid<T> = [None; 9];
        for c in chunks {
            g[((c.y + 1) * 3 + (c.x + 1)) as usize] = Some(c);
        }
        g
    }

    fn rng(seed: u64) -> StdRng {
        StdRng::seed_from_u64(seed)
    }

    #[test]
    fn fall_diagonal_picks_both_sides_across_seeds() {
        let c = chunks();
        let g = grid(&c);
        let n = Neighborhood::new(&g, 1, 1);
        let moves: Vec<_> = (0..32)
            .map(|seed| fall_diagonal(&n, &mut rng(seed)))
            .collect();
        assert!(moves.contains(&Action::Swap { dx: -1, dy: 1 }));
        assert!(moves.contains(&Action::Swap { dx: 1, dy: 1 }));
        assert!(
            moves
                .iter()
                .all(|m| matches!(m, Action::Swap { dx: -1 | 1, dy: 1 }))
        );
    }

    #[test]
    fn fall_diagonal_takes_the_open_side_when_one_is_blocked() {
        let mut c = chunks();
        c[0].tiles[8] = T::Wall; // (0, 2): down-left blocked
        let g = grid(&c);
        let n = Neighborhood::new(&g, 1, 1);
        assert!(
            (0..32).all(|seed| fall_diagonal(&n, &mut rng(seed)) == Action::Swap { dx: 1, dy: 1 })
        );
    }

    #[test]
    fn fall_diagonal_blocked_on_both_sides_does_nothing() {
        let mut c = chunks();
        c[0].tiles[8] = T::Wall; // (0, 2)
        c[0].tiles[10] = T::Grain; // (2, 2)
        let g = grid(&c);
        let n = Neighborhood::new(&g, 1, 1);
        assert!((0..16).all(|seed| fall_diagonal(&n, &mut rng(seed)) == Action::None));
    }

    #[test]
    fn fall_diagonal_slides_only_at_the_slide_chance_and_waits_otherwise() {
        let mut c = chunks();
        c[0].tiles[5] = T::Sticky;
        let g = grid(&c);
        let n = Neighborhood::new(&g, 1, 1);
        let moves: Vec<_> = (0..1000)
            .map(|seed| fall_diagonal(&n, &mut rng(seed)))
            .collect();
        let slid = moves
            .iter()
            .filter(|m| matches!(m, Action::Swap { .. }))
            .count() as f64;
        assert!((slid / 1000.0 - 0.25).abs() < 0.05, "slid {slid} of 1000");
        assert!(
            moves
                .iter()
                .all(|m| matches!(m, Action::Swap { .. } | Action::Wait)),
            "a missed roll waits, to try again next tick"
        );
    }
}
