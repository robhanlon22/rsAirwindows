//! PunchyGuitar · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, console::purest, guitar, math, noise};

airwindows_dsp::plugin!(stereo, guitar::Gated<State>, metadata::METADATA);

#[derive(Default)]
struct State {
    bands: airwindows_dsp::ramp::Controls<10>,
    levels: airwindows_dsp::ramp::Controls<2>,
    selection: airwindows_dsp::stages::Selection<16>,
    noise: noise::Stereo,
    eq: guitar::Stack<9, 16>,
    speaker: [guitar::Speaker; 2],
    gate: [guitar::Gate; 2],
    stages: [[purest::Compensation; 16]; 2],
}

impl guitar::GatedVoice for State {
    fn reset(&mut self) {
        self.bands = Default::default();
        self.levels = Default::default();
        self.selection = Default::default();
        self.eq.clear();
        self.noise = Default::default();
        self.speaker = Default::default();
        self.gate = Default::default();
        self.stages = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
        detector: Option<[f64; 2]>,
    ) {
        let rate = 44100.;
        let scale = math::scale(rate);
        let gains = guitar::voicing(params);
        let high = f64::from(params[6]);
        let low = f64::from(params[7]).powf(4.);
        let trim = f64::from(params[9]);
        let drive = f64::from(params[0]) + 0.618033988749894;
        let depth = airwindows_dsp::stages::floor_depth(drive * 10.0);
        let poles = depth.ceil() as usize;
        let threshold = f64::from(params[8]).powf(3.0) / 3.0 + 0.00018;
        let frequency = 0.9 / scale;
        let tuning = 0.618033988749894;
        let quiet = self.eq.prepare(poles, left, right, |stage| {
            for channel in &mut self.stages {
                channel[stage] = Default::default();
            }
        });
        for (speaker, silent) in self.speaker.iter_mut().zip(quiet) {
            speaker.prepare_at(low, high, left.len(), silent, rate);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let gains = self.bands.follow(gains, rate);
            let [drive, trim] = self.levels.follow([drive, trim], rate);
            let frame = self.noise.high_gain_input(*l, *r);
            for (gate, x) in self.gate.iter_mut().zip(detector.unwrap_or(frame)) {
                gate.track(x, threshold);
            }
            let frame = self
                .selection
                .process_fractional(depth, rate, frame, |stage, frame, _| {
                    let mut frame = self.eq.equalize(stage, frame, &gains, frequency, tuning);
                    for (ch, x) in frame.iter_mut().enumerate() {
                        let driven = *x * drive;
                        *x = self.stages[ch][stage].apply(driven, purest::channel(driven));
                    }
                    frame
                });
            let output = std::array::from_fn(|ch| {
                let sample = self.gate[ch].apply(frame[ch]);
                self.speaker[ch].process(sample) * trim
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
