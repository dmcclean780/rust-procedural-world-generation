use super::SandTile;
use crate::engine::{neighborhood::Neighborhood, Action};

type N<'a> = Neighborhood<'a, SandTile>;

pub fn fall_down(n: &N) -> Action<SandTile> {
    try_swap(n, 0, 1)
}

pub fn fall_diagonal(n: &N) -> Action<SandTile> {
    let dx = if rand::random() { 1 } else { -1 };
    try_swap(n, dx, 1)
}

/// Move into (dx, dy) if that tile is loaded and empty.
fn try_swap(n: &N, dx: isize, dy: isize) -> Action<SandTile> {
    match n.get(dx, dy) {
        Some(SandTile::Empty) => Action::Swap { dx, dy },
        _ => Action::None,
    }
}
