//! BrightAmbience3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    biquad::TransposedState,
    filters::{Bandpass, Coefficients},
    math, noise, ramp,
    resample::WetClock,
    reverb::ambience::{self, Cluster, Delay},
    stages::SilentFrames,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    delay: Delay<f64>,
    feedback: [f64; 2],
    filters: [TransposedState; 2],
    quiet: [SilentFrames; 2],
    clock: WetClock,
    fade: ramp::Crossfade<Reflections>,
    feedback_level: ramp::Control,
    mix: ramp::Control,
    noise: noise::Stereo,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Reflections {
    cluster: Cluster,
    normalizer: f64,
}

impl Reflections {
    fn new(start: f32, length: f32) -> Self {
        // Only the Start multiplication rounds to Float32.
        let start = (start * 400.0) as usize + 88;
        let length = (f64::from(length).powf(2.0) * 487.0) as usize + 1;
        let cluster = Cluster::new(start, length);
        let count = cluster.count() as f64;
        Self {
            cluster,
            normalizer: count.cbrt(),
        }
    }
}

impl State {
    fn reflect(&mut self, dry: [f64; 2], settings: Reflections, target: f64) {
        let (a, b, fraction) = self.fade.advance(settings, WetClock::BASE);
        let amount = self.feedback_level.at_rate(target, WetClock::BASE);
        let input = [dry[0] + self.feedback[1], dry[1] + self.feedback[0]];
        let echoes = ambience::reflect(
            &mut self.delay,
            input,
            &mut self.clock,
            [(a.cluster, a.normalizer), (b.cluster, b.normalizer)],
            fraction,
        );
        // The filter runs once per cluster update, even at high host rates.
        let count =
            a.cluster.count() as f64 * (1. - fraction) + b.cluster.count() as f64 * fraction;
        let resonance = (count * 0.037 * amount).powf(2.0) + 0.01;
        let tuning = Coefficients::tune::<Bandpass>(1000.0 / WetClock::BASE, resonance);
        self.feedback = std::array::from_fn(|ch| {
            // A closed feedback filter can outlive the entire cluster.
            // Count silent echoes at the filter's rate, not input frames.
            // Keep both the early reflections and any active drone.
            let quiet = amount == 0. && echoes[ch].abs() < noise::DENORMAL_THRESHOLD;
            if self.quiet[ch].advance_while(quiet) > 0 {
                self.filters[ch] = TransposedState::default();
                return 0.;
            }
            let band = self.filters[ch].feedback_bandpass(echoes[ch], tuning);
            noise::flush_tiny(band.sin() * amount)
        });
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.delay.reset();
        self.feedback = [0.; 2];
        self.filters = Default::default();
        self.quiet = Default::default();
        self.clock = WetClock::default();
        self.fade = ramp::Crossfade::default();
        self.feedback_level = ramp::Control::default();
        self.mix = ramp::Control::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[start, length, feedback, mix] = params;
        let settings = Reflections::new(start, length);
        let target = f64::from(feedback) * 0.25;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(input) = self
                .clock
                .input([*l, *r].map(noise::flush_tiny), sample_rate)
            {
                self.reflect(input, settings, target);
            }
            let wet = self.mix.at_rate(f64::from(mix), sample_rate);
            let mixed = math::mix(dry, self.clock.aligned(), wet);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DESCRIPTOR;
    use std::f64::consts::TAU;

    fn amplitude(samples: &[f64], frequency: f64, rate: f64) -> f64 {
        let mut real = 0.;
        let mut imaginary = 0.;
        for (i, sample) in samples.iter().enumerate() {
            let (sin, cos) = (TAU * frequency * i as f64 / rate).sin_cos();
            real += sample * cos;
            imaginary += sample * sin;
        }
        2. * real.hypot(imaginary) / samples.len() as f64
    }

    #[test]
    fn reconstruction_suppresses_images_at_both_old_and_fractional_clock_rates() {
        for rate in [132_300, 144_000] {
            for single in [false, true] {
                let mut effect = (DESCRIPTOR.create)();
                // Start at the last tap with no feedback. One second lets
                // both echoes arrive, then 10 ms spans whole cycles of
                // the tone and of each image at these two sample rates.
                let hz = rate as f64;
                let mut left: Vec<_> = (0..rate + rate / 100)
                    .map(|i| 0.5 * (TAU * 1_000. * i as f64 / hz).sin())
                    .collect();
                let mut right = left.clone();
                let controls = [1., 0., 0., 1.];
                for (l, r) in left.chunks_mut(127).zip(right.chunks_mut(127)) {
                    if single {
                        effect.process_f32(hz, &controls, l, r);
                    } else {
                        effect.process(hz, &controls, l, r);
                    }
                }
                for tail in [&left[rate..], &right[rate..]] {
                    let tone = amplitude(tail, 1_000., hz);
                    assert!((0.49..0.51).contains(&tone));
                    for image in [hz / 3. - 1_000., hz / 3. + 1_000., 43_100., 45_100.] {
                        let relative = amplitude(tail, image, hz) / tone;
                        assert!(relative < 0.0003, "{rate} Hz, {image} Hz image {relative}");
                    }
                }
            }
        }
    }

    #[test]
    fn reopening_feedback_does_not_restore_a_decayed_impulse() {
        use super::{Kernel, Precision, State};
        let mut state = State::default();
        for (rate, start, next, length, impulse_index) in [
            (44100, 0.006, 0.006, 0.326, 0),
            (44100, 1., 0.006, 0.326, 0),
            (192000, 0.03125, 0.03125, 0.185, 3),
        ] {
            state.reset();
            let mut l = vec![0.; rate];
            l[impulse_index] = 0.25;
            let mut r = vec![0.; l.len()];
            state.render(
                Precision::Double,
                rate as f64,
                &[start, length, 0., 1.],
                &mut l,
                &mut r,
            );
            assert!(l.iter().any(|x| x.abs() > 0.01));
            l.fill(0.);
            r.fill(0.);
            state.render(
                Precision::Double,
                rate as f64,
                &[next, length, 1., 1.],
                &mut l,
                &mut r,
            );
            assert!(l.into_iter().chain(r).all(|x| x == 0.));
        }
    }

    #[test]
    fn feedback_starts_with_a_clean_delay() {
        use super::{Kernel, Precision, State};
        let mut state = State::default();
        for _ in 0..16 {
            let mut l = [0.; 1024];
            let mut r = l;
            state.render(
                Precision::Double,
                44_100.,
                &[0.006, 0.326, 1., 1.],
                &mut l,
                &mut r,
            );
            assert!(l.iter().chain(&r).all(|&s| s == 0.));
            assert_eq!(state.feedback, [0.; 2]);
        }
    }
}
