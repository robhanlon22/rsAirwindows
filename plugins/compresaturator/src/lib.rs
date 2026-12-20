//! Compresaturator · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, delay::History, math, noise};
use metadata::{MAX_EXPAND, expansion_samples};

type Smoothed = airwindows_dsp::ramp::Continuous<
    State,
    5,
    { u64::MAX },
    airwindows_dsp::ramp::AfterQuiet<0b10>,
>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    channels: [Window; 2],
    // Expansion decisions consume one seed per detector tick.
    // Output dither advances separately on every host frame.
    clock: airwindows_dsp::resample::WetClock,
    expansion: noise::Stereo,
    noise: noise::Stereo,
}

#[derive(Debug)]
struct Window {
    samples: History<f32, MAX_EXPAND>,
    width: usize,
    sum: f64,
    // Valid taps since the last retirement. The two counters below
    // track consecutive empty and quiet taps. All three stop at width.
    filled: usize,
    idle: usize,
    quiet: usize,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            samples: History::default(),
            width: 500,
            sum: 0.0,
            filled: 0,
            idle: 0,
            quiet: 0,
        }
    }
}

impl Window {
    fn reset(&mut self) {
        // A tap cannot leave until it has been written since reset.
        self.width = 500;
        self.sum = 0.0;
        self.filled = 0;
        self.idle = 0;
        self.quiet = 0;
    }

    fn leaving(&self) -> f64 {
        if self.width > self.filled {
            return 0.0;
        }
        f64::from(self.samples.at(self.width - 1))
    }

    fn push(&mut self, spill: f64, target: usize, seed: u32) -> f32 {
        // A finite input can overflow this f32 tap. Keep the running sum
        // finite when that same tap is eventually subtracted.
        let limit = f64::from(f32::MAX);
        let tap = spill.clamp(-limit, limit) as f32;
        self.sum += f64::from(tap);
        if target > self.width
            && target as f64 * (f64::from(seed) / noise::UINT_MAX) > self.width as f64
        {
            self.width += 1;
        } else {
            self.sum -= self.leaving();
            if target < self.width {
                self.width -= 1;
                self.sum -= self.leaving();
            }
        }
        // At maximum Expand the incoming and retiring samples share a
        // slot. Preserve the oldest tap through both possible removals.
        self.samples.push(tap);
        self.sum = self.sum.max(0.0);
        self.filled = (self.filled + 1).min(self.width);
        tap
    }

    // Subtracting a negative tap adds gain reduction even if adding
    // that tap left the sum clamped at zero. When the whole window is
    // empty, discard this residual and ignore any stored guard noise.
    // Keep tracking Expand.
    fn release_residual(&mut self, inactive: bool, quiet: bool) {
        self.idle = if inactive {
            (self.idle + 1).min(self.width)
        } else {
            0
        };
        self.quiet = if quiet || inactive {
            (self.quiet + 1).min(self.width)
        } else {
            0
        };
        // A noise floor can keep contributing tiny positive taps. During
        // quiet release |x| < 0.01 and the reference never exceeds |x|.
        // Each positive tap is at most (|x| - sin |x|) * strength, below
        // (0.01^3 / 6) * (2 + 2 * 5000 / 3000) < 1e-6 even in f32.
        // A larger total cannot come from this window.
        if self.idle == self.width
            || (self.quiet == self.width && self.sum > self.width as f64 * 1e-6)
        {
            self.sum = 0.0;
            self.filled = 0;
        }
    }

    fn gain(&self, s: &Settings) -> f64 {
        let speed = (1.0 + self.sum / self.width as f64 * s.strength).max(1.0);
        s.drive / speed
    }

    fn update(&mut self, sample: f64, spill: f64, silent: bool, seed: u32, s: &Settings) {
        let quiet = sample.abs() < 0.01;
        if quiet {
            self.sum *= 0.9999;
        }
        let target = if sample.abs() > clip::SINE_LIMIT {
            8
        } else {
            s.width
        };
        let tap = self.push(spill, target, seed);
        // A clipped input at exactly ±1 can also leave a zero tap.
        // During a drive ramp tiny negative spills can round well below
        // the precision of unity gain. Retire those as silent too.
        self.release_residual(
            silent || s.strength == 0.0 || (quiet && tap.abs() < 1e-18),
            quiet,
        );
    }
}

struct Settings {
    drive: f64,
    strength: f64,
    width: usize,
    output: f64,
    wet: f64,
}

impl Settings {
    fn new(&[drive, clamp, expand, output, wet]: &[f32; 5]) -> Self {
        let width = expansion_samples(expand);
        let amount = f64::from(clamp) * 2.0;
        Self {
            drive: 10.0_f64.powf((f64::from(drive) * 24.0 - 12.0) / 20.0),
            strength: amount + width as f64 / 3000.0 * amount,
            width,
            output: f64::from(output),
            wet: f64::from(wet),
        }
    }
}

fn dither(sample: f64, seed: u32) -> f64 {
    // This processor interprets the seed as a signed 32-bit integer.
    sample + f64::from(seed as i32) * 5.960464655174751e-36 * noise::float_dither_scale(sample)
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.reset();
        }
        self.clock = Default::default();
        self.expansion = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params);
        for (l, r) in left.iter_mut().zip(right) {
            // Compute both gains and the sine curves before advancing either detector.
            let gains = self.channels.each_ref().map(|w| w.gain(&settings));
            let dry = self.noise.input(*l, *r);
            let shaped: [f64; 2] = std::array::from_fn(|i| clip::sine(dry[i] * gains[i]));
            if let Some(magnitudes) = self.clock.input([l.abs(), r.abs()], sample_rate) {
                let seeds = [self.expansion.left, self.expansion.right];
                let detector = self.expansion.input(magnitudes[0], magnitudes[1]);
                for i in 0..2 {
                    let driven = detector[i] * gains[i];
                    // Below unity the detector measures the loss from clipping alone.
                    let reference = if gains[i] < 1. { driven } else { detector[i] };
                    let spill = (reference - clip::sine(driven)) * settings.strength;
                    self.channels[i].update(
                        driven,
                        spill,
                        magnitudes[i] < noise::DENORMAL_THRESHOLD,
                        seeds[i],
                        &settings,
                    );
                }
                self.expansion.advance();
            }
            let frame = shaped.map(|x| x * settings.output);
            let [left, right] = math::mix(dry, frame, settings.wet);
            self.noise.advance();
            [*l, *r] = if precision.is_single() {
                [
                    dither(left, self.noise.left),
                    dither(right, self.noise.right),
                ]
            } else {
                [left, right]
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_window_of_empty_taps_retires_the_detector_on_one_side() {
        let drive = [1., 1., 0., 1., 1.];
        let normal = [0.5, 1., 0., 1., 1.];
        for precision in [Precision::Single, Precision::Double] {
            let mut state = State::default();
            state.render(
                precision,
                44_100.,
                &drive,
                &mut [0.125; 200],
                &mut [-0.25; 200],
            );
            assert_eq!(state.channels[0].width, 300);
            state.render(
                precision,
                44_100.,
                &normal,
                &mut [0.; 149],
                &mut [-0.25; 149],
            );
            assert_eq!(state.channels[0].width, 151);
            assert!(state.channels[0].sum > 1.);
            state.render(precision, 44_100., &normal, &mut [0.], &mut [-0.25]);
            let [left, right] = &state.channels;
            assert_eq!((left.width, left.sum, left.filled), (150, 0., 0));
            assert_eq!((right.width, right.filled), (150, 150));
            assert!(right.sum > 0.);
            let mut left = [0.125; 1024];
            state.render(precision, 44_100., &normal, &mut left, &mut [-0.25; 1024]);
            assert!((left[0] - 0.125_f64.sin()).abs() < 1e-6);
            assert!(left.iter().all(|x| *x > 0.124 && *x < 0.126));
        }
    }

    #[test]
    fn a_low_input_floor_cannot_hold_an_expired_peak() {
        let drive = [1., 1., 0., 1., 1.];
        let normal = [0.5, 1., 0., 1., 1.];
        for floor in [1e-6, 0.001, 0.0099] {
            let mut state = State::default();
            state.render(
                Precision::Double,
                44100.,
                &drive,
                &mut [0.125; 200],
                &mut [-0.125; 200],
            );
            state.render(
                Precision::Double,
                44100.,
                &normal,
                &mut [floor; 149],
                &mut [-floor; 149],
            );
            assert!(state.channels[0].sum > 1.);
            state.render(
                Precision::Double,
                44100.,
                &normal,
                &mut [floor],
                &mut [-floor],
            );
            assert_eq!(state.channels[0].sum, 0.);
            let mut left = [0.125; 512];
            state.render(
                Precision::Double,
                44100.,
                &normal,
                &mut left,
                &mut [-0.125; 512],
            );
            assert!(left.iter().all(|x| *x > 0.124 && *x < 0.126));
        }
    }

    #[test]
    fn quiet_audio_still_contributes_to_the_compression_window() {
        let mut state = State::default();
        state.render(
            Precision::Double,
            44100.,
            &[0.5, 1., 0., 1., 1.],
            &mut [0.008; 1024],
            &mut [-0.008; 1024],
        );
        let window = &state.channels[0];
        assert_eq!(window.filled, window.width);
        assert!(window.sum > 0. && window.sum < window.width as f64 * 1e-6);
        assert!(window.leaving() > 0.);
    }

    #[test]
    fn signed_taps_still_shape_the_sustained_response() {
        let mut state = State::default();
        let mut left: [f64; 4096] = std::array::from_fn(|i| {
            0.25 * (i as f64 * std::f64::consts::TAU * 220. / 44_100.).sin()
        });
        let mut right = left.map(|v| -v);
        let settings = [1., 1., 0., 1., 1.];
        // The initial zero sample still writes its signed guard tap.
        state.render(
            Precision::Double,
            44_100.,
            &settings,
            &mut left[..1],
            &mut right[..1],
        );
        assert!(state.channels[0].samples.at(0) < 0.0);
        state.render(
            Precision::Double,
            44_100.,
            &settings,
            &mut left[1..],
            &mut right[1..],
        );
        let rms = (left.iter().map(|x| x * x).sum::<f64>() / 4096.).sqrt();
        // Removing negative taps from active processing raised this to 0.622.
        assert!((rms - 0.185891).abs() < 1e-6, "220 Hz RMS {rms}");
    }

    #[test]
    fn overflow_of_one_float_tap_cannot_poison_the_gain_detector() {
        let params = [1.0, 1.0, 0.0, 1.0, 1.0];
        for precision in [Precision::Single, Precision::Double] {
            let mut state = State::default();
            let mut left = [0.125; 1024];
            let mut right = [-0.125; 1024];
            left[0] = f64::from(f32::MAX);
            right[0] = -left[0];
            state.render(precision, 44100.0, &params, &mut left, &mut right);
            assert!(left.iter().chain(&right).all(|sample| sample.is_finite()));
            assert!(left[1023] > 0.01 && right[1023] < -0.01);
        }
    }

    #[test]
    fn moving_window_wraps_and_shrinks_by_removing_two_taps() {
        let mut window = Window {
            width: 3,
            ..Default::default()
        };
        let storage = window.samples.as_slices().1.as_ptr();
        for x in [1.0, 2.0, 3.0] {
            window.push(x, 3, 0);
        }
        assert_eq!(window.sum, 6.0);
        window.push(4.0, 2, 0);
        assert_eq!((window.sum, window.width), (7.0, 2));
        window.push(5.0, 3, u32::MAX);
        assert_eq!((window.sum, window.width), (12.0, 3));
        window.reset();
        assert_eq!(window.samples.as_slices().1.as_ptr(), storage);
        assert_eq!((window.sum, window.width), (0.0, 500));
        let mut clean = Window::default();
        for target in [8, MAX_EXPAND, 50] {
            for i in 0..=MAX_EXPAND {
                let tap = (i % 7) as f64;
                window.push(tap, target, u32::MAX);
                clean.push(tap, target, u32::MAX);
                assert_eq!((window.sum, window.width), (clean.sum, clean.width));
            }
        }
    }

    #[test]
    fn full_width_retires_old_taps_before_reusing_their_slots() {
        let mut window = Window {
            width: 5000,
            ..Default::default()
        };
        window.push(1., 5000, 0);
        window.push(2., 5000, 0);
        window.push(4., 5000, 0);
        assert_eq!(window.sum, 7.);
        for _ in 3..5000 {
            window.push(0., 5000, 0);
        }
        assert_eq!(window.sum, 7.);
        window.push(8., 5000, 0);
        assert_eq!(window.sum, 14.); // Add 8 and retire 1.
        window.push(16., 4999, 0);
        assert_eq!((window.sum, window.width), (24., 4999)); // Retire 2 and 4.
        window.push(32., 5000, u32::MAX);
        assert_eq!((window.sum, window.width), (56., 5000));
    }
}
