use std::time::Instant;

/// Frames per second, measured from the gap between consecutive ticks.
pub struct FrameTimer {
    last_frame: Instant,
    fps: f32,
}

impl FrameTimer {
    pub fn new() -> Self {
        Self {
            last_frame: Instant::now(),
            fps: 0.0,
        }
    }

    pub fn tick(&mut self) {
        self.tick_at(Instant::now());
    }

    fn tick_at(&mut self, now: Instant) {
        let delta = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;
        // Two ticks in the same instant would give infinity; keep the last reading instead.
        if delta > 0.0 {
            self.fps = 1.0 / delta;
        }
    }

    pub fn get_fps(&self) -> f32 {
        self.fps
    }
}

impl Default for FrameTimer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn fps_is_inverse_of_frame_gap() {
        let mut timer = FrameTimer::default();
        assert_eq!(timer.get_fps(), 0.0);
        let start = timer.last_frame;
        timer.tick_at(start + Duration::from_millis(20));
        assert!((timer.get_fps() - 50.0).abs() < 0.01);
    }

    #[test]
    fn zero_gap_keeps_previous_reading() {
        let mut timer = FrameTimer::new();
        let start = timer.last_frame;
        timer.tick_at(start + Duration::from_millis(10));
        timer.tick_at(start + Duration::from_millis(10));
        assert!((timer.get_fps() - 100.0).abs() < 0.01);
        timer.tick();
        assert!(timer.get_fps().is_finite());
    }
}
