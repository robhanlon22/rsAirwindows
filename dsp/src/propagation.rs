//! Shared nonlinear delay and distance stages.
#[derive(Debug)]
pub struct Discontinuity<const LENGTH: usize = 90> {
    history: [f64; LENGTH],
    write: usize,
    position: f64,
}

impl<const LENGTH: usize> Default for Discontinuity<LENGTH> {
    fn default() -> Self {
        const { assert!(LENGTH >= 2) };
        Self {
            history: [0.0; LENGTH],
            write: 1,
            position: 0.0,
        }
    }
}

impl Discontinuity {
    pub fn gain(control: f32, sample_rate: f64) -> f64 {
        let reference = f64::from(control) * 70.0 + 70.0;
        7.5e-08 * 10.0f64.powf(reference / 20.0) * crate::math::scale(sample_rate)
    }
}

impl<const LENGTH: usize> Discontinuity<LENGTH> {
    /// Stop at one revolution. Discontapeity drives this tap directly,
    /// whereas the shorter console and room delays limit their input first.
    pub fn process(&mut self, input: f64) -> f64 {
        self.history[self.write] = input;
        self.position = (self.position * 0.5 + (input * (input * 0.25 - 0.5) * 0.5).abs()).min(1.0);
        let offset = self.position * LENGTH as f64;
        let fraction = offset - offset.floor();
        let first = (self.write + LENGTH - offset as usize) % LENGTH;
        let second = (first + LENGTH - 1) % LENGTH;
        self.write = (self.write + 1) % LENGTH;
        self.history[first] * (1.0 - fraction) + self.history[second] * fraction
    }
}

#[derive(Default, Debug)]
pub struct FastDistance {
    position: [f32; 4],
    velocity: [f32; 4],
}

impl FastDistance {
    pub fn process(&mut self, input: f64, distance: f32, precision: crate::Precision) -> f64 {
        let rate = distance * 0.875;
        let first = self.position[0];
        let old = self.velocity[0];
        self.velocity[0] = if precision.is_single() {
            rate * (input as f32 * 0.5 - first - old) + old
        } else {
            (f64::from(rate) * (input * 0.5 - f64::from(first) - f64::from(old)) + f64::from(old))
                as f32
        };
        for (pair, v) in self.position.windows(2).zip(&mut self.velocity[1..]) {
            *v += distance * (pair[0] - pair[1] - *v);
        }
        self.position[0] += rate * self.velocity[0];
        for (p, v) in self.position[1..].iter_mut().zip(&self.velocity[1..]) {
            *p += distance * v;
        }
        f64::from(self.position[2] + self.position[3])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn driven_delay_stops_at_one_turn() {
        let mut delay = Discontinuity::<256>::default();
        for x in [1000.0, -500.0, 20.0] {
            assert_eq!(delay.process(x), x);
        }
        assert_eq!(delay.position, 1.0);
    }
}
