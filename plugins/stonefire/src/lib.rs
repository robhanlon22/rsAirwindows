//! Stonefire · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, air, noise, ramp, resample};

airwindows_dsp::plugin!(stereo,ramp::Continuous<State,4,0b111>,metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    air: [air::Timed; 2],
    timing: air::Timing,
    bass: air::Crossover,
    dry: airwindows_dsp::delay::History<[f64; 2], 256>,
    noise: noise::Stereo,
}
fn gain(level: f64, band: usize, air_exponent: f64) -> f64 {
    if level < 1.0 {
        1.0 - (1.0 - level).powf(2.0)
    } else if band == 0 {
        level.powf(air_exponent)
    } else {
        level * level
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.air = Default::default();
        self.timing = Default::default();
        self.bass = Default::default();
        self.dry.reset();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let tuning = air::Tuning::new(1.);
        let [air, fire, stone, range] = params.map(f64::from);
        let [treble, mid, bass] = std::array::from_fn(|i| gain([air, fire, stone][i] * 2., i, 4.));
        let range = 1. - range.powf(2.);
        self.bass.prepare(sample_rate);
        self.timing.prepare(sample_rate);
        let lag = resample::parallel_latency(sample_rate) as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let ground =
                std::array::from_fn(|i| self.air[i].ground(input[i], &tuning, &self.timing));
            let (low, ground) = self.bass.split(ground, range);
            self.dry.push(input);
            let dry = self.dry.at(lag);
            let frame = std::array::from_fn(|i| {
                air::mix(
                    dry[i],
                    ground[i],
                    treble,
                    low[i] * bass + (ground[i] - low[i]) * mid,
                )
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
