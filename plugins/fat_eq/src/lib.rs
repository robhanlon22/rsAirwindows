//! FatEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Lookahead<State, 5, State>, 5>,
    metadata::METADATA
);

use airwindows_dsp::pear::{Pole, frequencies};
use std::f64::consts::{FRAC_PI_2, PI};

#[derive(Debug, Default)]
struct Channel {
    stages: [[Pole; 3]; 6],
    clip: clip::ClipOnly2,
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

// Keep the reference series and summation order for both transfer curves.
fn boost(input: f64) -> f64 {
    let x = (input * FRAC_PI_2).clamp(-FRAC_PI_2, FRAC_PI_2);
    let square = x * x;
    let mut power = x * square;
    let mut y = x - power / 6.0;
    power *= square;
    y += power / 120.0;
    power *= square;
    y -= power / 5040.0;
    power *= square;
    y += power / 362880.0;
    power *= square;
    y - power / 39916800.0
}

fn cut(input: f64) -> f64 {
    // Above unity the original uses |input| as the squared angle.
    // Stop at the first peak of 1 - cos(angle) so the fifth power
    // cannot grow through the six stages and poison their filter states.
    let square = (input * input.clamp(-1.0, 1.0)).min(PI * PI);
    let mut power = square;
    let mut y = power / 2.0;
    power *= square;
    y -= power / 24.0;
    power *= square;
    y += power / 720.0;
    power *= square;
    y -= power / 40320.0;
    power *= square;
    y += power / 3628800.0;
    if input < 0.0 { -y } else { y }
}

fn shape(sample: f64, level: f64) -> f64 {
    let shaped = if level > 1.0 {
        boost(sample)
    } else if level < 1.0 {
        cut(sample)
    } else {
        return sample;
    };
    let wet = (level - 1.0).abs();
    sample * (1.0 - wet) + shaped * wet
}

impl Channel {
    fn process(
        &mut self,
        mut input: f64,
        frequencies: [airwindows_dsp::pear::Tuning; 3],
        levels: [f64; 4],
        out: f64,
    ) -> f64 {
        for stage in &mut self.stages {
            let mut low = input;
            let mut sum = 0.0;
            for ((pole, freq), level) in stage.iter_mut().zip(frequencies).zip(levels) {
                let previous = low;
                low = freq.apply(pole, previous);
                sum += shape(previous - low, level);
            }
            input = sum + shape(low, levels[3]);
        }
        self.clip.process(input * out)
    }
}

// Keep the unboosted high band at native bandwidth. Overdrive and
// the interdependent crossover stages share the clipper's clock. Bound
// interpolation overshoot after restoring the delayed direct signal.
impl airwindows_dsp::resample::Direct<5> for State {
    fn direct(input: [f64; 2], params: &[f32; 5]) -> [f64; 2] {
        let gain = f64::from(params[4]) * (2. * f64::from(params[0])).min(1.);
        input.map(|x| x * gain)
    }
    fn finish(output: [f64; 2]) -> [f64; 2] {
        output.map(|x| x.clamp(-1., 1.))
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [bands @ .., out] = params.map(f64::from);
        let levels = bands.map(|x| {
            let level = 2.0 * x;
            if level < 1.0 { level.sqrt() } else { level }
        });
        let frequencies = frequencies(sample_rate, [0.85, 4.1, 7.1]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let frame = std::array::from_fn(|i| {
                self.channels[i].process(input[i], frequencies, levels, out)
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
