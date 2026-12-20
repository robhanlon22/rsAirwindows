//! Parametric · Airwindows (MIT)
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
        airwindows_dsp::resample::Calibrated<State, 10, airwindows_dsp::resample::Unity, 96000>,
        10,
    >,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    bands: [Band; 3],
    noise: noise::Stereo,
}

impl Kernel<10> for State {
    const GROUP_TICKS: bool = true;

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [high, treble, hq, mid, high_mid, mq, low, low_mid, lq, wet] = params.map(f64::from);
        let [a, b, c] = &mut self.bands;
        let treble = Tuning::new(
            ((high.powf(3.0) * 14500.0 + 1500.0) / rate).max(0.0001),
            treble,
            hq,
        );
        let upper = Tuning::new(
            ((mid.powf(3.0) * 6400.0 + 600.0) / rate).max(0.0001),
            high_mid,
            mq,
        );
        let lower = Tuning::new(
            ((low.powf(3.0) * 2200.0 + 20.0) / rate).max(0.00001),
            low_mid,
            lq,
        );
        a.retune(&treble);
        b.retune(&upper);
        c.retune(&lower);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let high = a.process(input, &treble);
            let mid = b.process(input, &upper);
            let low = c.process(input, &lower);
            a.bound::<16>();
            b.bound::<16>();
            c.bound::<16>();
            let bands = std::array::from_fn(|i| high[i] + mid[i] + low[i]);
            let frame = parametric::mix(input, bands, wet);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
