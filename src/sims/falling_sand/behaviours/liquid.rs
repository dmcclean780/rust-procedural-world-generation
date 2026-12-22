use rand::rngs::StdRng;

use super::{lighter, random_sides, try_displace};
use crate::engine::{Action, Tile, neighborhood::Neighborhood};

/// Spread of a liquid with viscosity 0; each point of viscosity spreads one tile less.
const MAX_SPREAD: u8 = 15;

/// Spread sideways to the farthest lighter tile within reach, trying a random side first.
pub fn flow<T: Tile>(n: &Neighborhood<T>, rng: &mut StdRng) -> Action<T> {
    let Some(viscosity) = n.tile().viscosity() else {
        return Action::None;
    };
    // Neighborhood reaches at most one chunk sideways.
    let spread = (MAX_SPREAD.saturating_sub(viscosity) as usize).min(n.width()) as isize;
    random_sides(rng)
        .into_iter()
        .find_map(|dir| farthest_lighter(n, dir, spread))
        .map_or(Action::None, |dx| try_displace(n, dx, 0, rng))
}

/// The farthest offset `dir * d` (1 <= d <= spread) reachable through lighter tiles only.
fn farthest_lighter<T: Tile>(n: &Neighborhood<T>, dir: isize, spread: isize) -> Option<isize> {
    let me = n.tile();
    (1..=spread)
        .map(|d| d * dir)
        .take_while(|&dx| lighter(me, n.get(dx, 0)))
        .last()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Rule, chunk::Chunk, neighborhood::ChunkGrid};
    use rand::SeedableRng;

    /// Liquid spreads 3 (viscosity 12), Runny spreads 5 (viscosity 10), Thick doesn't
    /// spread (viscosity 15), Wall isn't a liquid.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum T {
        Empty,
        Liquid,
        Runny,
        Thick,
        Wall,
    }

    impl Tile for T {
        const EMPTY: Self = T::Empty;
        const PALETTE: &'static [(Self, &'static str)] = &[];
        const DEFAULT_BRUSH: Self = T::Liquid;
        fn rgba(self) -> [u8; 4] {
            [0; 4]
        }
        fn rules(self) -> &'static [Rule<Self>] {
            &[]
        }
        fn viscosity(self) -> Option<u8> {
            match self {
                T::Liquid => Some(12),
                T::Runny => Some(10),
                T::Thick => Some(15),
                T::Empty | T::Wall => None,
            }
        }
    }

    /// Chunks of `width` x 4 at the given chunk x coordinates (row 0), each with a wall
    /// floor along y = 2 for the liquid at y = 1 to rest on.
    fn row_of_chunks(width: usize, xs: &[i32]) -> Vec<Chunk<T>> {
        xs.iter()
            .map(|&x| {
                let mut c = Chunk::new(width, 4, x, 0);
                c.tiles[2 * width..3 * width].fill(T::Wall);
                c
            })
            .collect()
    }

    /// Set the floor tile (y = 2) under centre-chunk column x.
    fn floor(mut chunks: Vec<Chunk<T>>, x: usize, tile: T) -> Vec<Chunk<T>> {
        let w = chunks[0].width;
        chunks[0].tiles[2 * w + x] = tile;
        chunks
    }

    fn grid(chunks: &[Chunk<T>]) -> ChunkGrid<'_, T> {
        let mut g: ChunkGrid<T> = [None; 9];
        for c in chunks {
            g[((c.y + 1) * 3 + (c.x + 1)) as usize] = Some(c);
        }
        g
    }

    /// Every distinct action `flow` takes for the tile at (x, 1) over 32 seeds.
    fn outcomes(chunks: &[Chunk<T>], x: usize) -> Vec<Action<T>> {
        let g = grid(chunks);
        let n = Neighborhood::new(&g, x, 1);
        let mut seen: Vec<Action<T>> = Vec::new();
        for seed in 0..32 {
            let action = flow(&n, &mut StdRng::seed_from_u64(seed));
            if !seen.contains(&action) {
                seen.push(action);
            }
        }
        seen.sort_by_key(|a| match a {
            Action::Swap { dx, .. } => *dx,
            _ => 0,
        });
        seen
    }

    fn swap(dx: isize) -> Action<T> {
        Action::Swap { dx, dy: 0 }
    }

    /// Centre chunk (index 0 of the slice) with `tile` placed at (x, 1).
    fn with(mut chunks: Vec<Chunk<T>>, cells: &[(usize, T)]) -> Vec<Chunk<T>> {
        let w = chunks[0].width;
        for &(x, tile) in cells {
            chunks[0].tiles[w + x] = tile;
        }
        chunks
    }

    #[test]
    fn jumps_to_farthest_empty_within_spread_on_either_side() {
        let c = with(row_of_chunks(8, &[0]), &[(4, T::Liquid)]);
        assert_eq!(outcomes(&c, 4), vec![swap(-3), swap(3)]);
    }

    #[test]
    fn a_wall_stops_flow_even_with_open_floor_beyond_it() {
        let c = floor(
            with(row_of_chunks(8, &[0]), &[(4, T::Liquid), (6, T::Wall)]),
            7,
            T::Empty,
        );
        assert_eq!(outcomes(&c, 4), vec![swap(-3), swap(1)]);
    }

    #[test]
    fn stops_before_a_wall() {
        let c = with(
            row_of_chunks(8, &[0]),
            &[(4, T::Liquid), (2, T::Wall), (6, T::Wall)],
        );
        assert_eq!(outcomes(&c, 4), vec![swap(-1), swap(1)]);
    }

    #[test]
    fn stops_at_unloaded_chunk_but_crosses_into_loaded_one() {
        let alone = with(row_of_chunks(8, &[0]), &[(6, T::Liquid), (5, T::Wall)]);
        assert_eq!(outcomes(&alone, 6), vec![swap(1)]);
        let with_neighbour = with(row_of_chunks(8, &[0, 1]), &[(6, T::Liquid), (5, T::Wall)]);
        assert_eq!(outcomes(&with_neighbour, 6), vec![swap(3)]);
    }

    #[test]
    fn takes_the_other_side_when_one_is_blocked() {
        let c = with(row_of_chunks(8, &[0]), &[(4, T::Liquid), (3, T::Wall)]);
        assert_eq!(outcomes(&c, 4), vec![swap(3)]);
    }

    #[test]
    fn does_nothing_when_both_sides_are_blocked() {
        let c = with(
            row_of_chunks(8, &[0]),
            &[(4, T::Liquid), (3, T::Wall), (5, T::Liquid)],
        );
        assert_eq!(outcomes(&c, 4), vec![Action::None]);
    }

    #[test]
    fn non_liquids_and_too_viscous_liquids_do_not_flow() {
        let wall = with(row_of_chunks(8, &[0]), &[(4, T::Wall)]);
        assert_eq!(outcomes(&wall, 4), vec![Action::None]);
        let thick = with(row_of_chunks(8, &[0]), &[(4, T::Thick)]);
        assert_eq!(outcomes(&thick, 4), vec![Action::None]);
    }

    #[test]
    fn spread_is_capped_at_one_chunk_width() {
        // spread 5 in 4-wide chunks with loaded neighbours both sides: reach stops at 4
        let c = with(row_of_chunks(4, &[0, -1, 1]), &[(1, T::Runny)]);
        assert_eq!(outcomes(&c, 1), vec![swap(-4), swap(4)]);
    }
}
