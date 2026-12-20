//! MackEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Wet<State, 5, 4, 44100>, 5>,
    metadata::METADATA
);

use airwindows_dsp::console::{Lowpass, mackity::Input, mackity_saturate};

#[derive(Debug, Default)]
struct State {
    input: Input,
    eq: [Crossover; 2],
    pre: Lowpass,
    post: Lowpass,
    noise: noise::Stereo,
}

#[derive(Debug, Default)]
struct Crossover {
    low: f64,
    bass_return: f64,
    mid: f64,
    high_return: f64,
}

#[derive(Debug)]
struct Shelf {
    cutoff: f64,
    drive: f64,
    output: f64,
}

impl Shelf {
    fn new(cutoff: f64, level: f32) -> Self {
        Self {
            cutoff,
            drive: f64::from(level).powf(2.0) * 4.0,
            output: f64::from(level.sqrt()),
        }
    }
}

fn lowpass(memory: &mut f64, input: f64, amount: f64) -> f64 {
    if memory.abs() < 1.18e-37 {
        *memory = 0.0;
    }
    *memory = *memory * (1.0 - amount) + input * amount;
    *memory
}

impl Crossover {
    fn equalize(&mut self, input: f64, bass: &Shelf, treble: &Shelf) -> f64 {
        let low = lowpass(&mut self.low, input, bass.cutoff);
        let upper = input - low;
        let mid = lowpass(&mut self.mid, upper, treble.cutoff);
        // The low band is driven before its second filter. The high band
        // is driven after both high-pass stages.
        let driven = mackity_saturate(low * bass.drive);
        let lows = lowpass(&mut self.bass_return, driven, bass.cutoff);
        let high = upper - mid;
        let highs = high - lowpass(&mut self.high_return, high, treble.cutoff);
        (lows * bass.output + mid + mackity_saturate(highs * treble.drive) * treble.output) * 4.0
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
        let [trim, hi, lo, pad, wet] = *params;
        let drive = self.input.tune(trim, rate);
        let scale = math::scale(rate);
        let bass = Shelf::new(0.159 / scale, lo);
        let treble = Shelf::new(0.236 / scale, hi);
        self.pre.tune(19160.0 / rate, 0.657027382751269);
        self.post.tune(19160.0 / rate, 1.076210852946577);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let signal = self.input.process(dry, &drive);
            let equalized =
                std::array::from_fn(|ch| self.eq[ch].equalize(signal[ch], &bass, &treble));
            let driven = self.pre.filter(equalized).map(mackity_saturate);
            let output = self.post.filter(driven).map(|x| x * f64::from(pad));
            [*l, *r] = self
                .noise
                .output(math::mix(dry, output, f64::from(wet)), precision);
        }
    }
}

#[test]
fn rate_changes_let_an_impulse_die_away() {
    use airwindows_validation::checks::assert_rate_decay;
    let controls = [0.1, 0.5, 0.5, 1., 1.];
    for low in [1, 2] {
        assert_rate_decay::<State, _>(&controls, [(44_100, low), (192_000, 1)], 0.001);
    }
}
