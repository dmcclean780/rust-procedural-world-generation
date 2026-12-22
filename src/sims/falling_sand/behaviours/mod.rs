pub mod liquid;
pub mod powder;
pub mod reaction;

use rand::{Rng, rngs::StdRng};

use crate::engine::{Action, Tile, neighborhood::Neighborhood};

/// Left and right in random order: try the first, fall back to the second.
fn random_sides(rng: &mut StdRng) -> [isize; 2] {
    if rng.random_bool(0.5) {
        [1, -1]
    } else {
        [-1, 1]
    }
}

/// Whether `mover` may move into `target`: loaded and strictly lighter.
fn lighter<T: Tile>(mover: T, target: Option<T>) -> bool {
    target.is_some_and(|t| t.density() < mover.density())
}

/// Swap into (dx, dy) if it is lighter, with chance (mover - target) / mover: certain into
/// empty space, slower the closer the two densities are (sand sinks slowly through water).
fn try_displace<T: Tile>(n: &Neighborhood<T>, dx: isize, dy: isize, rng: &mut StdRng) -> Action<T> {
    let (mover, target) = (n.tile(), n.get(dx, dy));
    match target {
        Some(t) if lighter(mover, target) => {
            let (m, t) = (mover.density() as f64, t.density() as f64);
            if t == 0.0 || rng.random_bool((m - t) / m) {
                Action::Swap { dx, dy }
            } else {
                Action::Wait // could move, didn't this time: try again next tick
            }
        }
        _ => Action::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{
        Action, Rule, Tile,
        chunk::Chunk,
        neighborhood::{ChunkGrid, Neighborhood},
    };
    use rand::{SeedableRng, rngs::StdRng};

    /// Densities 0 / 100 / 160 / 255, unrelated to falling sand's elements.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum D {
        Empty,
        Light,
        Heavy,
        Wall,
    }

    impl Tile for D {
        const EMPTY: Self = D::Empty;
        const PALETTE: &'static [(Self, &'static str)] = &[];
        const DEFAULT_BRUSH: Self = D::Heavy;
        fn rgba(self) -> [u8; 4] {
            [0; 4]
        }
        fn rules(self) -> &'static [Rule<Self>] {
            &[]
        }
        fn density(self) -> u8 {
            match self {
                D::Empty => 0,
                D::Light => 100,
                D::Heavy => 160,
                D::Wall => 255,
            }
        }
    }

    #[test]
    fn lighter_means_loaded_and_strictly_less_dense() {
        assert!(lighter(D::Heavy, Some(D::Empty)));
        assert!(lighter(D::Heavy, Some(D::Light)));
        assert!(
            !lighter(D::Heavy, Some(D::Heavy)),
            "equal densities never swap"
        );
        assert!(!lighter(D::Heavy, Some(D::Wall)));
        assert!(!lighter(D::Heavy, None), "unloaded");
    }

    /// How often `try_displace` moves a Heavy at (1, 1) into `below` at (1, 2), over 1000 seeds.
    fn displace_rate(below: D) -> f64 {
        let mut chunks = [Chunk::<D>::new(4, 4, 0, 0)];
        chunks[0].tiles[5] = D::Heavy;
        chunks[0].tiles[9] = below;
        let mut g: ChunkGrid<D> = [None; 9];
        g[4] = Some(&chunks[0]);
        let n = Neighborhood::new(&g, 1, 1);
        let moved = (0..1000)
            .filter(|&seed| {
                try_displace(&n, 0, 1, &mut StdRng::seed_from_u64(seed))
                    == Action::Swap { dx: 0, dy: 1 }
            })
            .count();
        moved as f64 / 1000.0
    }

    #[test]
    fn displacement_chance_is_scaled_by_density_gap() {
        assert_eq!(displace_rate(D::Empty), 1.0);
        let into_light = displace_rate(D::Light); // (160 - 100) / 160 = 0.375
        assert!((into_light - 0.375).abs() < 0.05, "{into_light}");
        assert_eq!(displace_rate(D::Heavy), 0.0);
        assert_eq!(displace_rate(D::Wall), 0.0);
    }
}
