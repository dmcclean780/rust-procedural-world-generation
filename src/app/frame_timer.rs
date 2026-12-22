use std::time::Instant;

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
        let now = Instant::now();
        let delta = now.duration_since(self.last_frame);
        self.last_frame = now;

        // Compute instantaneous FPS
        self.fps = 1.0 / delta.as_secs_f32();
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
