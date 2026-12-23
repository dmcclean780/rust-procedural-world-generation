use rand::{Rng, rngs::StdRng};

use super::resistance;
use crate::engine::{Action, Tile, grid_math::plot_line, neighborhood::Neighborhood};

/// Velocity units per tile: velocity is in 1/16 tile per tick.
const TILE: i32 = 16;

type Offset = (isize, isize);

/// Move by this tile's velocity under its gravity, through anything `resistance` lets it
/// enter. Drag from the densest tile passed slows it; on hitting something it bounces by
/// its elasticity, half back and half sideways; resting on something, friction slows it.
/// A tile at rest on something does nothing, so the slide, flow and spread rules can run.
///
/// shortcut: the world checks only the move's two ends, not the path between, so a path
/// through a tile that moved this tick is accepted; trace at commit time if tunnelling shows.
pub fn fly<T: Tile>(n: &Neighborhood<T>, rng: &mut StdRng) -> Action<T> {
    let me = n.tile();
    let fall = Fall::of(n);
    let free_ahead = 1.0 - fall.resist(0, fall.down);
    if me.velocity() == (0, 0) && free_ahead == 0.0 {
        return Action::None;
    }
    let v = accelerate(me, free_ahead);
    // One short of a chunk, so the floor check one tile beyond still lands in a neighbour.
    let (w, h) = (n.width() as isize - 1, n.height() as isize - 1);
    let target = (tiles(v.0, rng).clamp(-w, w), tiles(v.1, rng).clamp(-h, h));
    let (at, drag, hit) = fall.trace(target);
    let mut v = (scale(v.0, 1.0 - drag), scale(v.1, 1.0 - drag));
    if let Some(blocked) = hit {
        v = fall.bounce(at, blocked, v, rng);
    }
    if fall.on_floor(at) {
        v = fall.rest_on_floor(v, rng);
    }
    let moved = me.with_velocity(clamp(v, me.max_speed()));
    match n.get(at.0, at.1) {
        Some(displaced) if at != (0, 0) => Action::Pair {
            dx: at.0,
            dy: at.1,
            tile: displaced,
            other: moved,
        },
        _ if moved != me => Action::Become(moved),
        _ => Action::None,
    }
}

/// A tile's view of the world while it moves: what resists it, and which way is down.
struct Fall<'a, 'n, T> {
    n: &'a Neighborhood<'n, T>,
    me: T,
    rising: bool,
    /// +1 for tiles that sink, -1 for tiles that rise.
    down: isize,
}

impl<'a, 'n, T: Tile> Fall<'a, 'n, T> {
    fn of(n: &'a Neighborhood<'n, T>) -> Self {
        let me = n.tile();
        let rising = me.gravity() < 0;
        Self {
            n,
            me,
            rising,
            down: if rising { -1 } else { 1 },
        }
    }

    fn resist(&self, dx: isize, dy: isize) -> f64 {
        resistance(self.me, self.n.get(dx, dy), self.rising)
    }

    /// Walk the line towards `target`: the last tile reached, the densest drag passed, and
    /// the tile that blocked the way, if any.
    fn trace(&self, target: Offset) -> (Offset, f64, Option<Offset>) {
        let (mut at, mut drag) = ((0, 0), 0.0f64);
        for p in plot_line(0, 0, target.0, target.1).into_iter().skip(1) {
            let r = self.resist(p.0, p.1);
            if r >= 1.0 {
                return (at, drag, Some(p));
            }
            (at, drag) = (p, drag.max(r));
        }
        (at, drag, None)
    }

    /// The velocity of the tile at `p`, at rest if unloaded.
    fn lead(&self, p: Offset) -> (i32, i32) {
        let (vx, vy) = self.n.get(p.0, p.1).map_or((0, 0), |t| t.velocity());
        (vx as i32, vy as i32)
    }

    /// Whether the tile at `at` rests on something that isn't falling away from it.
    fn on_floor(&self, at: Offset) -> bool {
        let below = (at.0, at.1 + self.down);
        self.resist(below.0, below.1) >= 1.0 && !away(self.down as i32, self.lead(below).1)
    }

    /// Velocity after `blocked` stopped it at `at`. A blocker moving away on an axis is
    /// followed at its pace, not hit (a poured stream keeps its speed). Each axis that hit
    /// keeps `elasticity` of its speed: a sideways hit reflects it, a vertical hit sends half
    /// back and half to the side (the way it was already moving, else a random one). A
    /// bounce under one tile a tick is absorbed, so tiles come to rest.
    fn bounce(&self, at: Offset, blocked: Offset, v: (i32, i32), rng: &mut StdRng) -> (i32, i32) {
        let (hit_x, hit_y) = self.axes_hit(at, blocked);
        let lead = self.lead(blocked);
        let (mut vx, mut vy) = v;
        if hit_x {
            vx = if away(vx, lead.0) {
                follow(vx, lead.0)
            } else {
                absorb(-self.keep(vx))
            };
        }
        if hit_y && away(vy, lead.1) {
            vy = follow(vy, lead.1);
        } else if hit_y {
            let half = self.keep(vy.abs()) / 2;
            vx += sideways(vx, rng) * half;
            vy = absorb(-vy.signum() * half);
        }
        (vx, vy)
    }

    /// Which axes a step from `at` into `blocked` hit. A diagonal step hits the axis whose
    /// single step is blocked too, or both when neither (or both) single steps are open.
    fn axes_hit(&self, at: Offset, blocked: Offset) -> (bool, bool) {
        let step = (blocked.0 - at.0, blocked.1 - at.1);
        let diagonal = step.0 != 0 && step.1 != 0;
        let side_open = diagonal && self.resist(at.0 + step.0, at.1) < 1.0;
        let floor_open = diagonal && self.resist(at.0, at.1 + step.1) < 1.0;
        let corner = side_open && floor_open;
        (
            step.0 != 0 && (!side_open || corner),
            step.1 != 0 && (!floor_open || corner),
        )
    }

    /// The share of speed `s` this tile keeps on impact.
    fn keep(&self, s: i32) -> i32 {
        s * self.me.elasticity() as i32 / u8::MAX as i32
    }

    /// On a floor: it holds the tile up, and friction slows it sideways.
    fn rest_on_floor(&self, (vx, vy): (i32, i32), rng: &mut StdRng) -> (i32, i32) {
        let loss = share(vx.abs(), self.me.friction() as i32, u8::MAX as i32, rng);
        let vy = if vy.signum() as isize == self.down {
            0
        } else {
            vy
        };
        (vx - vx.signum() * loss.min(vx.abs()), vy)
    }
}

/// Velocity after a tick of gravity. Falling from rest (or already falling) moves at least
/// as fast as the old one-tile rules did: a tile a tick into air, the old chance otherwise.
fn accelerate<T: Tile>(me: T, free_ahead: f64) -> (i32, i32) {
    let (vx, vy) = me.velocity();
    let g = me.gravity() as i32;
    let mut vy = vy as i32 + g;
    if vy == 0 || vy.signum() == g.signum() {
        let least = (TILE as f64 * free_ahead).round() as i32;
        vy = g.signum() * vy.abs().max(least);
    }
    (vx as i32, vy)
}

/// Whole tiles to move for velocity `v` this tick, rounding the fraction up at random in
/// proportion, so no sub-tile position needs storing.
fn tiles(v: i32, rng: &mut StdRng) -> isize {
    share(v, 1, TILE, rng) as isize
}

/// `v * num / den`, its fraction rounded up at random in proportion: exact on average.
fn share(v: i32, num: i32, den: i32, rng: &mut StdRng) -> i32 {
    let p = v.abs() * num;
    let n = p / den + i32::from(rng.random_range(0..den) < p % den);
    n * v.signum()
}

fn scale(v: i32, by: f64) -> i32 {
    (v as f64 * by).round() as i32
}

/// The side a vertical hit scatters to: the way `vx` already goes, else a random one.
fn sideways(vx: i32, rng: &mut StdRng) -> i32 {
    match vx.signum() {
        0 if rng.random_bool(0.5) => 1,
        0 => -1,
        s => s,
    }
}

/// Whether a blocker moving at `lead` is moving away from a tile moving at `v`.
fn away(v: i32, lead: i32) -> bool {
    lead != 0 && lead.signum() == v.signum()
}

/// Speed `v` slowed to keep behind a blocker moving away at `lead`.
fn follow(v: i32, lead: i32) -> i32 {
    v.signum() * v.abs().min(lead.abs())
}

/// A bounce slower than one tile a tick dies out.
fn absorb(v: i32) -> i32 {
    if v.abs() < TILE { 0 } else { v }
}

fn clamp((vx, vy): (i32, i32), max: u8) -> (i8, i8) {
    let m = max as i32;
    (vx.clamp(-m, m) as i8, vy.clamp(-m, m) as i8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Rule, chunk::Chunk, neighborhood::ChunkGrid};
    use rand::SeedableRng;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum K {
        Empty,
        /// Falls, keeps nothing on impact, stops dead sideways.
        Grain,
        /// Falls, keeps all its speed on impact, never slows sideways.
        Bouncy,
        /// Like Grain but loses only a quarter of its sideways speed a tick on the floor.
        Skid,
        /// Lighter than Grain but not airy: Grain sinks through it with resistance 100/160.
        Fluid,
        /// Rises through Empty.
        Gas,
        Wall,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct M {
        kind: K,
        v: (i8, i8),
    }

    impl Tile for M {
        const EMPTY: Self = M::at_rest(K::Empty);
        const PALETTE: &'static [(Self, &'static str)] = &[];
        const DEFAULT_BRUSH: Self = M::at_rest(K::Grain);
        fn rgba(self) -> [u8; 4] {
            [0; 4]
        }
        fn rules(self) -> &'static [Rule<Self>] {
            &[]
        }
        fn density(self) -> u8 {
            match self.kind {
                K::Gas => 10,
                K::Empty => 50,
                K::Fluid => 100,
                K::Grain | K::Bouncy | K::Skid => 160,
                K::Wall => 255,
            }
        }
        fn velocity(self) -> (i8, i8) {
            self.v
        }
        fn with_velocity(self, v: (i8, i8)) -> Self {
            M { v, ..self }
        }
        fn gravity(self) -> i8 {
            match self.kind {
                K::Grain | K::Bouncy | K::Skid => 2,
                K::Gas => -2,
                _ => 0,
            }
        }
        fn max_speed(self) -> u8 {
            match self.kind {
                K::Grain => 64,
                K::Bouncy | K::Skid => 127,
                K::Gas => 32,
                _ => 0,
            }
        }
        fn elasticity(self) -> u8 {
            match self.kind {
                K::Bouncy => 255,
                _ => 0,
            }
        }
        fn friction(self) -> u8 {
            match self.kind {
                K::Bouncy => 0,
                K::Skid => 64,
                _ => 255,
            }
        }
    }

    impl M {
        const fn at_rest(kind: K) -> Self {
            M { kind, v: (0, 0) }
        }
        fn moving(kind: K, v: (i8, i8)) -> Self {
            M { kind, v }
        }
    }

    /// One 8x8 chunk (outside it is unloaded, so blocked) holding `cells` as ((x, y), tile).
    fn chunk(cells: &[((usize, usize), M)]) -> Chunk<M> {
        let mut c = Chunk::new(8, 8, 0, 0);
        for &((x, y), t) in cells {
            c.tiles[y * 8 + x] = t;
        }
        c
    }

    /// What `fly` does for the tile at `at` in `c`, under `seed`.
    fn fly_at(c: &Chunk<M>, at: (usize, usize), seed: u64) -> Action<M> {
        let mut g: ChunkGrid<M> = [None; 9];
        g[4] = Some(c);
        fly(
            &Neighborhood::new(&g, at.0, at.1),
            &mut StdRng::seed_from_u64(seed),
        )
    }

    /// The (dx, dy) and new velocity of a move, or panic if `a` isn't one.
    fn moved(a: Action<M>) -> ((isize, isize), (i8, i8)) {
        match a {
            Action::Pair { dx, dy, other, .. } => ((dx, dy), other.v),
            a => panic!("expected a move, got {a:?}"),
        }
    }

    #[test]
    fn from_rest_in_air_falls_one_tile_like_the_old_rules() {
        let c = chunk(&[((3, 0), M::at_rest(K::Grain))]);
        for seed in 0..16 {
            assert_eq!(moved(fly_at(&c, (3, 0), seed)), ((0, 1), (0, 16)));
        }
    }

    #[test]
    fn falling_accelerates_by_gravity() {
        let c = chunk(&[((3, 0), M::moving(K::Grain, (0, 38)))]);
        let ends: Vec<_> = (0..32).map(|s| moved(fly_at(&c, (3, 0), s))).collect();
        // 40/16 = 2.5 tiles: rounds to 2 or 3 at random, and velocity grew by 2
        assert!(ends.contains(&((0, 2), (0, 40))));
        assert!(ends.contains(&((0, 3), (0, 40))));
        assert!(ends.iter().all(|&(d, _)| d == (0, 2) || d == (0, 3)));
    }

    #[test]
    fn speed_is_capped_at_max_speed() {
        let c = chunk(&[((3, 0), M::moving(K::Grain, (0, 64)))]);
        assert_eq!(moved(fly_at(&c, (3, 0), 0)), ((0, 4), (0, 64)));
    }

    #[test]
    fn a_move_never_reaches_past_the_adjacent_chunk() {
        let c = Chunk::new(4, 4, 0, 0);
        let mut c = c;
        c.tiles[13] = M::moving(K::Bouncy, (0, 127)); // (1, 3): the bottom row
        let below = Chunk::new(4, 4, 0, 1);
        let mut g: ChunkGrid<M> = [None; 9];
        g[4] = Some(&c);
        g[7] = Some(&below);
        let a = fly(&Neighborhood::new(&g, 1, 3), &mut StdRng::seed_from_u64(0));
        assert_eq!(moved(a).0, (0, 3), "clamped to one short of a chunk height");
    }

    #[test]
    fn an_inelastic_tile_stops_on_the_tile_above_a_wall() {
        let c = chunk(&[
            ((3, 0), M::moving(K::Grain, (0, 64))),
            ((3, 3), M::at_rest(K::Wall)),
        ]);
        assert_eq!(moved(fly_at(&c, (3, 0), 0)), ((0, 2), (0, 0)));
    }

    #[test]
    fn an_elastic_tile_bounces_back_up_and_scatters_sideways() {
        let c = chunk(&[
            ((3, 0), M::moving(K::Bouncy, (0, 62))),
            ((3, 3), M::at_rest(K::Wall)),
        ]);
        let sides: Vec<_> = (0..32).map(|s| moved(fly_at(&c, (3, 0), s))).collect();
        // hit at 64: half of it bounces up, half goes to a random side
        assert!(sides.contains(&((0, 2), (32, -32))));
        assert!(sides.contains(&((0, 2), (-32, -32))));
        assert!(
            sides
                .iter()
                .all(|&(d, v)| d == (0, 2) && v.0.abs() == 32 && v.1 == -32)
        );
    }

    #[test]
    fn sideways_speed_keeps_its_direction_on_impact() {
        let c = chunk(&[
            ((3, 0), M::moving(K::Bouncy, (8, 62))),
            ((3, 1), M::at_rest(K::Wall)),
            ((4, 1), M::at_rest(K::Wall)),
        ]);
        for seed in 0..16 {
            let (_, v) = moved_or_become(fly_at(&c, (3, 0), seed));
            assert!(v.0 > 8, "kept its rightward direction: {v:?}");
        }
    }

    /// The new velocity of a move or a speed change.
    fn moved_or_become(a: Action<M>) -> ((isize, isize), (i8, i8)) {
        match a {
            Action::Become(t) => ((0, 0), t.v),
            a => moved(a),
        }
    }

    #[test]
    fn a_tile_following_one_falling_away_keeps_pace_instead_of_bouncing() {
        let c = chunk(&[
            ((3, 0), M::moving(K::Bouncy, (0, 46))),
            ((3, 2), M::moving(K::Bouncy, (0, 40))),
        ]);
        for seed in 0..16 {
            assert_eq!(moved(fly_at(&c, (3, 0), seed)), ((0, 1), (0, 40)));
        }
    }

    #[test]
    fn a_small_bounce_is_absorbed() {
        // hits at 18: half bounces (9), below one tile a tick, so it settles
        let c = chunk(&[
            ((3, 0), M::moving(K::Bouncy, (0, 16))),
            ((3, 1), M::at_rest(K::Wall)),
        ]);
        let (_, v) = moved_or_become(fly_at(&c, (3, 0), 0));
        assert_eq!(v.1, 0);
        assert_eq!(v.0.abs(), 9);
    }

    #[test]
    fn a_tile_resting_on_something_does_nothing() {
        let c = chunk(&[
            ((3, 0), M::at_rest(K::Grain)),
            ((3, 1), M::at_rest(K::Wall)),
        ]);
        assert_eq!(fly_at(&c, (3, 0), 0), Action::None);
    }

    #[test]
    fn friction_slows_a_tile_sliding_on_the_floor() {
        // Grain has full friction: one tick on the floor stops it
        let c = chunk(&[
            ((3, 6), M::moving(K::Grain, (40, 0))),
            ((3, 7), M::at_rest(K::Wall)),
            ((4, 7), M::at_rest(K::Wall)),
            ((5, 7), M::at_rest(K::Wall)),
            ((6, 7), M::at_rest(K::Wall)),
        ]);
        let (_, v) = moved_or_become(fly_at(&c, (3, 6), 0));
        assert_eq!(v, (0, 0));
    }

    #[test]
    fn friction_takes_its_exact_share_on_average_even_at_low_speed() {
        // 64/255 of 6 is 1.5 a tick: rounded at random, not always up to 2
        let floor: Vec<_> = (2..=4).map(|x| ((x, 7), M::at_rest(K::Wall))).collect();
        let mut cells = floor.clone();
        cells.push(((3, 6), M::moving(K::Skid, (6, 0))));
        let c = chunk(&cells);
        let left: Vec<i8> = (0..400)
            .map(|s| moved_or_become(fly_at(&c, (3, 6), s)).1.0)
            .collect();
        assert!(left.iter().all(|&vx| vx == 4 || vx == 5), "{left:?}");
        let mean = left.iter().map(|&vx| vx as f64).sum::<f64>() / 400.0;
        assert!((mean - 4.5).abs() < 0.1, "mean {mean}");
    }

    #[test]
    fn sinking_through_a_lighter_fluid_is_slowed_by_drag() {
        let c = chunk(&[
            ((3, 0), M::at_rest(K::Grain)),
            ((3, 1), M::at_rest(K::Fluid)),
        ]);
        let moves = (0..400)
            .filter(|&s| matches!(fly_at(&c, (3, 0), s), Action::Pair { dx: 0, dy: 1, .. }))
            .count() as f64
            / 400.0;
        assert!(
            (moves - 0.375).abs() < 0.06,
            "moves like the old 0.375 chance: {moves}"
        );
        let fast = chunk(&[
            ((3, 0), M::moving(K::Grain, (0, 62))),
            ((3, 1), M::at_rest(K::Fluid)),
        ]);
        for s in 0..16 {
            let (_, v) = moved_or_become(fly_at(&fast, (3, 0), s));
            assert!(v.1 < 62, "drag slowed it: {v:?}");
        }
    }

    #[test]
    fn a_gas_rises() {
        let c = chunk(&[((3, 5), M::at_rest(K::Gas))]);
        let ups = (0..64)
            .filter_map(|s| match fly_at(&c, (3, 5), s) {
                Action::Pair { dx, dy, .. } => Some((dx, dy)),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(!ups.is_empty());
        assert!(ups.iter().all(|&(dx, dy)| dx == 0 && dy < 0), "{ups:?}");
    }
}
