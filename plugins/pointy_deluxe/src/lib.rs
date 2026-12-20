//! PointyDeluxe · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, guitar, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Lookahead<State, 10, ()>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    bands: airwindows_dsp::ramp::Controls<13>,
    levels: airwindows_dsp::ramp::Controls<2>,
    selection: airwindows_dsp::stages::Selection<16>,
    eq: guitar::Stack<12, 16>,
    clip: [clip::ClipOnly2; 2],
    noise: noise::Stereo,
}

// PointyDeluxe limits the cubic term itself before subtraction.
fn saturate(sample: f64) -> f64 {
    let curvature = sample.abs() * 0.654;
    sample - (sample * curvature * curvature).clamp(-1.0, 1.0)
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.bands = Default::default();
        self.levels = Default::default();
        self.selection = Default::default();
        self.eq.clear();
        self.clip = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let guitar::Deluxe { gains, drive, pad } = guitar::Deluxe::from_bands(params);
        let depth = airwindows_dsp::stages::floor_depth(drive * 11.0);
        let poles = depth.ceil() as usize;
        let frequency = 0.92 / scale + scale * 0.01;
        let tuning = 0.618 + scale * 0.0055;
        self.eq.prepare(poles, left, right, |_| {});
        for (l, r) in left.iter_mut().zip(right) {
            let gains = self.bands.follow(gains, rate);
            let [drive, pad] = self.levels.follow([drive, pad], rate);
            let frame = self.noise.high_gain_input(*l, *r);
            let frame = self
                .selection
                .process_fractional(depth, rate, frame, |stage, frame, _| {
                    let frame = self.eq.equalize(stage, frame, &gains, frequency, tuning);
                    frame.map(|x| saturate(x * drive))
                });
            let output = std::array::from_fn(|ch| self.clip[ch].process(frame[ch] * pad));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
