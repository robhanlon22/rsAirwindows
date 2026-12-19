//! Isolator2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::sections::IsolatorBank, math, noise, ramp};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    lowpass: IsolatorBank,
    gains: Option<[f64; 2]>,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [frequency, resonance, high, low] = params.map(f64::from);
        let cutoff = (frequency.powf(2.0 * math::scale(sample_rate).sqrt()) * 0.4999).max(0.0005);
        let resonance = resonance.powf(2.0);
        self.lowpass.tune(cutoff, 1.0 + resonance);
        let next_high = high * (1.0 - resonance);
        let next_low = low * (1.0 - resonance);
        let target = [next_high, next_low];
        let [start_high, start_low] = span.retarget(&mut self.gains, target, |a, b, r| {
            std::array::from_fn(|i| r.between_or_hold(a[i], b[i]))
        });
        let bypass = frequency == 1.0 && next_high <= 0.0 && next_low >= 1.0;

        for (l, r, ramp) in span.frames(left, right) {
            let dry = self.noise.input(*l, *r);
            // The crossover keeps tracking the input even at full bypass.
            let filtered = self.lowpass.filter(dry, ramp);
            self.lowpass.bound::<256>();
            let output = if bypass {
                dry
            } else {
                let high = ramp.between(start_high, next_high);
                let low = ramp.between(start_low, next_low);
                std::array::from_fn(|i| filtered[i] * low + (dry[i] - filtered[i]) * high)
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Kernel, Precision, State};

    #[test]
    fn bypass_outputs_dry_audio_but_keeps_the_crossover_running() {
        let render = |impulse| {
            let mut state = State::default();
            let mut left = [impulse];
            let mut right = [0.125];
            state.render(
                Precision::Double,
                44100.0,
                &[1.0, 0.0, 0.0, 1.0],
                &mut left,
                &mut right,
            );
            assert_eq!(left, [impulse]);
            left[0] = 0.25;
            state.render(
                Precision::Double,
                44100.0,
                &[0.5, 0.0, 0.0, 1.0],
                &mut left,
                &mut right,
            );
            [left[0], right[0]]
        };
        let positive = render(0.5);
        let negative = render(-0.5);
        assert_ne!(positive[0], negative[0]);
        assert_eq!(positive[1], negative[1]);
    }
}
