//! Acceleration2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, biquad::Stereo, delay::TapHistory, filters::Lowpass, math, noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// Two design periods separate consecutive slopes, so the full
// detector window spans four periods. Include cubic support at 192 kHz.
#[derive(Debug, Default)]
struct Detector(TapHistory<2, 1, 32>);

impl Detector {
    fn acceleration(&mut self, input: f64) -> f64 {
        self.0.push([input]);
        let mut taps = self.0.frames();
        let [previous] = taps.next().expect("two derivative taps");
        let [older] = taps.next().expect("two derivative taps");
        let recent = input - previous;
        let earlier = previous - older;
        (recent * recent.abs() - earlier * earlier.abs()).abs()
    }
}

#[derive(Debug, Default)]
struct State {
    spacing: f64,
    detectors: [Detector; 2],
    smoothing: Stereo,
    output: Stereo,
    noise: noise::Stereo,
}

impl State {
    #[expect(
        clippy::approx_constant,
        reason = "The original low-pass response uses a rounded resonance"
    )]
    fn prepare(&mut self, rate: f64, limit: f64) {
        let spacing = 2. * math::scale(rate);
        if spacing != self.spacing {
            for detector in &mut self.detectors {
                detector.0.reset();
                detector.0.prepare(spacing);
            }
        }
        self.spacing = spacing;
        // Limit moves the first cutoff even when the detector selects
        // the dry signal. Carry its ringing state before the next attack.
        let cutoff = 20000.0 * (1.0 - limit * 0.6180339887498949);
        self.smoothing.retune::<Lowpass>(cutoff / rate, 0.7071);
        self.output.retune::<Lowpass>(20000.0 / rate, 0.7071);
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [limit, wet] = params.map(f64::from);
        let intensity = limit.powf(3.0) * 32.0;
        let intensity = intensity * intensity;
        self.prepare(rate, limit);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let smooth = self.smoothing.frame(dry);
            let mixed = std::array::from_fn(|ch| {
                let acceleration = self.detectors[ch].acceleration(dry[ch]);
                let amount = (intensity * acceleration).min(1.0);
                dry[ch] * (1.0 - amount) + smooth[ch] * amount
            });
            let processed = self.output.frame(mixed);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rapid_limit_changes_keep_the_smoothing_filter_response_bounded() {
        for precision in [Precision::Single, Precision::Double] {
            let mut state = State::default();
            for cycle in 0..32 {
                let mut l = [1e-20; 3];
                if cycle == 0 {
                    l[0] = 0.125;
                }
                if cycle == 31 {
                    l[2] = 0.125;
                }
                let mut r = l.map(|x| -x);
                state.render(precision, 44100., &[0., 1.], &mut l[..2], &mut r[..2]);
                state.render(precision, 44100., &[1., 1.], &mut l[2..], &mut r[2..]);
                assert!(l.into_iter().chain(r).all(|x| x.abs() < 0.2));
                if cycle == 31 {
                    assert!(l[2] > 0.01 && r[2] < -0.01);
                }
            }
        }
    }

    #[test]
    fn a_shorter_detector_cannot_replay_the_distant_sample() {
        let mut state = State::default();
        let mut clean = State::default();
        for processor in [&mut state, &mut clean] {
            processor.prepare(192000., 1.);
        }
        state.detectors[0].acceleration(0.125);
        for _ in 0..7 {
            state.detectors[0].acceleration(0.);
        }
        for processor in [&mut state, &mut clean] {
            processor.prepare(44100., 1.);
            processor.prepare(192000., 1.);
        }
        assert_eq!(
            state.detectors[0].acceleration(0.001),
            clean.detectors[0].acceleration(0.001)
        );
    }

    #[test]
    fn moving_the_sample_rate_does_not_excite_the_output_filter() {
        airwindows_validation::checks::assert_rate_decay::<State, _>(
            &[0., 1.],
            [(44_100, 4), (192_000, 1)],
            1e-6,
        );
    }

    #[test]
    fn fast_limit_automation_keeps_the_smoothing_filter_finite() {
        let mut state = State::default();
        for cycle in 0..1024 {
            let mut l = [0.5, -0.5, 0.5, -0.5];
            let mut r = [-0.375, 0.375, -0.375, 0.375];
            state.render(
                Precision::Double,
                44100.0,
                &[1.0, 1.0],
                &mut l[..1],
                &mut r[..1],
            );
            state.render(
                Precision::Double,
                44100.0,
                &[0.0, 1.0],
                &mut l[1..],
                &mut r[1..],
            );
            assert!(
                l.into_iter().chain(r).all(f64::is_finite),
                "failed on cycle {cycle}"
            );
        }
    }
}
