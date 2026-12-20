//! BezEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Calibrated<State, 5>, 5, 0b10101>,
    metadata::METADATA
);

use airwindows_dsp::bez_eq::Interpolator;

#[derive(Default)]
struct State {
    mid: Interpolator,
    bass: Interpolator,
    noise: noise::Stereo,
}

fn interval(frequency: f64, floor: f64) -> f64 {
    1.0 / (1.0 / frequency.clamp(floor, 1.0)).floor()
}

// The treble term contains the unfiltered signal. Each four-band
// pass applies its high gain once, independently of the split points.
impl airwindows_dsp::resample::Direct<5> for State {
    fn direct(input: [f64; 2], params: &[f32; 5]) -> [f64; 2] {
        let level = f64::from(params[0]);
        let gain = (level * 2.).powi(2);
        input.map(|x| x * gain)
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [treble, upper, mid, lower, bass] = params.map(f64::from);
        let [treble, mid, bass] = [treble, mid, bass].map(|gain| {
            let gain = gain * 2.0;
            gain * gain
        });
        let scale = math::scale(rate);
        let upper = interval(upper / scale, 0.01);
        let lower = interval(lower.powf(4.0) / scale, 0.0001);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            // Both curves sample the original signal, at different intervals.
            let middle = self.mid.sample::<false>(input, upper, 1.0);
            let low = self.bass.sample::<false>(input, lower, 1.0);
            let frame = std::array::from_fn(|i| {
                low[i] * bass + (middle[i] - low[i]) * mid + (input[i] - middle[i]) * treble
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
