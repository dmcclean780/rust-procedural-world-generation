use crate::engine::{Tile, chunk::Chunk, world::ChunkCoord};

/// A chunk and its 8 neighbours, indexed `(dy + 1) * 3 + (dx + 1)`; the centre is index 4.
pub type ChunkGrid<'a, T> = [Option<&'a Chunk<T>>; 9];

/// What a rule sees: one tile and everything around it, addressed by relative offset.
pub struct Neighborhood<'a, T> {
    chunks: &'a ChunkGrid<'a, T>,
    x: usize,
    y: usize,
}

impl<'a, T: Tile> Neighborhood<'a, T> {
    pub fn new(chunks: &'a ChunkGrid<'a, T>, x: usize, y: usize) -> Self {
        Self { chunks, x, y }
    }

    fn center(&self) -> &'a Chunk<T> {
        self.chunks[4].expect("neighbourhood centre chunk must exist")
    }

    /// Width of the centre chunk: the farthest sideways offset a rule can reach.
    pub fn width(&self) -> usize {
        self.center().width
    }

    /// Height of the centre chunk: the farthest vertical offset a rule can reach.
    pub fn height(&self) -> usize {
        self.center().height
    }

    pub fn tile(&self) -> T {
        let c = self.center();
        c.tiles[self.y * c.width + self.x]
    }

    /// The tile at offset (dx, dy), or None if it lies in a chunk that isn't loaded.
    pub fn get(&self, dx: isize, dy: isize) -> Option<T> {
        self.locate(dx, dy).map(|(chunk, idx)| chunk.tiles[idx])
    }

    /// The chunk coordinate and tile index at offset (dx, dy), if that chunk is loaded.
    pub fn resolve(&self, dx: isize, dy: isize) -> Option<(ChunkCoord, usize)> {
        self.locate(dx, dy)
            .map(|(chunk, idx)| ((chunk.x, chunk.y), idx))
    }

    /// Offsets may reach at most one chunk away in each direction.
    fn locate(&self, dx: isize, dy: isize) -> Option<(&'a Chunk<T>, usize)> {
        let c = self.center();
        let (w, h) = (c.width as isize, c.height as isize);
        let (nx, ny) = (self.x as isize + dx, self.y as isize + dy);
        let (cx, cy) = (nx.div_euclid(w), ny.div_euclid(h));
        assert!(
            cx.abs() <= 1 && cy.abs() <= 1,
            "offset ({dx},{dy}) reaches past adjacent chunks"
        );
        let chunk = self.chunks[((cy + 1) * 3 + (cx + 1)) as usize]?;
        Some((chunk, (ny.rem_euclid(h) * w + nx.rem_euclid(w)) as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sims::falling_sand::{Element, Particle};

    fn chunk(x: i32, y: i32) -> Chunk<Particle> {
        Chunk::new(4, 4, x, y)
    }

    /// Every chunk in the 3x3 block around (0, 0).
    fn all_chunks() -> Vec<Chunk<Particle>> {
        (-1..=1)
            .flat_map(|y| (-1..=1).map(move |x| chunk(x, y)))
            .collect()
    }

    fn grid(chunks: &[Chunk<Particle>]) -> ChunkGrid<'_, Particle> {
        let mut g: ChunkGrid<Particle> = [None; 9];
        for c in chunks {
            g[((c.y + 1) * 3 + (c.x + 1)) as usize] = Some(c);
        }
        g
    }

    #[test]
    fn resolve_inside_chunk_stays_in_centre() {
        let chunks = all_chunks();
        let g = grid(&chunks);
        assert_eq!(Neighborhood::new(&g, 1, 1).resolve(0, 1), Some(((0, 0), 9)));
    }

    #[test]
    fn resolve_crosses_into_each_adjacent_chunk() {
        let chunks = all_chunks();
        let g = grid(&chunks);
        let corner = Neighborhood::new(&g, 3, 3);
        assert_eq!(corner.resolve(0, 1), Some(((0, 1), 3)));
        assert_eq!(corner.resolve(1, 0), Some(((1, 0), 12)));
        assert_eq!(corner.resolve(1, 1), Some(((1, 1), 0)));
        let origin = Neighborhood::new(&g, 0, 0);
        assert_eq!(origin.resolve(-1, 0), Some(((-1, 0), 3)));
        assert_eq!(origin.resolve(0, -1), Some(((0, -1), 12)));
        assert_eq!(origin.resolve(-1, -1), Some(((-1, -1), 15)));
    }

    #[test]
    fn resolve_into_missing_chunk_is_none() {
        let chunks = [chunk(0, 0)];
        let g = grid(&chunks);
        assert_eq!(Neighborhood::new(&g, 3, 3).resolve(0, 1), None);
        assert_eq!(Neighborhood::new(&g, 3, 3).get(0, 1), None);
    }

    #[test]
    fn get_reads_tiles_in_centre_and_neighbours() {
        let mut chunks = all_chunks();
        chunks[4].tiles[5] = Element::Sand.into(); // centre (1, 1)
        chunks[7].tiles[1] = Element::Stone.into(); // chunk (0, 1), local (1, 0)
        let g = grid(&chunks);
        let n = Neighborhood::new(&g, 1, 1);
        assert_eq!(n.tile().element, Element::Sand);
        assert_eq!(n.get(0, 0).map(|p| p.element), Some(Element::Sand));
        assert_eq!(n.get(0, 3).map(|p| p.element), Some(Element::Stone));
        assert_eq!(n.get(1, 0).map(|p| p.element), Some(Element::Empty));
    }

    #[test]
    fn width_is_the_centre_chunk_width() {
        let chunks = [Chunk::<Particle>::new(6, 3, 0, 0)];
        let g = grid(&chunks);
        assert_eq!(Neighborhood::new(&g, 0, 0).width(), 6);
    }

    #[test]
    #[should_panic(expected = "reaches past adjacent chunks")]
    fn resolve_rejects_offsets_beyond_one_chunk() {
        let chunks = all_chunks();
        let g = grid(&chunks);
        Neighborhood::new(&g, 0, 0).resolve(0, 8);
    }
}
