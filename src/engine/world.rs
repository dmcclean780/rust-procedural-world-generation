use crate::engine::{
    Tile,
    chunk::{Change, Chunk, ChunkUpdate},
    neighborhood::ChunkGrid,
};
use rand::{SeedableRng, rngs::StdRng};
use rayon::prelude::*;
use std::collections::HashMap;

pub type ChunkCoord = (i32, i32);

pub struct World<T> {
    alive_chunks: HashMap<ChunkCoord, Chunk<T>>,
    dead_chunks: HashMap<ChunkCoord, Chunk<T>>,
    pub chunk_width: usize,
    pub chunk_height: usize,
    seed: u64,
    tick: u64,
}

impl<T: Tile> World<T> {
    pub fn new(
        chunk_width: usize,
        chunk_height: usize,
        chunk_x_num: i32,
        chunk_y_num: i32,
    ) -> Self {
        let mut chunks = HashMap::new();

        for y in 0..chunk_y_num {
            for x in 0..chunk_x_num {
                let coord = (x, y);
                chunks.insert(coord, Chunk::new(chunk_width, chunk_height, x, y));
            }
        }

        Self {
            alive_chunks: chunks,
            dead_chunks: HashMap::new(),
            chunk_width,
            chunk_height,
            seed: 0,
            tick: 0,
        }
    }

    /// Seed the per-chunk RNGs; the same seed and edits give the same simulation.
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    pub fn update(&mut self) {
        let mut dirty_coords: Vec<ChunkCoord> = self
            .alive_chunks
            .iter()
            .filter(|(_, chunk)| chunk.is_dirty())
            .map(|(coord, _)| *coord)
            .collect();
        // HashMap order varies per instance; a fixed commit order keeps seeded runs reproducible.
        dirty_coords.sort_unstable();

        // Ensure neighbors exist for edge chunks
        self.extend_chunks(&dirty_coords);

        // Compute every change from the pre-tick state in parallel, then apply them in order.
        let updates: Vec<(ChunkCoord, ChunkUpdate<T>)> = dirty_coords
            .par_iter()
            .filter_map(|&coord| {
                let grid = self.grid(coord);
                let mut rng = self.chunk_rng(coord);
                grid[4].map(|chunk| (coord, chunk.update(&grid, &mut rng)))
            })
            .collect();
        self.tick += 1;

        // Processed chunks rest unless a tile is waiting, or a change below wakes them.
        for (coord, update) in &updates {
            if let (Some(chunk), false) = (self.alive_chunks.get_mut(coord), update.waiting) {
                chunk.mark_clean();
            }
        }
        let mut changed = Vec::new();
        for (coord, update) in updates {
            for change in update.changes {
                self.apply(coord, change, &mut changed);
            }
        }
        if T::HAS_TEMPERATURE {
            self.heat(&dirty_coords, &mut changed);
        }
        // Wake once per changed chunk, not once per changed tile.
        changed.sort_unstable();
        changed.dedup();
        for coord in changed {
            self.wake_around(coord);
        }
    }

    /// How many times `update` has run.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// One heat step on each chunk in `coords`, all read from the post-move state, then
    /// written. This phase is the only writer, so no change can be stale.
    fn heat(&mut self, coords: &[ChunkCoord], changed: &mut Vec<ChunkCoord>) {
        let heated: Vec<(ChunkCoord, Vec<(usize, T)>)> = coords
            .par_iter()
            .filter_map(|&coord| {
                let grid = self.grid(coord);
                grid[4].map(|chunk| (coord, chunk.heat(&grid)))
            })
            .collect();
        for (coord, tiles) in heated {
            if !tiles.is_empty() {
                changed.push(coord);
            }
            for (idx, tile) in tiles {
                self.write(coord, idx, tile);
            }
        }
    }

    /// Independent of scheduling, so parallel updates stay reproducible.
    fn chunk_rng(&self, coord: ChunkCoord) -> StdRng {
        let mix = self.seed
            ^ self.tick.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (coord.0 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ (coord.1 as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
        StdRng::seed_from_u64(mix)
    }

    /// Apply one change if it is still valid, recording every chunk it writes to in `changed`.
    fn apply(&mut self, coord: ChunkCoord, change: Change<T>, changed: &mut Vec<ChunkCoord>) {
        // A change computed from a stale view is dropped; its tile simply tries again next tick.
        match change {
            Change::Set { idx, seen, tile } => {
                if self.tile_at(coord, idx) == Some(seen) {
                    self.write(coord, idx, tile);
                    changed.push(coord);
                }
            }
            Change::Pair {
                idx,
                seen,
                tile,
                to,
                to_seen,
                to_tile,
            } => {
                if self.tile_at(coord, idx) == Some(seen)
                    && self.tile_at(to.0, to.1) == Some(to_seen)
                {
                    self.write(coord, idx, tile);
                    self.write(to.0, to.1, to_tile);
                    changed.extend([coord, to.0]);
                }
            }
        }
    }

    fn tile_at(&self, coord: ChunkCoord, idx: usize) -> Option<T> {
        self.alive_chunks.get(&coord).map(|chunk| chunk.tiles[idx])
    }

    /// Write a tile without waking anything; returns false if the chunk isn't loaded.
    fn write(&mut self, coord: ChunkCoord, idx: usize, tile: T) -> bool {
        match self.alive_chunks.get_mut(&coord) {
            Some(chunk) => {
                chunk.tiles[idx] = tile;
                true
            }
            None => false,
        }
    }

    /// A change can enable rules in the chunk itself and in any adjacent chunk.
    fn wake_around(&mut self, coord: ChunkCoord) {
        for dy in -1..=1 {
            for dx in -1..=1 {
                if let Some(chunk) = self.alive_chunks.get_mut(&(coord.0 + dx, coord.1 + dy)) {
                    chunk.mark_dirty();
                }
            }
        }
    }

    /// The chunk at `coord` and its 8 neighbours, as a `Neighborhood` expects them.
    fn grid(&self, coord: ChunkCoord) -> ChunkGrid<'_, T> {
        let mut grid: ChunkGrid<T> = [None; 9];
        for dy in -1..=1 {
            for dx in -1..=1 {
                grid[((dy + 1) * 3 + (dx + 1)) as usize] =
                    self.alive_chunks.get(&(coord.0 + dx, coord.1 + dy));
            }
        }
        grid
    }

    /// The chunk coordinate and tile index holding world tile (x, y).
    fn locate(&self, x: isize, y: isize) -> (ChunkCoord, usize) {
        let (w, h) = (self.chunk_width as isize, self.chunk_height as isize);
        let coord = (x.div_euclid(w) as i32, y.div_euclid(h) as i32);
        (coord, (y.rem_euclid(h) * w + x.rem_euclid(w)) as usize)
    }

    /// The tile at world tile (x, y), or None if its chunk isn't loaded.
    pub fn tile(&self, x: isize, y: isize) -> Option<T> {
        let (coord, idx) = self.locate(x, y);
        self.tile_at(coord, idx)
    }

    /// Set world tile (x, y) if its chunk is loaded, and wake that chunk.
    pub fn set_tile(&mut self, x: isize, y: isize, tile: impl Into<T>) {
        let (coord, idx) = self.locate(x, y);
        if self.write(coord, idx, tile.into()) {
            self.wake_around(coord);
        }
    }

    /// The smallest and largest alive chunk coordinates, or None if nothing is loaded.
    pub fn loaded_bounds(&self) -> Option<(ChunkCoord, ChunkCoord)> {
        let mut coords = self.alive_chunks.keys().copied();
        let first = coords.next()?;
        Some(coords.fold((first, first), |(min, max), (x, y)| {
            ((min.0.min(x), min.1.min(y)), (max.0.max(x), max.1.max(y)))
        }))
    }

    pub fn get(&self, coord: &ChunkCoord) -> Option<&Chunk<T>> {
        self.alive_chunks.get(coord)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&ChunkCoord, &Chunk<T>)> {
        self.alive_chunks.iter()
    }

    pub fn get_or_create_chunk(&mut self, x: i32, y: i32) -> &mut Chunk<T> {
        let coord = (x, y);

        // Entry API lets us insert if missing and get mutable reference
        self.alive_chunks
            .entry(coord)
            .or_insert_with(|| Chunk::new(self.chunk_width, self.chunk_height, x, y))
    }

    fn extend_chunks(&mut self, dirty_chunks: &[ChunkCoord]) {
        for coord in dirty_chunks {
            let (x, y) = *coord;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let neighbor_coord = (x + dx, y + dy);
                    self.get_or_create_chunk(neighbor_coord.0, neighbor_coord.1);
                }
            }
        }
    }

    /// Inclusive chunk bounds covering the tile rectangle starting at (tile_x, tile_y),
    /// widened by `buffer` chunks on every side.
    fn visible_chunks(
        &self,
        tile_x: isize,
        tile_y: isize,
        tiles_w: usize,
        tiles_h: usize,
        buffer: usize,
    ) -> (ChunkCoord, ChunkCoord) {
        let (cw, ch, b) = (
            self.chunk_width as isize,
            self.chunk_height as isize,
            buffer as isize,
        );
        let last_x = tile_x + tiles_w.max(1) as isize - 1;
        let last_y = tile_y + tiles_h.max(1) as isize - 1;
        (
            (
                (tile_x.div_euclid(cw) - b) as i32,
                (tile_y.div_euclid(ch) - b) as i32,
            ),
            (
                (last_x.div_euclid(cw) + b) as i32,
                (last_y.div_euclid(ch) + b) as i32,
            ),
        )
    }

    /// Unload alive chunks outside the visible area (plus buffer); they keep their state.
    pub fn cull_chunks(
        &mut self,
        tile_x: isize,
        tile_y: isize,
        tiles_w: usize,
        tiles_h: usize,
        buffer: usize,
    ) {
        let bounds = self.visible_chunks(tile_x, tile_y, tiles_w, tiles_h, buffer);
        let to_remove: Vec<ChunkCoord> = self
            .alive_chunks
            .keys()
            .copied()
            .filter(|&c| !within(c, bounds))
            .collect();
        for coord in to_remove {
            if let Some(chunk) = self.alive_chunks.remove(&coord) {
                self.dead_chunks.insert(coord, chunk);
            }
        }
    }

    /// Reload unloaded chunks inside the visible area (plus buffer); returns their coords.
    pub fn revive_chunks_near_viewport(
        &mut self,
        tile_x: isize,
        tile_y: isize,
        tiles_w: usize,
        tiles_h: usize,
        buffer: usize,
    ) -> Vec<ChunkCoord> {
        let bounds = self.visible_chunks(tile_x, tile_y, tiles_w, tiles_h, buffer);
        let to_revive: Vec<ChunkCoord> = self
            .dead_chunks
            .keys()
            .copied()
            .filter(|&c| within(c, bounds))
            .collect();
        for coord in &to_revive {
            if let Some(chunk) = self.dead_chunks.remove(coord) {
                self.alive_chunks.insert(*coord, chunk);
            }
        }
        to_revive
    }
}

fn within(coord: ChunkCoord, (min, max): (ChunkCoord, ChunkCoord)) -> bool {
    (min.0..=max.0).contains(&coord.0) && (min.1..=max.1).contains(&coord.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Action, Rule, neighborhood::Neighborhood};
    use crate::sims::falling_sand::{Element, Particle};
    use rand::Rng;

    fn world(chunk_size: usize, chunks: i32) -> World<Particle> {
        World::new(chunk_size, chunk_size, chunks, chunks)
    }

    fn set(w: &mut World<Particle>, x: isize, y: isize, tile: Element) {
        w.set_tile(x, y, tile);
    }

    fn get(w: &World<Particle>, x: isize, y: isize) -> Element {
        w.tile(x, y).expect("tile should be loaded").element
    }
    #[test]
    fn sand_falls_one_tile_per_update() {
        let mut w = world(4, 2);
        set(&mut w, 1, 0, Element::Sand);
        w.update();
        assert_eq!(get(&w, 1, 0), Element::Empty);
        assert_eq!(get(&w, 1, 1), Element::Sand);
    }

    #[test]
    fn sand_falls_across_chunk_boundary() {
        let mut w = world(4, 2);
        set(&mut w, 1, 3, Element::Sand);
        w.update();
        assert_eq!(get(&w, 1, 3), Element::Empty);
        assert_eq!(get(&w, 1, 4), Element::Sand);
    }

    #[test]
    fn sand_slides_diagonally_off_stone() {
        let mut w = world(4, 2);
        set(&mut w, 2, 1, Element::Sand);
        set(&mut w, 2, 2, Element::Stone);
        w.update();
        assert_eq!(get(&w, 2, 1), Element::Empty);
        let left = get(&w, 1, 2) == Element::Sand;
        let right = get(&w, 3, 2) == Element::Sand;
        assert!(left ^ right, "sand should land on exactly one diagonal");
    }

    #[test]
    fn sand_rests_when_below_and_diagonals_blocked() {
        let mut w = world(4, 2);
        set(&mut w, 2, 1, Element::Sand);
        for x in 1..=3 {
            set(&mut w, x, 2, Element::Stone);
        }
        w.update();
        assert_eq!(get(&w, 2, 1), Element::Sand);
    }

    #[test]
    fn tile_access_uses_floor_coordinates_and_unloaded_is_none() {
        let mut w = world(4, 1);
        w.get_or_create_chunk(-1, -1);
        set(&mut w, -1, -1, Element::Stone);
        assert_eq!(w.get(&(-1, -1)).unwrap().tiles[15].element, Element::Stone);
        assert_eq!(get(&w, -1, -1), Element::Stone);
        assert_eq!(w.tile(100, 0), None);
        set(&mut w, 100, 0, Element::Stone); // ignored: chunk not loaded
        assert_eq!(w.tile(100, 0), None);
    }

    /// A pile of sand dropped onto a stone peg, so many grains must choose a diagonal.
    fn sand_pile(seed: u64) -> World<Particle> {
        let mut w = world(8, 2).with_seed(seed);
        set(&mut w, 8, 12, Element::Stone);
        for x in 4..12 {
            for y in 0..6 {
                set(&mut w, x, y, Element::Sand);
            }
        }
        w
    }

    fn snapshot(w: &World<Particle>) -> Vec<Option<Particle>> {
        (-8..24)
            .flat_map(|y| (-8..24).map(move |x| (x, y)))
            .map(|(x, y)| w.tile(x, y))
            .collect()
    }

    #[test]
    fn same_seed_gives_same_simulation() {
        let (mut a, mut b) = (sand_pile(7), sand_pile(7));
        for _ in 0..20 {
            a.update();
            b.update();
            assert_eq!(snapshot(&a), snapshot(&b));
        }
    }

    #[test]
    fn different_seeds_diverge() {
        let (mut a, mut b) = (sand_pile(1), sand_pile(2));
        for _ in 0..20 {
            a.update();
            b.update();
        }
        assert_ne!(snapshot(&a), snapshot(&b));
    }

    fn dirty_count(w: &World<Particle>) -> usize {
        w.iter().filter(|(_, chunk)| chunk.is_dirty()).count()
    }

    fn settle(w: &mut World<Particle>) {
        for _ in 0..20 {
            w.update();
        }
    }

    #[test]
    fn settled_world_has_no_dirty_chunks() {
        let mut w = world(4, 2);
        for x in -4..12 {
            set(&mut w, x, 7, Element::Stone);
        }
        set(&mut w, 1, 0, Element::Sand);
        settle(&mut w);
        assert_eq!(get(&w, 1, 6), Element::Sand);
        assert_eq!(dirty_count(&w), 0);
    }

    #[test]
    fn change_at_chunk_edge_wakes_the_neighbour() {
        let mut w = world(4, 2);
        for x in 0..=2 {
            set(&mut w, x, 4, Element::Stone); // floor is in chunk (0, 1)
        }
        set(&mut w, 1, 3, Element::Sand); // grain rests in chunk (0, 0)
        settle(&mut w);
        assert_eq!(dirty_count(&w), 0);
        set(&mut w, 1, 4, Element::Empty); // remove support from the chunk below
        w.update();
        assert_eq!(get(&w, 1, 4), Element::Sand);
    }

    /// Two distinguishable movers: `Faller` drops straight down, `Slider` drops down-left.
    /// `Mixer` turns itself into `Mixed` and a Waiter or Slider on its left into a Faller.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Mover {
        Empty,
        Faller,
        Slider,
        Waiter,
        Mixer,
        Mixed,
    }

    impl Tile for Mover {
        const EMPTY: Self = Mover::Empty;
        const PALETTE: &'static [(Self, &'static str)] = &[];
        const DEFAULT_BRUSH: Self = Mover::Empty;
        fn rgba(self) -> [u8; 4] {
            [0; 4]
        }
        fn rules(self) -> &'static [Rule<Self>] {
            fn into_empty(n: &Neighborhood<Mover>, dx: isize) -> Action<Mover> {
                match n.get(dx, 1) {
                    Some(Mover::Empty) => Action::Swap { dx, dy: 1 },
                    _ => Action::None,
                }
            }
            match self {
                Mover::Empty => &[],
                Mover::Faller => &[|n, _| into_empty(n, 0)],
                Mover::Slider => &[|n, _| into_empty(n, -1)],
                Mover::Waiter => &[|_, _| Action::Wait],
                Mover::Mixer => &[|n, _| match n.get(-1, 0) {
                    Some(Mover::Waiter | Mover::Slider) => Action::Pair {
                        dx: -1,
                        dy: 0,
                        tile: Mover::Mixed,
                        other: Mover::Faller,
                    },
                    _ => Action::None,
                }],
                Mover::Mixed => &[],
            }
        }
    }

    #[test]
    fn two_tiles_racing_for_one_cell_only_the_first_moves() {
        let mut w: World<Mover> = World::new(4, 4, 1, 1);
        w.set_tile(1, 1, Mover::Faller); // wants (1, 2), committed first (lower index)
        w.set_tile(2, 1, Mover::Slider); // also wants (1, 2)
        w.update();
        assert_eq!(w.tile(1, 2), Some(Mover::Faller));
        assert_eq!(
            w.tile(2, 1),
            Some(Mover::Slider),
            "slider must stay put, not swap the faller out"
        );
        assert_eq!(w.tile(1, 1), Some(Mover::Empty));
    }

    #[test]
    fn a_pair_action_sets_both_tiles() {
        let mut w: World<Mover> = World::new(4, 4, 1, 1);
        w.set_tile(1, 1, Mover::Waiter);
        w.set_tile(2, 1, Mover::Mixer);
        w.update();
        assert_eq!(
            (w.tile(1, 1), w.tile(2, 1)),
            (Some(Mover::Faller), Some(Mover::Mixed))
        );
    }

    #[test]
    fn a_pair_action_whose_partner_moved_first_changes_neither_tile() {
        let mut w: World<Mover> = World::new(4, 4, 1, 1);
        w.set_tile(1, 1, Mover::Slider); // slides to (0, 2), committed before the mixer
        w.set_tile(2, 1, Mover::Mixer);
        w.update();
        assert_eq!(w.tile(0, 2), Some(Mover::Slider));
        assert_eq!(
            (w.tile(1, 1), w.tile(2, 1)),
            (Some(Mover::Empty), Some(Mover::Mixer))
        );
    }

    #[test]
    fn a_waiting_tile_keeps_its_chunk_awake_without_changing_anything() {
        let mut w: World<Mover> = World::new(4, 4, 1, 1);
        w.set_tile(1, 1, Mover::Waiter);
        for _ in 0..3 {
            w.update();
            assert!(
                w.get(&(0, 0)).unwrap().is_dirty(),
                "a waiting tile must be retried next tick"
            );
        }
        assert_eq!(w.tile(1, 1), Some(Mover::Waiter));
    }

    /// A tile with no rules whose heat step cools it by one each tick, down to 0.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Warm(u8);

    impl Tile for Warm {
        const EMPTY: Self = Warm(0);
        const PALETTE: &'static [(Self, &'static str)] = &[];
        const DEFAULT_BRUSH: Self = Warm(0);
        const HAS_TEMPERATURE: bool = true;
        fn rgba(self) -> [u8; 4] {
            [0; 4]
        }
        fn rules(self) -> &'static [Rule<Self>] {
            &[]
        }
        fn heated(n: &Neighborhood<Self>) -> Self {
            Warm(n.tile().0.saturating_sub(1))
        }
    }

    #[test]
    fn heat_keeps_a_chunk_awake_until_temperatures_stop_changing() {
        let mut w: World<Warm> = World::new(4, 4, 1, 1);
        w.set_tile(1, 1, Warm(3));
        for left in [2, 1, 0] {
            w.update();
            assert_eq!(w.tile(1, 1), Some(Warm(left)));
            assert!(w.get(&(0, 0)).unwrap().is_dirty(), "still cooling");
        }
        w.update();
        assert_eq!(w.iter().filter(|(_, c)| c.is_dirty()).count(), 0);
    }

    #[test]
    fn sand_is_conserved_across_chunk_boundaries() {
        let mut w = world(4, 4).with_seed(3);
        let mut rng = StdRng::seed_from_u64(99);
        for y in 0..12 {
            for x in 0..16 {
                let tile = match rng.random_range(0..10) {
                    0..=3 => Element::Sand,
                    4 => Element::Stone,
                    _ => Element::Empty,
                };
                set(&mut w, x, y, tile);
            }
        }
        for x in -4..20 {
            set(&mut w, x, 15, Element::Stone);
        }
        let count = |w: &World<Particle>| {
            w.iter()
                .flat_map(|(_, c)| c.tiles.iter())
                .filter(|t| t.element == Element::Sand)
                .count()
        };
        let before = count(&w);
        for _ in 0..200 {
            w.update();
            assert_eq!(count(&w), before);
        }
    }

    #[test]
    fn cull_keeps_chunk_left_of_origin_when_visible() {
        let mut w = world(4, 1);
        w.get_or_create_chunk(-1, 0);
        w.cull_chunks(-1, 0, 4, 4, 0); // tiles -1..=2 visible: chunks -1 and 0
        assert!(w.get(&(-1, 0)).is_some());
        assert!(w.get(&(0, 0)).is_some());
    }

    #[test]
    fn cull_keeps_last_partially_visible_chunk() {
        let mut w = world(4, 1);
        w.get_or_create_chunk(2, 0);
        w.get_or_create_chunk(3, 0);
        w.cull_chunks(3, 0, 6, 4, 0); // tiles 3..=8 visible: chunks 0, 1 and 2
        assert!(w.get(&(2, 0)).is_some());
        assert!(w.get(&(3, 0)).is_none());
    }

    #[test]
    fn revive_uses_the_same_bounds_as_cull() {
        let mut w = world(4, 1);
        w.get_or_create_chunk(-1, 0);
        w.cull_chunks(40, 40, 4, 4, 0);
        assert!(w.get(&(-1, 0)).is_none());
        let mut revived = w.revive_chunks_near_viewport(-1, 0, 4, 4, 0);
        revived.sort_unstable();
        assert_eq!(revived, vec![(-1, 0), (0, 0)]);
    }

    #[test]
    fn loaded_bounds_spans_alive_chunks() {
        assert_eq!(world(4, 0).loaded_bounds(), None);
        let mut w = world(4, 2);
        w.get_or_create_chunk(-3, 5);
        assert_eq!(w.loaded_bounds(), Some(((-3, 0), (1, 5))));
    }

    #[test]
    fn many_changes_in_one_chunk_wake_exactly_its_three_by_three_block() {
        let mut w = world(4, 5); // chunks (0..5, 0..5)
        for x in 8..12 {
            set(&mut w, x, 8, Element::Sand); // a row inside chunk (2, 2)
        }
        w.update(); // the whole row falls one tile, staying inside chunk (2, 2)
        assert!((8..12).all(|x| get(&w, x, 9) == Element::Sand));
        let mut dirty: Vec<ChunkCoord> = w
            .iter()
            .filter(|(_, c)| c.is_dirty())
            .map(|(&coord, _)| coord)
            .collect();
        dirty.sort_unstable();
        let block: Vec<ChunkCoord> = (1..=3).flat_map(|x| (1..=3).map(move |y| (x, y))).collect();
        assert_eq!(dirty, block);
    }

    #[test]
    fn update_creates_neighbours_around_dirty_chunks() {
        let mut w = world(4, 1);
        assert_eq!(dirty_count(&w), 0, "an empty world starts at rest");
        set(&mut w, 1, 1, Element::Sand);
        w.update();
        for dy in -1..=1 {
            for dx in -1..=1 {
                assert!(w.get(&(dx, dy)).is_some(), "missing chunk ({dx},{dy})");
            }
        }
    }

    #[test]
    fn cull_moves_far_chunks_to_dead_and_revive_brings_them_back() {
        let mut w = world(4, 1);
        w.get_or_create_chunk(10, 10);
        w.cull_chunks(0, 0, 4, 4, 1);
        assert!(w.get(&(10, 10)).is_none());
        assert!(w.get(&(0, 0)).is_some());
        let revived = w.revive_chunks_near_viewport(40, 40, 4, 4, 0);
        assert_eq!(revived, vec![(10, 10)]);
        assert!(w.get(&(10, 10)).is_some());
    }
}
