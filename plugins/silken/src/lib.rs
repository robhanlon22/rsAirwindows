//! Silken · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, sinc::NativeSilken};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    filter: NativeSilken,
    wet: airwindows_dsp::ramp::Gains<1>,
    noise: noise::Stereo,
    previous: [f64; 2],
}

fn soften(previous: &mut f64, input: f64) -> f64 {
    let speed = 1.0 / input.abs().max(1.0);
    let next = input.sin() * 0.9549925859 * speed + *previous * (1.0 - speed);
    // The original descending copy carries the newest value all the way
    // to slot zero each sample. Only the preceding frame is audible.
    std::mem::replace(previous, next)
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.filter.reset();
        self.wet = Default::default();
        self.noise = noise::Stereo::default();
        self.previous = [0.0; 2];
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[silken, control, window] = params;
        let target = [f64::from(silken)];
        self.filter.tune(window, control, sample_rate);
        // Only the wet mix uses the continuous ramp. Keep its two stages and the
        // original f32 rounding, while tuning Frequency and Window once.
        let mut finish = |(sum, aligned): ([f64; 2], [f64; 2])| {
            let wet = f64::from(self.wet.follow(target, sample_rate)[0] as f32);
            let frame = std::array::from_fn(|i| {
                aligned[i] * (wet + 1.0) - soften(&mut self.previous[i], sum[i]) * wet
            });
            self.noise.output(frame, precision)
        };
        for (l, r) in left.iter_mut().zip(right) {
            [*l, *r] = finish(self.filter.process([*l, *r]));
        }
    }
}

#[test]
fn zero_amount_uses_original_center_at_each_rate() {
    for (rate, delay) in [(44100., 20), (48000., 21), (96000., 38), (192000., 74)] {
        let mut state = State::default();
        let mut left = [0.; 1024];
        let mut right = left;
        left[0] = 0.25;
        right[0] = -0.125;
        state.render(
            Precision::Double,
            rate,
            &[0., 0.5, 0.5],
            &mut left,
            &mut right,
        );
        assert_eq!(DESCRIPTOR.latency_at(rate), 0);
        for (i, (l, r)) in left.into_iter().zip(right).enumerate() {
            let expected = if i == delay { 0.25 } else { 0. };
            assert_eq!([l, r], [expected, -0.5 * expected]);
        }
    }
}
