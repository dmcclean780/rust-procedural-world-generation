use rust_procedural_world_generation::app;

// The only feature switch in the crate: which simulation this build runs.
#[cfg(not(feature = "game-of-life"))]
type ActiveTile = rust_procedural_world_generation::sims::falling_sand::Particle;
#[cfg(feature = "game-of-life")]
type ActiveTile = rust_procedural_world_generation::sims::game_of_life::LifeTile;

fn main() -> eframe::Result<()> {
    app::run::<ActiveTile>()
}
