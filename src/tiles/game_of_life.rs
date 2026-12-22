use crate::{engine::{action::Action, neighborhood::Neighborhood}, colors::Colors, tiles::tile_kind::TileKind};

pub struct GameOfLife;

impl GameOfLife {
    pub const COLOR: Colors = Colors::Green;

    fn count_live_neighbors(n: &Neighborhood) -> usize {
        let mut count = 0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if (dx, dy) != (0, 0) && n.get(dx, dy) == Some(TileKind::GameOfLife) {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn birth_rule(n: &Neighborhood) -> Action {
        if Self::count_live_neighbors(n) == 3 {
            return Action::Become(TileKind::GameOfLife);
        }
        Action::None
    }

    pub fn death_rule(n: &Neighborhood) -> Action {
        if !(2..=3).contains(&Self::count_live_neighbors(n)) {
            return Action::Become(TileKind::Empty);
        }
        Action::None
    }
}
