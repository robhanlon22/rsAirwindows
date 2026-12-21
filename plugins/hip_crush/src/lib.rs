//! HipCrush · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::crush, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Wet<State, 10, 9, 96000>, 10>,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    bands: crush::Bank<3>,
    noise: noise::Stereo,
}
impl Kernel<10> for State {
    const GROUP_TICKS: bool = true;

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[hf, hi, hc, mf, mid, mc, lf, lo, lc, wet] = params;
        let wet = f64::from(wet);
        let band = |freq: f32, level: f32, amount: f32, span: f64, base: f64, min: f64| {
            let frequency = (f64::from(freq).powf(3.0) * span + base) / sample_rate;
            [frequency.max(min), f64::from(level), f64::from(amount)]
        };
        self.bands.tune([
            band(hf, hi, hc, 16000.0, 1000.0, 0.0001),
            band(mf, mid, mc, 7000.0, 300.0, 0.0001),
            band(lf, lo, lc, 3000.0, 20.0, 1e-5),
        ]);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let crushed = self.bands.process(dry, [*l, *r]);
            let frame = std::array::from_fn(|i| dry[i] * (1.0 - wet) + crushed[i] * wet);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
