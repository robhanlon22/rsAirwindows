//! SmoothEQ2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 8, State, 96000>,
        8,
        0xff,
        airwindows_dsp::ramp::Reversible<0b1111>,
    >,
    metadata::METADATA
);

use airwindows_dsp::filters::crossover::{MovingCrossovers, OnePole, Tuning, cubic_gain, pole};

#[derive(Default)]
struct State {
    stages: MovingCrossovers<3>,
    finish: OnePole<3>,
    noise: noise::Stereo,
}
impl airwindows_dsp::resample::Direct<8> for State {
    fn direct(input: [f64; 2], params: &[f32; 8]) -> [f64; 2] {
        let gain = cubic_gain(params[0]).powi(4);
        input.map(|x| x * gain)
    }
}

impl Kernel<8> for State {
    const GROUP_TICKS: bool = true;

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[treble, high_mid, low_mid, bass, a, b, c, d] = params;
        let levels = [treble, high_mid, low_mid].map(cubic_gain);
        let bass = cubic_gain(bass);
        let [a, b, c, d] = [a, b, c, d].map(|x| f64::from(x) - 0.5);
        let high = 0.75 + (a + a + a + b) * 0.125;
        let low = 0.25 + (c + d + d + d) * 0.125;
        let mid = high * 0.5 + low * 0.5 + (b + c) * 0.125;
        let hz = [high, mid, low].map(|f| f.powf(3.0) * 20000.0);
        let poles = hz.map(|f| pole(f, rate));
        let widths = [b - a, c - b, d - c].map(|diff| (1.0 + diff).clamp(0.125, 4.0));
        let tuning = Tuning::passes(
            hz.map(|f| (f.max(24.) / rate).min(0.4999)),
            [2.2469796, 0.80193774, 0.55495813].map(|q| widths.map(|w| q * w)),
        );
        let stages = self.stages.retune(&tuning);
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.high_gain_input(*l, *r);
            for (stage, coefficients) in stages.iter_mut().zip(&tuning) {
                frame = stage.split_bounded(frame, coefficients).mix(levels, bass);
            }
            frame = self.finish.split(frame, poles).mix(levels, bass);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn closing_the_bass_crossover_releases_the_dc_offset() {
    for low in [0., 0.015] {
        let mut eq = airwindows_dsp::resample::Calibrated::<State, 8, State, 96000>::default();
        let mut channels = [[0.125; 1024], [-0.125; 1024]];
        let [left, right] = &mut channels;
        let mut controls = [0.5, 0.5, 0.5, 1., 0.5, 0.5, 0.5, 0.5];
        eq.render(Precision::Single, 192_000., &controls, left, right);
        controls[6..].fill(low);
        // Keep the original observation window of 32,768 design
        // samples. The minimum corner is 24 Hz at every host rate.
        for _ in 0..64 {
            left.fill(0.);
            right.fill(0.);
            eq.render(Precision::Single, 192_000., &controls, left, right);
        }
        assert!(
            left.iter().chain(right.iter()).all(|x| x.abs() < 1e-5),
            "low {low}"
        );
    }
}
