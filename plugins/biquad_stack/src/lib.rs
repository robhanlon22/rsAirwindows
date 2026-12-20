//! BiquadStack · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::parametric::{self, Band, Tuning},
    noise,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 3, airwindows_dsp::resample::Unity, 96000>,
        3,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    band: Band,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    const GROUP_TICKS: bool = true;

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, drive, resonance] = params.map(f64::from);
        let cutoff = (frequency.powf(4.0) * 19980.0 + 20.0) / sample_rate;
        let settings = Tuning::new(cutoff, drive, resonance);
        self.band.retune(&settings);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let band = self.band.process_bounded::<16>(input, &settings);
            let output = parametric::mix(input, band, 1.0);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
