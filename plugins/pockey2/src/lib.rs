//! Pockey2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, ramp::Crossfade};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect =
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Return<State, 3, 2>, 3, 0b110>;

fn quantize(input: f64, levels: f64) -> f64 {
    // The original compressor normalizes by ln(255), while the expansion
    // uses base 256. Truncate the magnitude before restoring its sign.
    let compressed = (1.0 + 255.0 * input.abs().min(1.0)).ln() / 255.0_f64.ln();
    let step = (compressed * levels).floor() / levels;
    let expanded = (256.0_f64.powf(step.min(1.0)) - 1.0) / 255.0;
    expanded.copysign(input)
}

#[derive(Debug, Default)]
struct State {
    change: Crossfade<usize>,
    heads: [Hold; 2],
    previous_input: [f64; 2],
    noise: noise::Stereo,
}

#[derive(Debug, Default, Clone)]
struct Hold {
    held: [f64; 2],
    remaining: usize,
}

impl Hold {
    fn sample(&mut self, period: usize, crushed: [f64; 2], blur: [f64; 2]) -> [f64; 2] {
        let previous = self.held;
        if self.capture(period) {
            self.held = crushed;
        }
        std::array::from_fn(|i| self.held[i] * blur[i] + previous[i] * (1. - blur[i]))
    }

    fn capture(&mut self, period: usize) -> bool {
        if self.remaining == 0 {
            // Changes to DeFreq take effect at the next capture. Both zero
            // and one sample periods capture every input.
            self.remaining = period.saturating_sub(1);
            true
        } else {
            self.remaining -= 1;
            false
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, resolution, _] = params.map(f64::from);
        let scale = math::scale(rate);
        let period = ((frequency.powf(3.0) * 32.0 * scale).floor() as usize).max(1);
        let levels = 2.0_f64.powf(4.0 + resolution * 12.0).trunc();
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let crushed = dry.map(|x| quantize(x, levels));
            let blur = std::array::from_fn(|i| {
                let change = (crushed[i] - self.previous_input[i]).abs();
                (0.6180339887498949 - change * scale).max(0.0)
            });
            self.previous_input = dry;
            // A short edit on the capture frame must not move every later
            // capture. Keep the old countdown live until the new ratio wins.
            let processed =
                self.change
                    .render_with(period, rate, &mut self.heads, |ticks, head| {
                        head.sample(ticks, crushed, blur)
                    });
            [*l, *r] = self.noise.output(processed, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortening_the_period_preserves_the_active_hold() {
        let mut state = Hold::default();
        assert!(state.capture(3));
        assert!(!state.capture(0));
        assert!(!state.capture(1));
        assert!(state.capture(0));
        assert!(state.capture(1));
    }
}
