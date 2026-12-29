//! PurestConsole filtering, signal curves and smoothed faders.
use super::Timing;
use std::f64::consts::FRAC_PI_2;

/// The second generation enables its 30 kHz section only when it
/// falls below Nyquist. The unfiltered path has no converter delay.
pub type Second<T> = crate::resample::Calibrated<T, 0, Ultrasonic, 96000, (), 128, 0>;

pub fn filtered(rate: f64) -> bool {
    30_000. / rate < 0.49999
}

pub fn latency(rate: f64) -> u32 {
    if filtered(rate) {
        crate::resample::latency::<96000>(rate)
    } else {
        0
    }
}

#[derive(Debug, Default)]
pub struct Ultrasonic;

impl crate::resample::Direct<0> for Ultrasonic {
    const ZERO_DRY: bool = true;
    fn use_host_clock(rate: f64) -> bool {
        !filtered(rate)
    }
    fn direct(_: [f64; 2], _: &[f32; 0]) -> [f64; 2] {
        [0.; 2]
    }
}

/// Evaluate the odd terms in ascending order to preserve rounding.
pub fn series<const N: usize>(input: f64, coefficients: [f64; N]) -> f64 {
    let square = input * input;
    let mut power = input;
    let mut output = input;
    for coefficient in coefficients {
        power *= square;
        output += power * coefficient;
    }
    output
}

/// Shared saturation curve for the console return, PurestSaturation and VerbThic.
#[inline]
pub fn saturate(sample: f64) -> f64 {
    series(
        sample.clamp(-2.032610446872596, 2.032610446872596),
        [
            -0.125,
            0.0078125,
            -0.000244140625,
            3.814697265625e-06,
            -2.9802322387695312e-08,
        ],
    )
}

pub fn channel(input: f64) -> f64 {
    sine_series(input.clamp(-FRAC_PI_2, FRAC_PI_2))
}

pub fn sine_series(input: f64) -> f64 {
    series(
        input,
        [
            -0.16666666666666666,
            0.008333333333333333,
            -0.0001984126984126984,
            2.7557319223985893e-06,
            -2.505210838544172e-08,
            1.6059043836821613e-10,
            -7.647163731819816e-13,
            2.8114572543455206e-15,
            -8.22063524662433e-18,
            1.957294106339126e-20,
        ],
    )
}

pub fn buss(input: f64) -> f64 {
    series(
        input.clamp(-1.1, 1.1),
        [
            0.16666666666666666,
            0.075,
            0.044642857142857144,
            0.030381944444444444,
            0.022372159090909092,
            0.017352764423076924,
            0.01396484375,
            0.011551800896139705,
            0.009761609529194078,
            0.008390335809616815,
        ],
    )
}

pub fn timing(rate: f64, smooth: f32) -> Timing {
    // Quantize the original Bézier period before converting it to seconds.
    // In particular the slowest setting is about 2.27 s at *every* rate.
    let design = Timing::smoothing(1., f64::from(smooth));
    Timing {
        step: design.step / crate::math::scale(rate),
        end: 0.99999999,
    }
}

pub fn pan(gain: f64, pan: f32) -> [f64; 2] {
    let level = gain * 1.414213562373094;
    let angle = f64::from(pan) * FRAC_PI_2;
    [level * (FRAC_PI_2 - angle).sin(), level * angle.sin()]
}

#[derive(Debug, Default)]
pub struct Fader {
    phase: f64,
    targets: Option<[f64; 3]>,
    output: f64,
}

impl Fader {
    fn interpolate(&mut self, timing: &Timing, target: f64, hold: bool) -> f64 {
        // Zero is a valid fader setting. Only the first sample after
        // construction or reset begins with three identical control points.
        let targets = self.targets.get_or_insert_with(|| {
            self.output = target;
            [target; 3]
        });
        self.phase += timing.step;
        // Preserve fractional periods instead of rounding each one to the
        // host grid. Snap numerical residue after long, exact cycles.
        if self.phase >= timing.end - 1e-11 {
            self.phase = if self.phase > timing.end + 1e-11 {
                self.phase - timing.end
            } else {
                0.
            };
            *targets = [target, targets[0], targets[1]];
        }
        let [current, previous, oldest] = *targets;
        // Only the combined channel/buss holds a settled gain and uses
        // half amplitude. The split versions keep their doubled output.
        if !hold || self.output != current {
            let t = self.phase;
            self.output = previous
                + oldest * (1.0 - t) * (1.0 - t)
                + previous * 2.0 * (1.0 - t) * t
                + current * t * t;
            if hold {
                self.output *= 0.5;
            }
        }
        self.output
    }

    pub fn gain(&mut self, timing: &Timing, target: f64) -> f64 {
        self.interpolate(timing, target, false)
    }
}

#[derive(Debug, Default)]
pub struct Strip {
    fader: Fader,
    compensation: crate::clip::TimedCompensation,
}

pub use crate::clip::Compensation;

impl Strip {
    pub fn prepare(&mut self, rate: f64) {
        self.compensation.prepare(rate, 44100.);
    }

    pub fn process(&mut self, input: f64, mode: f64, timing: &Timing, target: f64) -> f64 {
        let gain = self.fader.interpolate(timing, target, true);
        if mode > 0.5 {
            let wet = (mode - 0.5) * 2.0;
            let decoded = self.compensation.apply(input, buss(input));
            let mixed = if mode < 1.0 {
                input * (1.0 - wet) + decoded * wet
            } else {
                decoded
            };
            mixed * gain
        } else {
            let dry = input * gain;
            let encoded = self.compensation.apply(dry, channel(dry));
            if mode > 0.0 {
                encoded * (1.0 - mode * 2.0) + dry * (mode * 2.0)
            } else {
                encoded
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Fader, timing};

    #[test]
    fn quantized_fader_periods_keep_fractional_host_time() {
        for (smooth, original, ticks) in [(0., 64., 300), (1., 99_999., 2)] {
            for rate in [
                44_100., 47_999.25, 48_000., 88_200., 96_000., 176_400., 192_000.,
            ] {
                let mut fader = Fader::default();
                let clock = timing(rate, smooth);
                let mut frames = 0;
                for i in 1..=ticks {
                    let expected = (f64::from(i) * original * rate / 44_100_f64).ceil() as usize;
                    while frames < expected {
                        let before = fader.phase;
                        fader.gain(&clock, f64::from(i));
                        frames += 1;
                        assert_eq!(
                            fader.phase < before,
                            frames == expected,
                            "{rate} Hz, {smooth}, tick {i}, frame {frames}"
                        );
                    }
                }
            }
        }
    }
}
