//! Supply sag and thickness shaping shared by PowerSag and Logical4.

/// The caller owns the shared clock. Logical4 moves it before each frame
/// even for inactive stages. PowerSag moves it after processing the frame.
/// The two endpoints alias on a write, exactly as in the mirrored array.
#[derive(Debug)]
pub struct Supply<const SPAN: usize> {
    history: Box<[f64]>,
    control: f64,
}

impl<const SPAN: usize> Default for Supply<SPAN> {
    fn default() -> Self {
        Self {
            history: vec![0.; SPAN * 2 + 1].into_boxed_slice(),
            control: 0.0,
        }
    }
}
impl<const SPAN: usize> Supply<SPAN> {
    pub fn reset(&mut self) {
        self.history.fill(0.0);
        self.control = 0.0;
    }
    #[inline]
    pub fn apply(&mut self, x: f64, cursor: usize, delay: usize, intensity: f64) -> f64 {
        debug_assert!(cursor <= SPAN && (1..=SPAN).contains(&delay));
        let level = x.abs() * intensity;
        self.history[cursor] = level;
        self.history[cursor + SPAN] = level;
        self.control += level / delay as f64;
        self.control -= self.history[cursor + delay] / delay as f64;
        self.control -= 1e-6;
        let gain = if self.control > 1.0 {
            (1.0 - (self.control - 1.0)).max(0.5)
        } else {
            1.0
        };
        self.control = self.control.clamp(0.0, 1.0);
        color(x, (1.0 - self.control) * 2.0 - 1.0) * gain
    }
}

fn color(x: f64, thickness: f64) -> f64 {
    let level = x.abs().min(crate::clip::SINE_LIMIT);
    let bridge = if thickness > 0.0 {
        level.sin()
    } else {
        1.0 - level.cos()
    };
    let wet = thickness.abs();
    if x > 0.0 {
        x * (1.0 - wet) + bridge * wet
    } else {
        x * (1.0 - wet) - bridge * wet
    }
}
