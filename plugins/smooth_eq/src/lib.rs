//! SmoothEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<State, 5, 0b11111, airwindows_dsp::ramp::Reversible<0b111>>,
    metadata::METADATA
);

use airwindows_dsp::filters::crossover::{MovingCrossovers, Tuning};

#[derive(Default)]
struct State {
    stages: MovingCrossovers<2>,
    noise: noise::Stereo,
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
        let [treble, mid, bass, high, low] = params.map(f64::from);
        let levels = [treble * 2.0, mid * 2.0];
        let bass = bass * 2.0;
        let scale = 0.25 / math::scale(rate);
        // Freeze the lower endpoint too. A normalized minimum moves
        // this crossover from 11 to 48 Hz as the host clock changes.
        let minimum = 11.025 / rate;
        let crossovers = [high.powf(2.0) * scale, low.powf(4.0) * scale];
        let tuning = [
            (1.9047076123, 1.02331395383),
            (1.68916826762, 0.611194546878),
            (1.60391912877, 0.510317824749),
        ]
        .map(|(ratio, q)| {
            Tuning::new(
                crossovers.map(|f| (f * ratio).clamp(minimum, 0.4999)),
                [q; 2],
            )
        });
        let stages = self.stages.retune(&tuning);
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.high_gain_input(*l, *r);
            for (stage, coefficients) in stages.iter_mut().zip(&tuning) {
                frame = stage.split_bounded(frame, coefficients).mix(levels, bass);
            }

            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn alternating_cutoffs_do_not_reinforce_the_tail() {
    let mut eq = State::default();
    for block in 0..80 {
        let controls = std::array::from_fn(|i| ((block + i) % 2) as f32);
        let mut left = [if block < 16 { 0.125 } else { 0. }; 1024];
        let mut right = left.map(|x| -x);
        eq.render(
            Precision::Double,
            192_000.,
            &controls,
            &mut left,
            &mut right,
        );
        if block >= 64 {
            assert!(
                left.iter().chain(&right).all(|x| x.abs() < 1e-5),
                "block {block}"
            );
        }
    }
}
