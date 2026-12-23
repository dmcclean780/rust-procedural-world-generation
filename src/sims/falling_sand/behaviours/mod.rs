pub mod gas;
pub mod liquid;
pub mod momentum;
pub mod powder;
pub mod reaction;

use rand::{Rng, rngs::StdRng};

use crate::engine::{Action, Tile, neighborhood::Neighborhood};

/// Always wait: a last rule that keeps the chunk awake for a tile that must act again later.
pub fn wait<T: Tile>(_: &Neighborhood<T>, _: &mut StdRng) -> Action<T> {
    Action::Wait
}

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

/// Whether `t` is air or a gas: no denser than EMPTY.
fn airy<T: Tile>(t: T) -> bool {
    t.density() <= T::EMPTY.density()
}

/// How much `medium` resists `mover` moving into it: 0 is free, 1 is blocked (or unloaded).
/// Sinkers pass freely through air and gas, and through a lighter fluid at (mover - medium) /
/// mover; risers pass through a heavier, permeable tile at (medium - mover) / medium scaled
/// by its permeability (steam seeps slowly through sand).
fn resistance<T: Tile>(mover: T, medium: Option<T>, rising: bool) -> f64 {
    let enterable = if rising {
        may_rise(mover, medium)
    } else {
        lighter(mover, medium)
    };
    let Some(t) = medium.filter(|_| enterable) else {
        return 1.0;
    };
    let (m, d) = (mover.density() as f64, t.density() as f64);
    if rising {
        1.0 - (d - m) / d * t.permeability() as f64 / u8::MAX as f64
    } else if airy(t) {
        0.0
    } else {
        d / m
    }
}

/// Swap into (dx, dy) with chance 1 - resistance: certain into air, slower the closer the
/// densities are (sand sinks slowly through water). A lost roll waits, to try again next tick.
fn try_move<T: Tile>(
    n: &Neighborhood<T>,
    dx: isize,
    dy: isize,
    rng: &mut StdRng,
    rising: bool,
) -> Action<T> {
    let r = resistance(n.tile(), n.get(dx, dy), rising);
    if r >= 1.0 {
        Action::None
    } else if rng.random_bool(1.0 - r) {
        Action::Swap { dx, dy }
    } else {
        Action::Wait
    }
}

/// Sink into (dx, dy) if it is lighter (see `resistance`).
fn try_displace<T: Tile>(n: &Neighborhood<T>, dx: isize, dy: isize, rng: &mut StdRng) -> Action<T> {
    try_move(n, dx, dy, rng, false)
}

/// Whether gas `mover` may move into `target`: loaded, heavier, and not sealed.
fn may_rise<T: Tile>(mover: T, target: Option<T>) -> bool {
    target.is_some_and(|t| t.density() > mover.density() && t.permeability() > 0)
}

/// The gas mirror of `try_displace`: rise into (dx, dy) if `may_rise` allows it.
fn try_rise<T: Tile>(n: &Neighborhood<T>, dx: isize, dy: isize, rng: &mut StdRng) -> Action<T> {
    try_move(n, dx, dy, rng, true)
}

/// Spread of a fluid with viscosity 0; each point of viscosity spreads one tile less.
const MAX_SPREAD: u8 = 15;

/// Spread sideways to the farthest tile `may_enter` allows within reach, trying a random
/// side first, and `try_move` there. Liquids and gases differ only in those two tests.
fn spread_sideways<T: Tile>(
    n: &Neighborhood<T>,
    rng: &mut StdRng,
    may_enter: fn(T, Option<T>) -> bool,
    try_move: fn(&Neighborhood<T>, isize, isize, &mut StdRng) -> Action<T>,
) -> Action<T> {
    let Some(viscosity) = n.tile().viscosity() else {
        return Action::None;
    };
    // Neighborhood reaches at most one chunk sideways.
    let spread = (MAX_SPREAD.saturating_sub(viscosity) as usize).min(n.width()) as isize;
    random_sides(rng)
        .into_iter()
        .find_map(|dir| farthest(n, dir, spread, may_enter))
        .map_or(Action::None, |dx| try_move(n, dx, 0, rng))
}

/// The farthest offset `dir * d` (1 <= d <= spread) reachable through enterable tiles only.
fn farthest<T: Tile>(
    n: &Neighborhood<T>,
    dir: isize,
    spread: isize,
    may_enter: fn(T, Option<T>) -> bool,
) -> Option<isize> {
    let me = n.tile();
    (1..=spread)
        .map(|d| d * dir)
        .take_while(|&dx| may_enter(me, n.get(dx, 0)))
        .last()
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

    /// Densities 30 / 50 / 100 / 160 / 255, unrelated to falling sand's elements.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum D {
        Gas,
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
                D::Gas => 30,
                D::Empty => 50,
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
        assert_eq!(
            displace_rate(D::Gas),
            1.0,
            "gas is as easy to fall through as air"
        );
        let into_light = displace_rate(D::Light); // (160 - 100) / 160 = 0.375
        assert!((into_light - 0.375).abs() < 0.05, "{into_light}");
        assert_eq!(displace_rate(D::Heavy), 0.0);
        assert_eq!(displace_rate(D::Wall), 0.0);
    }
}
