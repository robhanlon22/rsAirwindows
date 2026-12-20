//! SmoothEQ3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, noise, ramp};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3>, metadata::METADATA);

use airwindows_dsp::filters::crossover::{MovingCrossovers, OnePole, Tuning, cubic_gain, pole};

type State = ramp::Batched<Equalizer>;

#[derive(Default)]
struct Equalizer {
    crossover: MovingCrossovers<2, 1>,
    finish: OnePole<2>,
    noise: noise::Stereo,
}
impl ramp::Segments<3> for Equalizer {
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 3>>,
    ) {
        let frequencies = [4000., 200.];
        let poles = frequencies.map(|f| pole(f, rate));
        let tuning = [Tuning::new(frequencies.map(|f| f / rate), [1.0; 2])];
        let [crossover] = self.crossover.retune(&tuning);
        for (params, left, right) in segments {
            let [treble, mid, bass] = params.map(cubic_gain);
            let levels = [treble, mid];
            for (l, r) in left.iter_mut().zip(right) {
                let input = self.noise.input(*l, *r);
                let bands = crossover.split(input, &tuning[0]).mix(levels, bass);
                let frame = self.finish.split(bands, poles).mix(levels, bass);
                [*l, *r] = self.noise.output(frame, precision);
            }
        }
    }
}

#[test]
fn rate_changes_let_an_impulse_die_away() {
    use airwindows_validation::checks::assert_rate_decay;
    let controls = [0., 1., 0.];
    // Excite the 4 kHz and 200 Hz crossovers separately.
    for (low, high) in [(2, 11), (50, 211)] {
        assert_rate_decay::<State, _>(&controls, [(44_100, low), (192_000, high)], 1e-6);
    }
}
