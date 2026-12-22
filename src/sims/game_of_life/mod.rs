use rand::rngs::StdRng;

use crate::engine::{Action, Rule, Tile, neighborhood::Neighborhood};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LifeTile {
    Dead,
    Alive,
}

impl Tile for LifeTile {
    const EMPTY: Self = LifeTile::Dead;
    const PALETTE: &'static [(Self, &'static str)] =
        &[(LifeTile::Dead, "Dead"), (LifeTile::Alive, "Alive")];
    const DEFAULT_BRUSH: Self = LifeTile::Alive;

    fn rgba(self) -> [u8; 4] {
        match self {
            LifeTile::Dead => [0, 0, 0, 255],
            LifeTile::Alive => [0, 255, 0, 255],
        }
    }

    fn rules(self) -> &'static [Rule<Self>] {
        match self {
            LifeTile::Alive => &[death],
            LifeTile::Dead => &[birth],
        }
    }
}

type N<'a> = Neighborhood<'a, LifeTile>;

fn live_neighbours(n: &N) -> usize {
    let mut count = 0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) && n.get(dx, dy) == Some(LifeTile::Alive) {
                count += 1;
            }
        }
    }
    count
}

fn birth(n: &N, _rng: &mut StdRng) -> Action<LifeTile> {
    if live_neighbours(n) == 3 {
        return Action::Become(LifeTile::Alive);
    }
    Action::None
}

fn death(n: &N, _rng: &mut StdRng) -> Action<LifeTile> {
    if !(2..=3).contains(&live_neighbours(n)) {
        return Action::Become(LifeTile::Dead);
    }
    Action::None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::world::World;

    fn world_with(cells: &[(isize, isize)]) -> World<LifeTile> {
        let mut w = World::new(4, 4, 2, 2);
        for &(x, y) in cells {
            w.set_tile(x, y, LifeTile::Alive);
        }
        w
    }

    fn live_cells(w: &World<LifeTile>) -> Vec<(isize, isize)> {
        let mut cells = Vec::new();
        for y in 0..8 {
            for x in 0..8 {
                if w.tile(x, y) == Some(LifeTile::Alive) {
                    cells.push((x, y));
                }
            }
        }
        cells
    }

    #[test]
    fn blinker_oscillates_across_chunk_edge() {
        // vertical blinker on column x=4, straddling the chunk corner
        let mut w = world_with(&[(4, 3), (4, 4), (4, 5)]);
        w.update();
        assert_eq!(live_cells(&w), vec![(3, 4), (4, 4), (5, 4)]);
        w.update();
        assert_eq!(live_cells(&w), vec![(4, 3), (4, 4), (4, 5)]);
    }

    #[test]
    fn block_is_still() {
        let block = [(3, 3), (4, 3), (3, 4), (4, 4)];
        let mut w = world_with(&block);
        w.update();
        assert_eq!(live_cells(&w), block.to_vec());
    }

    #[test]
    fn lonely_cell_dies_and_crowded_cell_dies() {
        let mut w = world_with(&[(1, 1)]);
        w.update();
        assert_eq!(live_cells(&w), vec![]);
        // plus shape: centre has 4 neighbours and dies; the arms survive with 2-3
        let mut w = world_with(&[(2, 1), (1, 2), (2, 2), (3, 2), (2, 3)]);
        w.update();
        assert_eq!(w.tile(2, 2), Some(LifeTile::Dead));
    }

    #[test]
    fn palette_and_colours() {
        assert_eq!(LifeTile::EMPTY, LifeTile::Dead);
        assert_eq!(LifeTile::DEFAULT_BRUSH, LifeTile::Alive);
        assert_eq!(LifeTile::PALETTE.len(), 2);
        assert_ne!(LifeTile::Alive.rgba(), LifeTile::Dead.rgba());
    }

    #[test]
    fn life_tiles_use_the_default_density() {
        assert_eq!(LifeTile::Dead.density(), 0);
        assert_eq!(LifeTile::Alive.density(), u8::MAX);
    }

    #[test]
    fn life_tiles_are_not_liquids() {
        assert_eq!(LifeTile::Alive.viscosity(), None);
        assert_eq!(LifeTile::Dead.viscosity(), None);
    }
}
