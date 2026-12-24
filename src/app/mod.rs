use eframe::egui;
use egui::{ComboBox, Pos2, Vec2};

use crate::engine::{Tile, grid_math::plot_line, world::World};

pub mod frame_timer;
pub mod viewport;

use frame_timer::FrameTimer;
use viewport::Viewport;

/// Open the simulation window for tile type `T`.
pub fn run<T: Tile>() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1920.0, 1080.0]), // width, height
        ..Default::default()
    };
    eframe::run_native(
        "My egui App",
        options,
        Box::new(|_cc| Ok(Box::<App<T>>::default())),
    )
}

/// Simulation ticks per second at speed 100; speed scales this linearly (speed 1 = 0.6/s).
const TICKS_PER_SECOND_AT_FULL_SPEED: f32 = 60.0;
/// Catch-up limit, so one slow frame can't snowball into ever slower frames.
const MAX_TICKS_PER_FRAME: u32 = 4;

/// How many ticks `accumulated` seconds buy at `speed`, and the seconds left over.
/// Beyond the catch-up limit the backlog is dropped rather than carried forward.
fn ticks_due(accumulated: f32, speed: u8) -> (u32, f32) {
    let rate = TICKS_PER_SECOND_AT_FULL_SPEED * speed.clamp(1, 100) as f32 / 100.0;
    // The epsilon absorbs float error, e.g. (1/60 s) * 60 landing just below 1.0.
    let ticks = (accumulated * rate + 1e-4).floor() as u32;
    if ticks > MAX_TICKS_PER_FRAME {
        return (MAX_TICKS_PER_FRAME, 0.0);
    }
    (ticks, (accumulated - ticks as f32 / rate).max(0.0))
}

/// What the brush does to the tiles under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BrushMode {
    /// Replace them with the brush tile.
    Paint,
    /// Set their temperature to `brush_temperature`, in place.
    Temperature,
}

pub struct App<T: Tile> {
    viewport: Viewport,
    world: World<T>,
    simulation_running: bool,
    simulation_speed: u8,
    /// Seconds of simulation time not yet spent on ticks.
    tick_accumulator: f32,
    frame_timer: FrameTimer,
    brush_size: usize,
    brush_element: T,
    brush_mode: BrushMode,
    /// °C the Temperature brush sets.
    brush_temperature: i16,
    last_mouse_pos: Option<Pos2>,
}

/// Default window layout and world size, shared with `examples/frame_bench.rs`.
pub mod defaults {
    pub const VIEW_WIDTH_PX: usize = 1280;
    pub const VIEW_HEIGHT_PX: usize = 720;
    pub const SCALE: usize = 4;
    /// Chunks kept loaded beyond each edge of the view.
    pub const BUFFER_CHUNKS: usize = 4;
    pub const CHUNK_SIZE: usize = 32;
    /// The world starts as this many chunks in each direction.
    pub const INITIAL_CHUNKS: i32 = 32;
}

impl<T: Tile> Default for App<T> {
    fn default() -> Self {
        use defaults::*;
        let viewport = Viewport::new(VIEW_WIDTH_PX, VIEW_HEIGHT_PX, SCALE, BUFFER_CHUNKS);
        let world = World::new(CHUNK_SIZE, CHUNK_SIZE, INITIAL_CHUNKS, INITIAL_CHUNKS)
            .with_seed(rand::random());
        Self::new(viewport, world)
    }
}

impl<T: Tile> eframe::App for App<T> {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

impl<T: Tile> App<T> {
    pub fn new(viewport: Viewport, world: World<T>) -> Self {
        Self {
            viewport,
            world,
            simulation_running: true,
            simulation_speed: 100,
            tick_accumulator: 0.0,
            frame_timer: FrameTimer::new(),
            brush_size: 3,
            brush_element: T::DEFAULT_BRUSH,
            brush_mode: BrushMode::Paint,
            brush_temperature: 500,
            last_mouse_pos: None,
        }
    }

    /// Draw one frame and advance the simulation if it is due.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.viewport.init_texture(&ctx);

        let ticks = self.ticks_this_frame(ui.input(|i| i.stable_dt));
        self.advance(ticks);

        egui::Panel::left("side_panel")
            .exact_size(300.0)
            .show(ui, |ui| {
                self.create_left_control_panel(ui);
            });

        // Side panels must be added before the central panel, which takes the remaining space.
        egui::Panel::right("right_panel")
            .exact_size(300.0)
            .show(ui, |ui| {
                ui.heading("Brush Size");
                ui.add(egui::Slider::new(&mut self.brush_size, 1..=21).text("Brush Size"));
                if T::HAS_TEMPERATURE {
                    self.brush_mode_selector(ui);
                }
                ui.horizontal(|ui| {
                    self.tile_kind_selector(ui);
                });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            self.create_central_panel(ui);
        });

        ctx.request_repaint();

        self.frame_timer.tick();
    }

    /// Bank this frame's time while running and return the ticks it pays for.
    fn ticks_this_frame(&mut self, dt: f32) -> u32 {
        if !self.simulation_running {
            return 0;
        }
        let (ticks, left) = ticks_due(self.tick_accumulator + dt, self.simulation_speed);
        self.tick_accumulator = left;
        ticks
    }

    /// Paint or Temperature, and the Temperature brush's °C slider while it is chosen.
    fn brush_mode_selector(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.radio_value(&mut self.brush_mode, BrushMode::Paint, "Paint");
            ui.radio_value(&mut self.brush_mode, BrushMode::Temperature, "Temperature");
        });
        if self.brush_mode == BrushMode::Temperature {
            ui.add(egui::Slider::new(&mut self.brush_temperature, -100..=1500).text("°C"));
        }
    }

    fn tile_kind_selector(&mut self, ui: &mut egui::Ui) {
        ComboBox::from_label("Tile Type")
            .selected_text(label(self.brush_element))
            .show_ui(ui, |ui| {
                for &(tile, label) in T::PALETTE {
                    ui.selectable_value(&mut self.brush_element, tile, label);
                }
            });
    }

    /// Load the chunks around the view, then run `ticks` simulation ticks.
    fn advance(&mut self, ticks: u32) {
        if ticks == 0 {
            return;
        }
        let (tile_x, tile_y) = self.viewport.screen_to_tile(0, 0);
        let (w, h, buffer) = (
            self.viewport.width_tiles,
            self.viewport.height_tiles,
            self.viewport.buffer_chunks,
        );
        self.world
            .revive_chunks_near_viewport(tile_x, tile_y, w, h, buffer);
        self.world.cull_chunks(tile_x, tile_y, w, h, buffer);
        for _ in 0..ticks {
            self.world.update();
        }
    }

    fn create_left_control_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Controls");

        ui.add(egui::Slider::new(&mut self.simulation_speed, 1..=100).text("Simulation Speed"));
        let label = if self.simulation_running {
            "Pause"
        } else {
            "Run"
        };
        if ui.button(label).clicked() {
            self.simulation_running = !self.simulation_running;
        }

        if ui.button("Reset Viewport").clicked() {
            self.viewport.offset_x = 0;
            self.viewport.offset_y = 0;
        }
        ui.add_enabled_ui(!self.simulation_running, |ui| {
            if ui.button("Step Simulation").clicked() {
                self.world.update();
            }
        });

        ui.label(format!("FPS: {:.1}", self.frame_timer.get_fps()));
    }

    /// Pan by a drag `delta`, keeping the view inside the loaded chunks.
    fn move_viewport(&mut self, delta: Vec2) {
        let Some((min, max)) = self.world.loaded_bounds() else {
            return;
        };
        let chunk_px_x = (self.world.chunk_width * self.viewport.scale) as isize;
        let chunk_px_y = (self.world.chunk_height * self.viewport.scale) as isize;
        let min_x = min.0 as isize * chunk_px_x;
        let min_y = min.1 as isize * chunk_px_y;
        let max_x = (max.0 as isize + 1) * chunk_px_x - self.viewport.width_pixels as isize;
        let max_y = (max.1 as isize + 1) * chunk_px_y - self.viewport.height_pixels as isize;

        // max can fall below min when the loaded area is smaller than the view.
        self.viewport.offset_x =
            (self.viewport.offset_x - delta.x as isize).clamp(min_x, max_x.max(min_x));
        self.viewport.offset_y =
            (self.viewport.offset_y - delta.y as isize).clamp(min_y, max_y.max(min_y));
    }

    /// What the brush turns world tile (x, y) into; None where there is nothing to heat.
    fn brushed(&self, x: isize, y: isize) -> Option<T> {
        match self.brush_mode {
            BrushMode::Paint => Some(self.brush_element),
            BrushMode::Temperature => self
                .world
                .tile(x, y)
                .map(|t| t.with_temperature(self.brush_temperature)),
        }
    }

    /// Stamp the brush along the line between two viewport-pixel positions.
    pub fn paint_line(&mut self, start: Pos2, end: Pos2, brush_size: usize) {
        let (start_tile_x, start_tile_y) = self
            .viewport
            .screen_to_tile(start.x.floor() as isize, start.y.floor() as isize);
        let (end_tile_x, end_tile_y) = self
            .viewport
            .screen_to_tile(end.x.floor() as isize, end.y.floor() as isize);

        let line_points = plot_line(start_tile_x, start_tile_y, end_tile_x, end_tile_y);
        let brush_radius = (brush_size / 2) as isize;

        for (tx, ty) in line_points {
            for dy in -brush_radius..=brush_radius {
                for dx in -brush_radius..=brush_radius {
                    if let Some(tile) = self.brushed(tx + dx, ty + dy) {
                        self.world.set_tile(tx + dx, ty + dy, tile);
                    }
                }
            }
        }
    }

    fn create_central_panel(&mut self, ui: &mut egui::Ui) {
        self.viewport.set_texture_from_world(ui, &self.world);

        // Allocate a region for the viewport that can receive drag input
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(
                self.viewport.width_pixels as f32,
                self.viewport.height_pixels as f32,
            ),
            egui::Sense::click_and_drag(),
        );
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "World view"));

        // Act from the moment a button goes down on the view, not after egui's drag threshold,
        // so a click paints a dot and strokes and pans start where the pointer was pressed.
        let held_on_view = response.is_pointer_button_down_on();
        let (primary, secondary, pointer_delta) = ui.input(|i| {
            (
                i.pointer.primary_down(),
                i.pointer.secondary_down(),
                i.pointer.delta(),
            )
        });

        if held_on_view && secondary {
            self.move_viewport(pointer_delta);
        }

        match response.interact_pointer_pos() {
            Some(pointer) if held_on_view && primary => {
                let mouse_pos = (pointer - rect.min).to_pos2();
                // The first frame of a stroke paints a single point.
                let last = self.last_mouse_pos.unwrap_or(mouse_pos);
                self.paint_line(last, mouse_pos, self.brush_size);
                self.last_mouse_pos = Some(mouse_pos);
            }
            _ => self.last_mouse_pos = None,
        }

        self.viewport.paint(ui, rect);

        // Not `response.hover_pos()`: the readout overlaps the view and would steal its hover.
        let pointer = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|&p| rect.contains(p));
        if let Some(tile) = pointer.and_then(|p| self.tile_under(p - rect.min)) {
            hover_readout(ui, rect, hover_text(tile));
        }
    }

    /// The loaded tile under a viewport-pixel offset, if any.
    fn tile_under(&self, pixel: Vec2) -> Option<T> {
        let (x, y) = self
            .viewport
            .screen_to_tile(pixel.x.floor() as isize, pixel.y.floor() as isize);
        self.world.tile(x, y)
    }
}

/// The palette label for `tile`'s kind, or "" if the palette doesn't list it.
fn label<T: Tile>(tile: T) -> &'static str {
    T::PALETTE
        .iter()
        .find(|&&(t, _)| t == tile.kind())
        .map_or("", |&(_, label)| label)
}

/// What the hover readout says about `tile`: its label, and its temperature if it has one.
fn hover_text<T: Tile>(tile: T) -> String {
    match tile.temperature() {
        Some(t) => format!("{} · {t}°C", label(tile)),
        None => label(tile).to_owned(),
    }
}

/// `text` in a small see-through debug box tucked into the bottom-right corner of the view
/// at `rect`, so it hides as few tiles as possible.
fn hover_readout(ui: &mut egui::Ui, rect: egui::Rect, text: String) {
    // A child of the view's own layer, sensing hover only: a separate Area would take
    // presses, blocking painting under the readout.
    let layout = egui::Layout::bottom_up(egui::Align::Max);
    let mut corner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink(2.0))
            .layout(layout),
    );
    let text = egui::RichText::new(text)
        .small()
        .color(egui::Color32::WHITE);
    egui::Frame::new()
        .fill(egui::Color32::from_black_alpha(120))
        .inner_margin(egui::Margin::symmetric(3, 1))
        .corner_radius(2)
        .show(&mut corner, |ui| {
            ui.add(egui::Label::new(text).selectable(false))
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sims::falling_sand::{Element, Particle};
    use egui_kittest::{Harness, kittest::Queryable};

    /// A 2x2-chunk world of 8x8 tiles shown 2px per tile in a 32x16px viewport.
    fn small_app() -> App<Particle> {
        App::new(
            Viewport::new(32, 16, 2, 1),
            World::new(8, 8, 2, 2).with_seed(1),
        )
    }

    fn harness(app: App<Particle>) -> Harness<'static, App<Particle>> {
        Harness::builder()
            .with_size(Vec2::new(800.0, 300.0))
            .with_step_dt(FRAME)
            .build_ui_state(|ui, app: &mut App<Particle>| app.show(ui), app)
    }

    const FRAME: f32 = 1.0 / 60.0;

    #[test]
    fn top_speed_is_sixty_ticks_per_second() {
        assert_eq!(ticks_due(FRAME, 100).0, 1);
        assert_eq!(ticks_due(2.0 * FRAME, 100).0, 2);
        let (ticks, left) = ticks_due(1.5 * FRAME, 100);
        assert_eq!(ticks, 1);
        assert!((left - 0.5 * FRAME).abs() < 1e-5, "keeps the remainder");
    }

    #[test]
    fn a_long_stall_runs_at_most_four_ticks_and_drops_the_backlog() {
        assert_eq!(ticks_due(1.0, 100), (MAX_TICKS_PER_FRAME, 0.0));
    }

    #[test]
    fn lowest_speed_ticks_every_five_thirds_of_a_second() {
        assert_eq!(ticks_due(1.6, 1).0, 0);
        assert_eq!(ticks_due(1.7, 1).0, 1);
    }

    #[test]
    fn paused_app_neither_ticks_nor_saves_up_time() {
        let mut app = small_app();
        app.simulation_running = false;
        assert_eq!(app.ticks_this_frame(1.0), 0);
        app.simulation_running = true;
        assert_eq!(
            app.ticks_this_frame(FRAME),
            1,
            "time spent paused was not banked"
        );
    }

    #[test]
    fn default_app_keeps_four_chunks_loaded_beyond_the_view() {
        let mut app: App<Particle> = App::default();
        app.advance(1);
        // view 320x180 tiles = chunks x 0..=9, y 0..=5; the world has no negative chunks
        assert_eq!(app.world.loaded_bounds(), Some(((0, 0), (9 + 4, 5 + 4))));
    }

    #[test]
    fn paint_line_stamps_brush_along_the_line() {
        let mut app = small_app();
        app.brush_element = Element::Stone.into();
        // pixels (2,2) -> (8,2) are tiles (1,1) -> (4,1); brush 3 covers rows 0..=2
        app.paint_line(Pos2::new(2.0, 2.0), Pos2::new(8.0, 2.0), 3);
        for x in 0..=5 {
            for y in 0..=2 {
                assert_eq!(
                    app.world.tile(x, y).map(|p| p.element),
                    Some(Element::Stone),
                    "tile ({x},{y})"
                );
            }
        }
        assert_eq!(
            app.world.tile(6, 1).map(|p| p.element),
            Some(Element::Empty)
        );
        assert_eq!(
            app.world.tile(1, 3).map(|p| p.element),
            Some(Element::Empty)
        );
    }

    #[test]
    fn paint_respects_viewport_offset_and_negative_tiles() {
        let mut app = small_app();
        app.world.get_or_create_chunk(-1, 0);
        app.viewport.offset_x = -4; // two tiles left of the origin
        app.paint_line(Pos2::new(0.5, 0.0), Pos2::new(0.5, 0.0), 1);
        assert_eq!(
            app.world.tile(-2, 0).map(|p| p.element),
            Some(Element::Sand)
        );
        assert_eq!(
            app.world.tile(-1, 0).map(|p| p.element),
            Some(Element::Empty)
        );
    }

    #[test]
    fn pan_is_clamped_to_loaded_chunks() {
        let mut app = small_app(); // loaded area: 32x32 px, view 32x16 px
        app.move_viewport(Vec2::new(100.0, 100.0)); // drag right/down = view moves up/left
        assert_eq!((app.viewport.offset_x, app.viewport.offset_y), (0, 0));
        app.move_viewport(Vec2::new(-100.0, -100.0));
        assert_eq!((app.viewport.offset_x, app.viewport.offset_y), (0, 16));
    }

    #[test]
    fn pan_does_not_panic_when_view_is_larger_than_world() {
        let mut app = App::new(
            Viewport::new(64, 64, 2, 1),
            World::<Particle>::new(8, 8, 1, 1),
        );
        app.move_viewport(Vec2::new(-10.0, -10.0));
        assert_eq!((app.viewport.offset_x, app.viewport.offset_y), (0, 0));
    }

    #[test]
    fn pan_without_loaded_chunks_is_ignored() {
        let mut app = App::new(
            Viewport::new(32, 16, 2, 1),
            World::<Particle>::new(8, 8, 0, 0),
        );
        app.move_viewport(Vec2::new(-10.0, -10.0));
        assert_eq!((app.viewport.offset_x, app.viewport.offset_y), (0, 0));
    }

    #[test]
    fn pause_button_toggles_running() {
        let mut h = harness(small_app());
        h.run_steps(1);
        h.get_by_label("Pause").click();
        h.run_steps(2);
        assert!(!h.state().simulation_running);
        h.get_by_label("Run").click();
        h.run_steps(2);
        assert!(h.state().simulation_running);
    }

    #[test]
    fn step_button_advances_a_paused_world() {
        let mut app = small_app();
        app.simulation_running = false;
        app.world.set_tile(1, 0, Element::Sand);
        let mut h = harness(app);
        h.run_steps(1);
        assert_eq!(
            h.state().world.tile(1, 0).map(|p| p.element),
            Some(Element::Sand),
            "paused: no update"
        );
        h.get_by_label("Step Simulation").click();
        h.run_steps(2);
        assert_eq!(
            h.state().world.tile(1, 1).map(|p| p.element),
            Some(Element::Sand)
        );
    }

    #[test]
    fn reset_viewport_returns_to_origin() {
        let mut app = small_app();
        app.viewport.offset_x = 6;
        app.viewport.offset_y = 4;
        let mut h = harness(app);
        h.run_steps(1);
        h.get_by_label("Reset Viewport").click();
        h.run_steps(2);
        assert_eq!(
            (h.state().viewport.offset_x, h.state().viewport.offset_y),
            (0, 0)
        );
    }

    #[test]
    fn temperature_brush_sets_the_temperature_of_tiles_in_place_but_not_of_air() {
        let mut app = small_app();
        app.world.set_tile(1, 1, Element::Stone);
        app.brush_mode = BrushMode::Temperature;
        app.brush_temperature = 700;
        app.paint_line(Pos2::new(2.0, 2.0), Pos2::new(4.0, 2.0), 1); // tiles (1,1) -> (2,1)
        assert_eq!(
            app.world.tile(1, 1),
            Some(Particle {
                temperature: 700,
                ..Element::Stone.into()
            })
        );
        assert_eq!(app.world.tile(2, 1), Some(Particle::EMPTY));
    }

    #[test]
    fn choosing_temperature_mode_shows_its_slider() {
        let mut h = harness(small_app());
        h.run_steps(1);
        assert!(
            h.query_all_by_label("°C").next().is_none(),
            "paint mode has no slider"
        );
        h.get_by_label("Temperature").click();
        h.run_steps(2);
        assert_eq!(h.state().brush_mode, BrushMode::Temperature);
        assert!(h.query_all_by_label("°C").next().is_some());
    }

    #[test]
    fn game_of_life_offers_no_temperature_brush() {
        use crate::sims::game_of_life::LifeTile;
        let app: App<LifeTile> = App::new(Viewport::new(32, 16, 2, 1), World::new(8, 8, 2, 2));
        let mut h = Harness::builder()
            .with_size(Vec2::new(800.0, 300.0))
            .build_ui_state(|ui, app: &mut App<LifeTile>| app.show(ui), app);
        h.run_steps(1);
        assert!(
            h.query_all_by_label("Brush Size").next().is_some(),
            "the panel is drawn"
        );
        assert!(h.query_by_label("Temperature").is_none());
    }

    #[test]
    fn brush_menu_shows_the_selected_tile_by_its_label() {
        let mut h = harness(small_app());
        h.run_steps(1);
        // the label, not the tile's debug dump ("Particle { element: Sand, .. }")
        assert!(h.query_by_value("Sand").is_some(), "shows the brush label");
    }

    #[test]
    fn brush_menu_lists_palette_and_selects_tile() {
        let mut h = harness(small_app());
        h.run_steps(1);
        h.get_by_label("Tile Type").click();
        h.run_steps(2);
        h.get_by_label("Stone").click();
        h.run_steps(2);
        assert_eq!(h.state().brush_element.element, Element::Stone);
    }

    #[test]
    fn running_app_advances_one_tick_per_sixtieth_of_a_second() {
        let mut h = harness(small_app()); // building the harness may already run a few frames
        let before = h.state().world.tick();
        h.run_steps(3);
        assert_eq!(
            h.state().world.tick() - before,
            3,
            "one tick per 1/60 s step"
        );
    }

    /// Press `button` at `from`, move to `to`, release.
    fn drag(
        h: &mut Harness<'static, App<Particle>>,
        button: egui::PointerButton,
        from: Pos2,
        to: Pos2,
    ) {
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        h.event(egui::Event::PointerMoved(from));
        h.event(press(from, true));
        h.run_steps(1);
        for i in 1..=4 {
            h.event(egui::Event::PointerMoved(
                from + (to - from) * (i as f32 / 4.0),
            ));
            h.run_steps(1);
        }
        h.event(press(to, false));
        h.run_steps(1);
    }

    fn viewport_origin(h: &Harness<'static, App<Particle>>) -> Pos2 {
        h.get_by_label("World view").rect().min
    }

    #[test]
    fn hovering_the_view_shows_the_tile_and_its_temperature() {
        let mut app = small_app();
        app.simulation_running = false;
        app.world.set_tile(
            3,
            2,
            Particle {
                temperature: 640,
                ..Element::Stone.into()
            },
        );
        let mut h = harness(app);
        h.run_steps(1);
        let origin = viewport_origin(&h);
        h.event(egui::Event::PointerMoved(origin + Vec2::new(7.0, 5.0))); // tile (3, 2)
        h.run_steps(1);
        assert!(h.query_by_label("Stone · 640°C").is_some());
        h.event(egui::Event::PointerMoved(origin + Vec2::new(1.0, 1.0))); // tile (0, 0)
        h.run_steps(1);
        assert!(
            h.query_by_label("Empty · 20°C").is_some(),
            "even under the readout"
        );
        drag(
            &mut h,
            egui::PointerButton::Primary,
            origin + Vec2::new(1.0, 1.0),
            origin + Vec2::new(1.0, 1.0),
        );
        assert_eq!(
            h.state().world.tile(0, 0).map(|p| p.element),
            Some(Element::Sand),
            "the readout must not block painting under it"
        );
        h.event(egui::Event::PointerGone);
        h.run_steps(1);
        assert!(
            h.query_by_label("Sand · 20°C").is_none(),
            "hidden off the view"
        );
    }

    #[test]
    fn tiles_without_temperature_are_described_by_label_alone() {
        use crate::sims::game_of_life::LifeTile;
        assert_eq!(hover_text(LifeTile::Alive), "Alive");
    }

    #[test]
    fn left_drag_paints_tiles() {
        let mut app = small_app();
        app.simulation_running = false;
        app.brush_size = 1;
        app.brush_element = Element::Stone.into();
        let mut h = harness(app);
        h.run_steps(1);
        let origin = viewport_origin(&h);
        drag(
            &mut h,
            egui::PointerButton::Primary,
            origin + Vec2::new(1.0, 5.0),
            origin + Vec2::new(13.0, 5.0),
        );
        let painted: Vec<isize> = (0..8)
            .filter(|&x| h.state().world.tile(x, 2).map(|p| p.element) == Some(Element::Stone))
            .collect();
        assert_eq!(painted, (0..=6).collect::<Vec<_>>());
        assert_eq!(h.state().last_mouse_pos, None, "stroke ends on release");
    }

    #[test]
    fn right_drag_pans_the_view() {
        let mut app = small_app();
        app.simulation_running = false;
        let mut h = harness(app);
        h.run_steps(1);
        let origin = viewport_origin(&h);
        drag(
            &mut h,
            egui::PointerButton::Secondary,
            origin + Vec2::new(10.0, 10.0),
            origin + Vec2::new(10.0, 2.0),
        );
        assert_eq!(h.state().viewport.offset_y, 8);
        assert_eq!(
            h.state().world.tile(5, 5).map(|p| p.element),
            Some(Element::Empty),
            "panning must not paint"
        );
    }
}
