/// Responsive device viewport classification used for particle and effect scaling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportClass {
    Mobile,
    Tablet,
    Desktop,
}

impl ViewportClass {
    pub fn from_css_width(width: f32) -> Self {
        if width < 640.0 {
            Self::Mobile
        } else if width < 1024.0 {
            Self::Tablet
        } else {
            Self::Desktop
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mobile => "mobile",
            Self::Tablet => "tablet",
            Self::Desktop => "desktop",
        }
    }
}

/// Adaptive visual quality tier based on device capability and measured frame times.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QualityTier {
    High,
    Balanced,
    Eco,
}

impl QualityTier {
    /// Returns the shader quality scalar (`1.0`, `0.5`, `0.0`).
    pub fn shader_level(self) -> f32 {
        match self {
            Self::High => 1.0,
            Self::Balanced => 0.5,
            Self::Eco => 0.0,
        }
    }

    /// Returns the particle budget scaled by both quality tier and viewport class.
    pub fn particle_budget(self, max_particles: usize, viewport: ViewportClass) -> usize {
        let cap = match viewport {
            ViewportClass::Mobile => 28,
            ViewportClass::Tablet => 48,
            ViewportClass::Desktop => max_particles,
        };
        let scaled = match self {
            Self::High => cap,
            Self::Balanced => (cap * 3 / 4).max(18),
            Self::Eco => (cap / 2).max(12),
        };
        scaled.min(max_particles)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::High => "High",
            Self::Balanced => "Balanced",
            Self::Eco => "Eco",
        }
    }

    fn step_down(self) -> Self {
        match self {
            Self::High => Self::Balanced,
            Self::Balanced | Self::Eco => Self::Eco,
        }
    }
}

/// Frame-pacing metrics, smoothed pointer/scroll state, and adaptive quality state.
#[derive(Clone, Copy, Debug)]
pub struct FrameState {
    pub dt: f32,
    pub elapsed_sec: f32,
    pub smooth_pointer: [f32; 2],
    pub smooth_scroll_parallax: f32,
    pub fps: f32,
    pub avg_frame_ms: f32,
    pub max_frame_ms: f32,
    pub quality: QualityTier,
    pub quality_changed: bool,
    pub telemetry_ready: bool,
}

/// Tracks frame deltas, exponential smoothing, and automatic degradation on weaker devices.
pub struct AnimationController {
    start_ms: f64,
    last_ms: f64,
    elapsed_sec: f32,
    smooth_pointer: [f32; 2],
    smooth_scroll_parallax: f32,
    window_sec: f32,
    window_frames: u32,
    window_max_ms: f32,
    fps: f32,
    avg_frame_ms: f32,
    max_frame_ms: f32,
    quality: QualityTier,
    slow_windows: u8,
}

impl AnimationController {
    /// Chooses initial quality tier from hardware concurrency, WebGPU availability, and viewport.
    pub fn new(
        now_ms: f64,
        is_hardware_webgpu: bool,
        hardware_threads: usize,
        viewport: ViewportClass,
    ) -> Self {
        let quality = if !is_hardware_webgpu {
            QualityTier::Eco
        } else if viewport == ViewportClass::Mobile
            || (hardware_threads > 0 && hardware_threads <= 4)
        {
            QualityTier::Balanced
        } else {
            QualityTier::High
        };

        Self {
            start_ms: now_ms,
            last_ms: now_ms,
            elapsed_sec: 0.0,
            smooth_pointer: [0.0, 0.0],
            smooth_scroll_parallax: 0.0,
            window_sec: 0.0,
            window_frames: 0,
            window_max_ms: 0.0,
            fps: 0.0,
            avg_frame_ms: 0.0,
            max_frame_ms: 0.0,
            quality,
            slow_windows: 0,
        }
    }

    /// Re-anchors the frame clock after returning from a backgrounded tab.
    pub fn reset_timestamp(&mut self, now_ms: f64) {
        self.last_ms = now_ms;
    }

    /// Returns the initial quality tier before the first tick.
    pub fn quality(&self) -> QualityTier {
        self.quality
    }

    /// Advances simulation time, smooths pointer/scroll, and adapts quality if sustained slow frames occur.
    pub fn tick(
        &mut self,
        now_ms: f64,
        target_pointer: [f32; 2],
        target_scroll_parallax: f32,
        reduced_motion: bool,
    ) -> FrameState {
        let raw_ms = (now_ms - self.last_ms).max(0.0) as f32;
        self.last_ms = now_ms;

        let dt = (raw_ms * 0.001).clamp(0.0001, 0.05);
        self.elapsed_sec = ((now_ms - self.start_ms).max(0.0) * 0.001) as f32;

        if reduced_motion {
            self.smooth_pointer = target_pointer;
            self.smooth_scroll_parallax = target_scroll_parallax;
        } else {
            let follow_ptr = 1.0 - (-14.0 * dt).exp();
            self.smooth_pointer[0] += (target_pointer[0] - self.smooth_pointer[0]) * follow_ptr;
            self.smooth_pointer[1] += (target_pointer[1] - self.smooth_pointer[1]) * follow_ptr;

            let follow_scroll = 1.0 - (-10.0 * dt).exp();
            self.smooth_scroll_parallax +=
                (target_scroll_parallax - self.smooth_scroll_parallax) * follow_scroll;
        }

        self.window_sec += dt;
        self.window_frames += 1;
        if raw_ms > self.window_max_ms && raw_ms < 250.0 {
            self.window_max_ms = raw_ms;
        }

        let mut telemetry_ready = false;
        let mut quality_changed = false;

        if self.window_sec >= 0.5 {
            self.fps = self.window_frames as f32 / self.window_sec;
            self.avg_frame_ms = (self.window_sec * 1000.0) / self.window_frames as f32;
            self.max_frame_ms = self.window_max_ms;
            self.window_sec = 0.0;
            self.window_frames = 0;
            self.window_max_ms = 0.0;
            telemetry_ready = true;

            // Step down High -> Balanced below ~45 FPS, and Balanced -> Eco only below ~28 FPS
            let threshold_ms = match self.quality {
                QualityTier::High => 22.0,
                QualityTier::Balanced => 36.0,
                QualityTier::Eco => f32::MAX,
            };
            if self.avg_frame_ms > threshold_ms && self.quality != QualityTier::Eco {
                self.slow_windows = self.slow_windows.saturating_add(1);
                if self.slow_windows >= 2 {
                    let next = self.quality.step_down();
                    if next != self.quality {
                        self.quality = next;
                        quality_changed = true;
                    }
                    self.slow_windows = 0;
                }
            } else {
                self.slow_windows = 0;
            }
        }

        FrameState {
            dt,
            elapsed_sec: self.elapsed_sec,
            smooth_pointer: self.smooth_pointer,
            smooth_scroll_parallax: self.smooth_scroll_parallax,
            fps: self.fps,
            avg_frame_ms: self.avg_frame_ms,
            max_frame_ms: self.max_frame_ms,
            quality: self.quality,
            quality_changed,
            telemetry_ready,
        }
    }
}
