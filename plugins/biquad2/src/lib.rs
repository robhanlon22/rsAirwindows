//! Biquad2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::{classic::Mode, limits::Direct},
    math, noise, vinyl,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Output,5,2,airwindows_dsp::ramp::Reversible<2>>, metadata::METADATA);

// The moving average spans up to ten *design* samples. Keep the
// filter and its parameter chases on that grid. Unlike a linear Wet
// blend, the bipolar mix has memory, starting at +1 even on dry presets.
struct Output {
    state: airwindows_dsp::filters::menu::Crossfade<State>,
    clock: airwindows_dsp::resample::Parallel<[f32; 5]>,
    wet: f64,
}

impl Default for Output {
    fn default() -> Self {
        Self {
            state: Default::default(),
            clock: Default::default(),
            wet: 1.,
        }
    }
}

impl airwindows_dsp::filters::menu::Select for State {
    const MODES: airwindows_dsp::Menu = airwindows_dsp::biquad::FILTER_TYPES;
}

impl Kernel<5> for Output {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            state: Default::default(),

            clock: airwindows_dsp::resample::Parallel::prepared(c),
            wet: 1.,
        }
    }
    fn reset(&mut self) {
        self.state.reset();
        self.clock.reset();
        self.wet = 1.;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if rate == 44_100. {
            self.state.render(precision, rate, params, left, right);
            return;
        }
        self.clock.start_at_zero(rate);
        let target = f64::from(params[4]) * 2. - 1.;
        // Same 1000:1 one-pole chase, evaluated in continuous time for
        // the host-bandwidth dry contribution.
        let decay = (1000.0_f64 / 1001.).powf(44_100. / rate);
        for (l, r) in left.iter_mut().zip(right) {
            let raw = [*l, *r];
            self.wet = noise::flush_tiny(target + (self.wet - target) * decay);
            let dry = raw.map(|x| x * (1. - self.wet.abs()));
            if let Some(([a, b], controls)) = self.clock.capture(raw, dry, *params) {
                let (mut x, mut y) = ([a], [b]);
                self.state
                    .render(Precision::Double, 44_100., &controls, &mut x, &mut y);
                let direct = 1. - self.state.primary().controls.wet.abs();
                self.clock.push([x[0] - a * direct, y[0] - b * direct]);
            }
            let ([a, b], [dl, dr]) = self.clock.frame();
            [*l, *r] = [a + dl, b + dr];
        }
    }
}

#[derive(Clone)]
struct Controls {
    frequency: f64,
    resonance: f64,
    output: f64,
    wet: f64,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            frequency: 0.0015,
            resonance: 0.001,
            output: 1.0,
            wet: 1.0,
        }
    }
}

impl Controls {
    fn approach(&mut self, target: &Self, scale: f64) {
        let speed = if self.frequency < target.frequency {
            500000.0
        } else {
            50000.0
        };
        let slow = speed / self.resonance * scale;
        self.frequency = (self.frequency * slow + target.frequency) / (slow + 1.0);
        let fast = 1000.0 * scale;
        let chase = |current: f64, next: f64| (current * fast + next) / (fast + 1.0);
        self.resonance = chase(self.resonance, target.resonance);
        // Both gains can decay to zero. Stop before multiplication
        // by a quiet sample can leave a persistent subnormal result.
        let gain = |current: f64, next: f64| {
            if next == 0.0 && current.abs() < 1e-100 {
                0.0
            } else {
                chase(current, next)
            }
        };
        self.output = gain(self.output, target.output);
        self.wet = gain(self.wet, target.wet);
    }
}

#[derive(Default, Clone)]
struct State {
    controls: Controls,
    filter: Direct,
    mode: Option<Mode>,
    initial_cutoff: Option<f64>,
    history: [[f64; 2]; 10],
    noise: noise::Stereo,
}

impl State {
    fn smooth(&mut self, filtered: [f64; 2], weights: &[f64; 10]) -> [f64; 2] {
        // A later mode change still needs the preceding nine frames.
        self.history.copy_within(..9, 1);
        let input = filtered.map(|sample| sample.clamp(-1.0, 1.0));
        self.history[0] = input;
        if weights[0] == 1.0 {
            return input;
        }
        let mut output = input.map(|x| x * weights[0]);
        for ([l, r], weight) in self.history[1..].iter().zip(&weights[1..]) {
            output[0] += l * weight;
            output[1] += r * weight;
        }
        output.map(|sample| sample.clamp(-1.0, 1.0))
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
        if left.is_empty() {
            return;
        }
        let &[mode, frequency, q, output, mix] = params;
        let scale = math::scale(sample_rate);
        let mode = Mode::from_control(mode);
        let amount = f64::from(frequency * frequency);
        let resonance = (f64::from(q * q) * 49.99 + 0.01).max(1.0);
        let target = Controls {
            frequency: (amount * 0.39 / scale).max(0.0015 / scale),
            resonance,
            output: if matches!(mode, Mode::Lowpass | Mode::Highpass) {
                f64::from(output) / resonance.sqrt()
            } else {
                f64::from(output)
            },
            wet: f64::from(mix) * 2.0 - 1.0,
        };
        let length = if matches!(mode, Mode::Lowpass | Mode::Bandpass) {
            1.0
        } else {
            ((1.0 - amount) * 10.0).max(1.0)
        };
        let weights = vinyl::weights(length);
        let warp = |f: f64| (std::f64::consts::PI * f).tan();
        let mut g = warp(self.controls.frequency);
        let mut tuning = mode.coefficients(g, self.controls.resonance);
        if let Some(previous) = self.mode.replace(mode) {
            if previous != mode {
                let old = previous.coefficients(g, self.controls.resonance);
                self.filter.change_response(old, tuning);
            }
            if self.initial_cutoff != Some(target.frequency) {
                self.initial_cutoff = None;
            }
        } else {
            // Even a fixed cutoff can glide down from the initial tuning
            // at high sample rates. Preserve that glide until the first
            // edit. Only compare targets, never the rounded glide itself.
            self.initial_cutoff = Some(target.frequency);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let old_frequency = self.controls.frequency;
            let old_resonance = self.controls.resonance;
            self.controls.approach(&target, scale);
            // Normalization depends on both K and Q. Reusing the old
            // denominator after Q settles can put the poles outside the unit circle.
            if self.controls.frequency != old_frequency || self.controls.resonance != old_resonance
            {
                let next = warp(self.controls.frequency);
                if self.initial_cutoff.is_none() {
                    self.filter.follow_cutoff(g, next);
                }
                g = next;
                tuning = mode.coefficients(g, self.controls.resonance);
            }
            let filtered = self.filter.filter(dry.map(f64::sin), tuning);
            let averaged = self.smooth(filtered, &weights);
            let frame = std::array::from_fn(|ch| {
                let level = averaged[ch].asin().clamp(-1.0, 1.0) * self.controls.output;
                if self.controls.wet < 1.0 {
                    level * self.controls.wet + dry[ch] * (1.0 - self.controls.wet.abs())
                } else {
                    level
                }
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Controls, DESCRIPTOR, Kernel, Precision, State};

    #[test]
    fn swept_resonance_cannot_ring_up_from_silence() {
        let mut state = State::default();
        for i in 0..2048 {
            for (frequency, n) in [(1., 7), (0., 137)] {
                let mut left = [0.; 137];
                let mut right = left;
                if i == 0 && n == 7 {
                    left[0] = 0.125;
                }
                state.render(
                    Precision::Double,
                    44_100.,
                    &[0.6, frequency, 1., 1., 1.],
                    &mut left[..n],
                    &mut right[..n],
                );
                assert!(right[..n].iter().all(|x| x.abs() < 1e-6));
                if i >= 512 {
                    assert!(left[..n].iter().all(|x| x.abs() < 1e-6));
                }
            }
        }
    }

    #[test]
    fn a_type_change_preserves_the_tail_without_exciting_the_new_response() {
        for mode in [0., 0.3, 0.625, 1.] {
            let mut state = State::default();
            for block in 0..160 {
                let mut input = [0.; 1000];
                if block == 159 {
                    input[999] = 0.125;
                }
                state.render(
                    Precision::Double,
                    192_000.,
                    &[mode, 0., 1., 1., 1.],
                    &mut input,
                    &mut [0.; 1000],
                );
            }
            let mut tail = vec![0.; 8192];
            let next = if mode == 1. { 0.625 } else { 1. };
            state.render(
                Precision::Double,
                192_000.,
                &[next, 0., 1., 1., 1.],
                &mut tail,
                &mut vec![0.; 8192],
            );
            assert!(tail.iter().all(|s| s.abs() < 0.025), "{mode}");
            assert!(tail[32..].iter().any(|s| s.abs() > 1e-7), "{mode}");
        }
    }

    #[test]
    fn rounding_in_a_steady_cutoff_cannot_arm_or_disarm_a_glide() {
        // The chase can round just below its target at frame 10
        // and back up on frame 11. A block boundary there is no edit.
        let render = |split| {
            let mut state = State::default();
            let mut l = vec![0.125; 4096];
            let mut r = vec![0.; 4096];
            let params = [1., 0., 1., 1., 1.];
            for indices in [0..split, split..11] {
                state.render(
                    Precision::Double,
                    44_100.,
                    &params,
                    &mut l[indices.clone()],
                    &mut r[indices],
                );
            }
            state.render(
                Precision::Double,
                192_000.,
                &params,
                &mut l[11..],
                &mut r[11..],
            );
            l
        };
        assert_eq!(render(10), render(11));
    }

    #[test]
    fn muted_gains_stop_decaying_before_they_go_subnormal() {
        let mut controls = Controls::default();
        let muted = Controls {
            output: 0.,
            wet: 0.,
            ..Controls::default()
        };
        for _ in 0..800_000 {
            controls.approach(&muted, 1.);
        }
        assert_eq!((controls.output, controls.wet), (0., 0.));
        controls.approach(&Controls::default(), 1.);
        assert_eq!((controls.output, controls.wet), (1. / 1001., 1. / 1001.));
    }

    #[test]
    fn full_cutoff_retains_one_tap_for_highpass_and_notch() {
        for mode in [0.3, 1.] {
            let mut state = State::default();
            let mut left = [0.125];
            state.render(
                Precision::Double,
                44_100.,
                &[mode, 1., 1., 1., 1.],
                &mut left,
                &mut [0.],
            );
            assert!(left[0] > 0.01);
        }
    }

    #[test]
    fn rising_cutoff_with_settled_resonance_cannot_poison_feedback() {
        for single in [false, true] {
            let mut processor = (DESCRIPTOR.create)();
            let mut run = |frequency, level: f64, len| {
                let params = [0.25, frequency, 1.0, 1.0, 1.0];
                let mut left = vec![level; len];
                let mut right = vec![-level; len];
                if single {
                    processor.process_f32(44_100.0, &params, &mut left, &mut right);
                } else {
                    processor.process(44_100.0, &params, &mut left, &mut right);
                }
                let mut peak = 0.0_f64;
                for (frame, (l, r)) in left.iter().zip(&right).enumerate() {
                    assert!(
                        l.is_finite() && r.is_finite(),
                        "single={single} frame={frame}: {l}, {r}"
                    );
                    peak = peak.max(l.abs()).max(r.abs());
                }
                peak
            };
            // Wait until Q rounds to the same value on every sample. A
            // long block then lets cutoff move far from its initial value.
            for _ in 0..64 {
                run(0.0, 0.03, 1024);
            }
            run(1.0, 0.125, 8192);
            run(1.0, 0.0, 8192);
            let tail = run(1.0, 0.0, 1024);
            assert!(tail < 1.0e-5, "single={single} tail={tail}");
        }
    }
}
