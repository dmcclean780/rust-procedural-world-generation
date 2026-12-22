use crate::tiles::tile_kind::TileKind;

/// What a rule wants to happen to its tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    /// Replace this tile.
    Become(TileKind),
    /// Swap this tile with the one at offset (dx, dy).
    Swap { dx: isize, dy: isize },
}
