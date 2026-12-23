//! Headless timing of the per-frame work: chunk revive/cull, one simulation tick, render.
//! Run with `cargo run --example frame_bench` (add `--release` to compare).

use std::time::{Duration, Instant};

use rand::{Rng, SeedableRng, rngs::StdRng};
use rust_procedural_world_generation::{
    app::{defaults::*, viewport::Viewport},
    engine::world::World,
    sims::falling_sand::{Element, Particle},
};

const FRAMES: usize = 200;

fn world() -> World<Particle> {
    World::new(CHUNK_SIZE, CHUNK_SIZE, INITIAL_CHUNKS, INITIAL_CHUNKS).with_seed(1)
}

/// The top half of the view, ~40% sand and ~40% water.
fn heavy() -> World<Particle> {
    let mut w = world();
    let mut rng = StdRng::seed_from_u64(2);
    let (tiles_w, tiles_h) = (
        (VIEW_WIDTH_PX / SCALE) as isize,
        (VIEW_HEIGHT_PX / SCALE) as isize,
    );
    for y in 0..tiles_h / 2 {
        for x in 0..tiles_w {
            let e = match rng.random_range(0..10) {
                0..=3 => Element::Sand,
                4..=7 => Element::Water,
                _ => Element::Empty,
            };
            w.set_tile(x, y, e);
        }
    }
    w
}

struct Timings {
    sim: Vec<Duration>,
    render: Vec<Duration>,
}

fn run(mut w: World<Particle>) -> Timings {
    let view = Viewport::new(VIEW_WIDTH_PX, VIEW_HEIGHT_PX, SCALE, BUFFER_CHUNKS);
    let mut t = Timings {
        sim: Vec::new(),
        render: Vec::new(),
    };
    for _ in 0..FRAMES {
        let start = Instant::now();
        let (tx, ty) = view.screen_to_tile(0, 0);
        w.revive_chunks_near_viewport(
            tx,
            ty,
            view.width_tiles,
            view.height_tiles,
            view.buffer_chunks,
        );
        w.cull_chunks(
            tx,
            ty,
            view.width_tiles,
            view.height_tiles,
            view.buffer_chunks,
        );
        w.update();
        let mid = Instant::now();
        std::hint::black_box(view.render_tiles(&w));
        t.sim.push(mid - start);
        t.render.push(mid.elapsed());
    }
    t
}

fn stats(samples: &[Duration]) -> (f64, f64) {
    let mut ms: Vec<f64> = samples.iter().map(|d| d.as_secs_f64() * 1e3).collect();
    ms.sort_by(f64::total_cmp);
    (
        ms.iter().sum::<f64>() / ms.len() as f64,
        ms[ms.len() * 95 / 100],
    )
}

fn main() {
    println!(
        "{:<6} {:>14} {:>14} {:>14} {:>14}",
        "scene", "frame mean", "frame p95", "sim mean", "render mean"
    );
    for (name, w) in [("idle", world()), ("heavy", heavy())] {
        let t = run(w);
        let frame: Vec<Duration> = t.sim.iter().zip(&t.render).map(|(a, b)| *a + *b).collect();
        let ((fm, fp), (sm, _), (rm, _)) = (stats(&frame), stats(&t.sim), stats(&t.render));
        println!("{name:<6} {fm:>11.2} ms {fp:>11.2} ms {sm:>11.2} ms {rm:>11.2} ms");
    }
}
