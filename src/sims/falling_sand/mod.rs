mod behaviours;

use behaviours::powder;

use crate::engine::{Rule, Tile};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SandTile {
    Empty,
    Sand,
    Stone,
}

impl Tile for SandTile {
    const EMPTY: Self = SandTile::Empty;
    const PALETTE: &'static [(Self, &'static str)] = &[
        (SandTile::Empty, "Empty"),
        (SandTile::Sand, "Sand"),
        (SandTile::Stone, "Stone"),
    ];
    const DEFAULT_BRUSH: Self = SandTile::Sand;

    fn rgba(self) -> [u8; 4] {
        match self {
            SandTile::Empty => [0, 0, 0, 255],
            SandTile::Sand => [194, 178, 128, 255],
            SandTile::Stone => [128, 128, 128, 255],
        }
    }

    fn rules(self) -> &'static [Rule<Self>] {
        match self {
            SandTile::Sand => &[powder::fall_down, powder::fall_diagonal],
            SandTile::Empty | SandTile::Stone => &[],
        }
    }
}
