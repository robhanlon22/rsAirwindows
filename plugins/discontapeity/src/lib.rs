//! Discontapeity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, math, noise, propagation::Discontinuity};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    band: airwindows_dsp::propagation::Band,
    controls: airwindows_dsp::ramp::Controls<2>,
    heads: [Discontinuity<256>; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        for head in &mut self.heads {
            head.reset();
        }
        self.controls = Default::default();
        self.band = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let more = f64::from(params[0]);
        let drive = airwindows_dsp::propagation::Drive::new(
            (more * 0.42).powf(3.0).max(1e-5),
            math::scale(sample_rate),
        );
        let gain = more * 1.4152481 + 1.2;
        for (l, r) in left.iter_mut().zip(right) {
            let [amount, gain] = self.controls.follow([drive.gain, gain], sample_rate);
            let mut drive = drive;
            drive.gain = amount;
            let dry = self.band.process(self.noise.input(*l, *r), drive);
            let output = std::array::from_fn(|i| {
                let delayed = self.heads[i].process_scaled(dry[i] * drive.gain, drive);
                clip::soft_saturate(delayed / drive.gain * gain) * 0.9239
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
