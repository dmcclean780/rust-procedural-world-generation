use rand::{rngs::StdRng, Rng};

use crate::engine::{neighborhood::Neighborhood, Action, Tile};

/// Fall straight down into an empty tile.
pub fn fall_down<T: Tile>(n: &Neighborhood<T>, _rng: &mut StdRng) -> Action<T> {
    try_swap(n, 0, 1)
}

/// Fall down-left or down-right (chosen at random) into an empty tile.
pub fn fall_diagonal<T: Tile>(n: &Neighborhood<T>, rng: &mut StdRng) -> Action<T> {
    let dx = if rng.random_bool(0.5) { 1 } else { -1 };
    try_swap(n, dx, 1)
}

/// Move into (dx, dy) if that tile is loaded and empty.
fn try_swap<T: Tile>(n: &Neighborhood<T>, dx: isize, dy: isize) -> Action<T> {
    if n.get(dx, dy) == Some(T::EMPTY) {
        Action::Swap { dx, dy }
    } else {
        Action::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{chunk::Chunk, neighborhood::ChunkGrid, Rule, Tile};
    use rand::SeedableRng;

    /// A tile type unrelated to falling sand, proving the behaviours are generic.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum T {
        Empty,
        Grain,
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
    }

    /// Chunk (0, 0) at the centre, plus chunk (0, 1) below it when `with_below`.
    fn chunks(with_below: bool) -> Vec<Chunk<T>> {
        let mut v = vec![Chunk::new(4, 4, 0, 0)];
        if with_below {
            v.push(Chunk::new(4, 4, 0, 1));
        }
        v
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
    fn fall_down_moves_into_empty_below() {
        let c = chunks(false);
        let g = grid(&c);
        assert_eq!(fall_down(&Neighborhood::new(&g, 1, 1), &mut rng(0)), Action::Swap { dx: 0, dy: 1 });
    }

    #[test]
    fn fall_down_is_blocked_by_anything_not_empty() {
        let mut c = chunks(false);
        c[0].tiles[9] = T::Wall; // (1, 2)
        let g = grid(&c);
        assert_eq!(fall_down(&Neighborhood::new(&g, 1, 1), &mut rng(0)), Action::None);
    }

    #[test]
    fn fall_down_crosses_into_loaded_chunk_but_not_unloaded() {
        let loaded = chunks(true);
        let g = grid(&loaded);
        assert_eq!(fall_down(&Neighborhood::new(&g, 1, 3), &mut rng(0)), Action::Swap { dx: 0, dy: 1 });
        let unloaded = chunks(false);
        let g = grid(&unloaded);
        assert_eq!(fall_down(&Neighborhood::new(&g, 1, 3), &mut rng(0)), Action::None);
    }

    #[test]
    fn fall_diagonal_picks_both_sides_across_seeds() {
        let c = chunks(false);
        let g = grid(&c);
        let n = Neighborhood::new(&g, 1, 1);
        let moves: Vec<_> = (0..32).map(|seed| fall_diagonal(&n, &mut rng(seed))).collect();
        assert!(moves.contains(&Action::Swap { dx: -1, dy: 1 }));
        assert!(moves.contains(&Action::Swap { dx: 1, dy: 1 }));
        assert!(moves.iter().all(|m| matches!(m, Action::Swap { dx: -1 | 1, dy: 1 })));
    }

    #[test]
    fn fall_diagonal_blocked_on_both_sides_does_nothing() {
        let mut c = chunks(false);
        c[0].tiles[8] = T::Wall; // (0, 2)
        c[0].tiles[10] = T::Grain; // (2, 2)
        let g = grid(&c);
        let n = Neighborhood::new(&g, 1, 1);
        assert!((0..16).all(|seed| fall_diagonal(&n, &mut rng(seed)) == Action::None));
    }
}
