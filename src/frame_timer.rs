#![allow(unused)]
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct FrameTimer {
    fixed_timestep: Duration,
    max_frame_delta: Duration,

    last_frame_begin: Instant,
    current_frame_begin: Instant,

    frame_delta: Duration,
    accumulator: Duration,

    frame_work_duration: Duration,
    total_fixed_ticks: u64,
    fixed_ticks_this_frame: u32,
}

impl FrameTimer {
    pub fn new(fixed_timestep_duration: Duration) -> Self {
        assert!(
            !fixed_timestep_duration.is_zero(),
            "fixed timestep must be non-zero"
        );

        let now = Instant::now();

        Self {
            fixed_timestep: fixed_timestep_duration,

            // Prevents death spirals after a breakpoint, resize stall, tab-out, etc.
            max_frame_delta: Duration::from_millis(250),

            last_frame_begin: now,
            current_frame_begin: now,

            frame_delta: Duration::ZERO,
            accumulator: Duration::ZERO,

            frame_work_duration: Duration::ZERO,
            total_fixed_ticks: 0,
            fixed_ticks_this_frame: 0,
        }
    }

    pub fn begin_frame(&mut self) -> f32 {
        let now = Instant::now();

        self.current_frame_begin = now;
        self.fixed_ticks_this_frame = 0;

        let raw_delta = now.duration_since(self.last_frame_begin);
        self.last_frame_begin = now;

        self.frame_delta = raw_delta.min(self.max_frame_delta);
        self.accumulator += self.frame_delta;
        self.get_delta_time()
    }

    /// Variable timestep, suitable for render-only animation, UI, camera smoothing, etc.
    pub fn get_delta_time(&self) -> f32 {
        duration_as_secs_f32(self.frame_delta)
    }

    /// Fixed timestep, suitable for simulation/physics.
    pub fn get_fixed_delta_time(&self) -> f32 {
        duration_as_secs_f32(self.fixed_timestep)
    }

    /// Consume one fixed simulation tick if enough accumulated time exists.
    ///
    /// Usage:
    ///
    /// while timer.fixed_tick() {
    ///     sim.update(timer.get_fixed_delta_time());
    /// }
    pub fn fixed_tick(&mut self) -> bool {
        if self.accumulator >= self.fixed_timestep {
            self.accumulator = self.accumulator.saturating_sub(self.fixed_timestep);

            self.total_fixed_ticks += 1;
            self.fixed_ticks_this_frame += 1;

            true
        } else {
            false
        }
    }

    /// Fraction of the next fixed tick already accumulated.
    ///
    /// Useful for render interpolation:
    ///
    /// render_alpha = 0.0 means exactly on the previous sim tick.
    /// render_alpha = 1.0 means almost at the next sim tick.
    pub fn get_fixed_alpha(&self) -> f32 {
        let fixed = duration_as_secs_f32(self.fixed_timestep);

        if fixed == 0.0 {
            0.0
        } else {
            duration_as_secs_f32(self.accumulator) / fixed
        }
    }

    /// Call after rendering. Mostly useful for profiling / stats.
    pub fn end_frame(&mut self) {
        self.frame_work_duration = Instant::now().duration_since(self.current_frame_begin);
    }

    pub fn get_frame_work_duration(&self) -> Duration {
        self.frame_work_duration
    }

    pub fn get_frame_work_time(&self) -> f32 {
        duration_as_secs_f32(self.frame_work_duration)
    }

    pub fn get_fixed_ticks_this_frame(&self) -> u32 {
        self.fixed_ticks_this_frame
    }

    pub fn get_total_fixed_ticks(&self) -> u64 {
        self.total_fixed_ticks
    }

    pub fn get_fixed_timestep_duration(&self) -> Duration {
        self.fixed_timestep
    }

    pub fn set_max_frame_delta(&mut self, max_frame_delta: Duration) {
        assert!(
            !max_frame_delta.is_zero(),
            "max frame delta must be non-zero"
        );
        self.max_frame_delta = max_frame_delta;
    }

    /// Useful after loading screens / blocking operations / debugger breaks.
    pub fn reset_accumulator(&mut self) {
        self.accumulator = Duration::ZERO;
        self.frame_delta = Duration::ZERO;
        self.last_frame_begin = Instant::now();
    }
}

fn duration_as_secs_f32(duration: Duration) -> f32 {
    duration.as_secs_f64() as f32 + duration.subsec_nanos() as f32 * 1e-9
}
