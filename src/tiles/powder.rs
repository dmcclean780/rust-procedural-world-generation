use crate::{engine::{action::Action, neighborhood::Neighborhood}, tiles::tile_kind::TileKind};

pub struct Powder;

impl Powder {
    pub fn fall_down_rule(n: &Neighborhood) -> Action {
        try_swap(n, 0, 1)
    }

    pub fn fall_diagonal_rule(n: &Neighborhood) -> Action {
        let dx = if rand::random() { 1 } else { -1 };
        try_swap(n, dx, 1)
    }
}

/// Move into (dx, dy) if that tile is loaded and empty.
fn try_swap(n: &Neighborhood, dx: isize, dy: isize) -> Action {
    match n.get(dx, dy) {
        Some(TileKind::Empty) => Action::Swap { dx, dy },
        _ => Action::None,
    }
}
