//! ChimeyGuitar · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bezi, guitar, math, noise, ramp};

airwindows_dsp::plugin!(
    stereo,
    ramp::Retraced<guitar::Voiced<State>, 10, 0b0100000000>,
    metadata::METADATA
);

struct Settings {
    gains: [f64; 10],
    depth: f64,
    rate: f64,
    frequency: f64,
    output: f64,
}

#[derive(Debug, Default)]
struct State {
    bands: ramp::Levels<10>,
    level: ramp::Level,
    selection: airwindows_dsp::stages::Selection<20>,
    eq: guitar::Stack<9>,
    phase: bezi::Phase,
    detectors: [[bezi::Points; 2]; 9],
    speakers: [guitar::Speaker; 2],
    noise: noise::Stereo,
}

const INITIAL_SPEED: f64 = 0.0002;

impl State {
    fn compress(&mut self, frame: [f64; 2], step: f64, settings: &Settings) -> [f64; 2] {
        // Each band detector follows every stage on its channel. Carry
        // the total across stages and start over on each new frame.
        let gains = self.bands.follow(settings.gains, settings.rate);
        let output = self.level.follow(settings.output, settings.rate);
        let mut levels = [0.0; 2];
        let frame = self.selection.process_fractional_mapped(
            settings.depth,
            settings.rate,
            frame,
            |stage, frame, weight| {
                // The 18 integrations share one step at this stage.
                // Preserve the running level separately on each side.
                let tick = self.phase.advance(step * weight);
                self.eq.shape(
                    stage,
                    frame,
                    &gains,
                    settings.frequency,
                    0.618033988749894,
                    |ch, band, partial| {
                        levels[ch] += self.detectors[band][ch].track(partial.abs(), tick);
                        partial * (1.0 - (levels[ch] * 0.01).min(1.0))
                    },
                )
            },
            |_, frame| frame.map(f64::sin),
        );
        std::array::from_fn(|ch| self.speakers[ch].process(frame[ch]) * output)
    }
}
impl Kernel<10> for State {
    fn reset(&mut self) {
        self.bands = Default::default();
        self.level = Default::default();
        self.selection = Default::default();
        self.eq.clear();
        self.speakers = Default::default();
        self.detectors = Default::default();
        self.phase = Default::default();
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
        let settings = Settings {
            gains: guitar::voicing(params),
            rate,
            depth: airwindows_dsp::stages::floor_depth(f64::from(params[0]).powf(2.0) * 20.0),
            frequency: 0.9 / scale,
            output: f64::from(params[9]),
        };
        let step = ((f64::from(params[8]).powf(4.0) * 0.5 + INITIAL_SPEED) / scale).min(1.0);
        let quiet = self
            .eq
            .prepare(settings.depth.ceil() as usize, left, right, |stage| {
                // The stages share one detector per band. Retire those
                // detectors only after the entire stack has been idle.
                if stage == 0 {
                    self.detectors = Default::default();
                    self.phase = Default::default();
                }
            });
        let high = f64::from(params[6]);
        let low = f64::from(params[7]).powf(4.);
        for (speaker, silent) in self.speakers.iter_mut().zip(quiet) {
            speaker.prepare_at(low, high, left.len(), silent, rate);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let output = self.compress(input, step, &settings);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
