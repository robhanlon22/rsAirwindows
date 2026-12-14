//! Midpoint interpolation and alternating distortion residuals.
//! Density2 switches banks every half-step. MultiBandDistortion keeps
//! the same bank for both evaluations and switches once per stereo frame.
#[derive(Default)]
pub(crate) struct Residual {
    previous: [f64; 3],
    difference: [f64; 2],
}

impl Residual {
    pub(crate) fn midpoint(&mut self, x: f64) -> f64 {
        let [a, b, c] = self.previous;
        self.previous = [x, a, b];
        (x + a + (-b + c) * 0.041421356237309505) / 2.0
    }

    pub(crate) fn push(&mut self, delta: f64, bank: usize) -> f64 {
        const DECAY: f64 = 0.915965594177219;
        self.difference = self.difference.map(|d| d * DECAY);
        self.difference[bank] += delta;
        self.difference[1 - bank] -= delta;
        self.difference[bank] * DECAY
    }
}
