//! Windowed sinc used by PrimeFIR and Silken. Each plug-in owns its tap positions.
type Frame = [f64; 2];
const TAPS: usize = 998;
const HISTORY: usize = 8192; // Longest sparse offset is 7919 samples.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Spacing {
    Uniform,
    Sparse,
}

#[derive(Debug)]
pub struct Filter {
    offsets: &'static [u16],
    history: Box<[Frame]>,
    write: usize,
    spacing: Spacing,
    frequency: f64,
    length: usize,
    center: usize,
    window: Box<[f64]>,
    lobes: Box<[f64]>,
    radius: usize,
    taps: Box<[f64]>,
}

impl Filter {
    /// # Panics
    /// All 998 tap offsets must be positive and fit in the history.
    pub fn new(offsets: &'static [u16]) -> Self {
        assert!(offsets.len() >= TAPS);
        assert!(offsets.iter().all(|&x| x > 0 && usize::from(x) < HISTORY));
        Self {
            offsets,
            history: vec![[0.0; 2]; HISTORY].into_boxed_slice(),
            write: 0,
            spacing: Spacing::Uniform,
            frequency: 0.0,
            length: 0,
            center: 0,
            window: vec![0.0; TAPS].into_boxed_slice(),
            lobes: vec![0.0; TAPS].into_boxed_slice(),
            radius: 0,
            taps: vec![0.0; TAPS].into_boxed_slice(),
        }
    }

    pub fn reset(&mut self) {
        self.history.fill([0.0; 2]);
        self.write = 0;
    }

    /// Return the scaled frequency for the plug-in's output compensation.
    pub fn tune(&mut self, length: usize, control: f32, scale: f64, spacing: Spacing) -> f64 {
        let length = length.clamp(2, TAPS);
        let freq = (f64::from(control).powf(2.0) * std::f64::consts::FRAC_PI_2).max(0.0001);
        let center = (length as f64 * (freq.sin() * 0.5)) as usize;
        let frequency = freq / scale;
        let retune = self.frequency != frequency || self.spacing != spacing;
        if !retune && self.length == length && self.center == center {
            return frequency;
        }

        // Window changes do not invalidate a sinc evaluated at the same
        // frequency. A frequency sweep can likewise reuse the entire window.
        if self.length != length {
            for (i, value) in self.window[..length].iter_mut().enumerate() {
                *value = (i as f64 / length as f64 * std::f64::consts::PI).sin();
            }
            self.length = length;
        }
        if retune {
            self.radius = 0;
            self.frequency = frequency;
            self.spacing = spacing;
        }
        // sinc is even. The two sides share one evaluation per distance.
        let radius = center.max(length - 1 - center);
        for d in self.radius + 1..=radius {
            let phase = match spacing {
                Spacing::Uniform => d as f64,
                Spacing::Sparse => f64::from(self.offsets[d]),
            } * frequency;
            self.lobes[d] = phase.sin() / phase;
        }
        self.radius = self.radius.max(radius);
        self.center = center;
        for (i, tap) in self.taps[..length].iter_mut().enumerate() {
            *tap = self.lobes[i.abs_diff(center)] * self.window[i];
        }
        self.taps[center] = 1.0;
        frequency
    }

    /// Both effects skip tap zero. Return the filtered pair and the dry
    /// sample at the window center, which Silken mixes back after filtering.
    pub fn process(&mut self, input: Frame) -> (Frame, Frame) {
        let write = self.write;
        self.history[write] = input;
        self.write = write.wrapping_sub(1) & (HISTORY - 1);
        let read = |i| {
            let delay = match self.spacing {
                Spacing::Uniform => i,
                Spacing::Sparse => usize::from(self.offsets[i]),
            };
            self.history[(write + delay) & (HISTORY - 1)]
        };
        let mut sum = [0.0; 2];
        for (i, tap) in self.taps[..self.length].iter().enumerate().skip(1) {
            let [left, right] = read(i);
            sum[0] += left * tap;
            sum[1] += right * tap;
        }
        (sum, read(self.center))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retuning_reproduces_the_direct_window_at_every_tap() {
        const OFFSETS: [u16; TAPS] = {
            let mut offsets = [1; TAPS];
            let mut i = 0;
            while i < TAPS {
                offsets[i] = (1 + i * 7) as u16;
                i += 1;
            }
            offsets
        };
        let mut filter = Filter::new(&OFFSETS);
        for spacing in [Spacing::Sparse, Spacing::Uniform] {
            for (length, control, scale) in [
                (998, 1.0, 4.0),
                (998, 0.3, 4.0),
                (2, 0.3, 4.0),
                (773, 0.3, 4.0),
                (773, 0.3, 1.0),
                (998, 0.0, 1.0),
                (998, 1.0, 4.0),
            ] {
                let frequency = filter.tune(length, control, scale, spacing);
                for (i, &tap) in filter.taps[..length].iter().enumerate() {
                    let center = filter.center;
                    let expected = if i == center {
                        1.0
                    } else {
                        let phase = match spacing {
                            Spacing::Uniform => i as f64 - center as f64,
                            Spacing::Sparse => f64::from(OFFSETS[i.abs_diff(center)]),
                        } * frequency;
                        phase.sin() / phase
                            * (i as f64 / length as f64 * std::f64::consts::PI).sin()
                    };
                    assert_eq!(tap.to_bits(), expected.to_bits(), "tap {i} of {length}");
                }
            }
        }
    }
}
