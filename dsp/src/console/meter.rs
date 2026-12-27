//! Optional observations at the native console taps, before output dither.
//! A capture belongs to one processor. It follows that processor when the
//! host moves rendering between workers. No window or host callbacks here.
use std::cell::RefCell;

const RATE: f64 = 96_000.;
const WINDOW: f64 = 1881. * RATE / 44_100.;

/// Integration window and full-scale linear release of H and X2, in ms.
pub fn dynamics_ms(attack: f64, release: f64) -> [f64; 2] {
    super::x2::Dynamics::new(0., attack, release, 0., crate::math::scale(RATE)).periods_ms(RATE)
}

/// Attack window, full-scale release and smoothing period in milliseconds.
/// R uses 48 kHz as both its reference rate and its processing clock.
/// X3 uses the 96 kHz clock and the original 44.1 kHz reference.
pub fn bezier_ms<const R: bool>(attack: f64, release: f64, smooth: f64) -> [f64; 3] {
    let (rate, scale) = if R {
        (48_000., 1.)
    } else {
        (RATE, crate::math::scale(RATE))
    };
    let response = super::compressor::Response::new(rate, scale, attack, release);
    let [attack, release] = response.periods_ms();
    let frames = (1. / super::Timing::smoothing(scale, smooth).step).round();
    [attack, release, 1000. * frames / rate]
}

/// One Airwindows display increment. Peak and RMS are already square rooted.
/// Slew is scaled to the family's reference rate. Zero is in 44.1 kHz ticks.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Reading {
    /// Square root of the maximum absolute sample per channel.
    pub peak: [f32; 2],
    /// Square root of RMS amplitude.
    pub rms: [f32; 2],
    /// Maximum absolute first difference.
    pub slew: [f32; 2],
    /// Longest spacing between changes of sign.
    pub zero: [f32; 2],
    /// Control illumination, in console-specific order.
    pub lights: [f32; 4],
}

#[derive(Debug, Default)]
struct Channel {
    peak: f64,
    squares: f64,
    slew: f64,
    run: f64,
    longest: f64,
    previous: f64,
    positive: bool,
}

impl Channel {
    fn push(&mut self, x: f64) {
        self.peak = self.peak.max(x.abs());
        self.squares += x * x;
        self.slew = self.slew.max((x - self.previous).abs());
        self.previous = x;
        self.run += 44_100. / RATE;
        self.longest = self.longest.max(self.run);
        if (self.positive && x < 0.) || (!self.positive && x > 0.) {
            self.positive = !self.positive;
            self.run = 0.;
        }
    }
}

#[derive(Debug, Default)]
struct Window {
    channels: [Channel; 2],
    count: usize,
    lights: Option<[f64; 4]>,
    last_gate: Option<f64>,
    base: [f64; 4],
    x3: bool,
}

// The resampler can batch, split or interleave design runs. Scope their
// observations to a render call without adding a GUI parameter to every
// kernel. Const TLS with no destructor, no references into the caller, no
// heap allocation. The guard also restores the previous scope on unwind.
thread_local! {
    static CURRENT: RefCell<Option<Window>> = const { RefCell::new(None) };
}

/// Per-instance history, owned by the render side of a native plug-in.
#[derive(Debug, Default)]
pub struct Capture(Window);

struct Restore<'a>(&'a mut Window, Option<Window>);

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        if let Some(window) = CURRENT.replace(self.1.take()) {
            *self.0 = window;
        }
    }
}

impl Capture {
    /// Observe a block of design ticks. Like the originals, finish a window
    /// at a block boundary after at least 1881/44100 seconds of audio.
    pub fn render(&mut self, render: impl FnOnce()) -> Option<Reading> {
        let previous = CURRENT.replace(Some(std::mem::take(&mut self.0)));
        let restore = Restore(&mut self.0, previous);
        render();
        drop(restore);
        let w = &mut self.0;
        let n = w.count as f64;
        if n <= WINDOW {
            return None;
        }
        let [a, b, c, d] = w.lights.unwrap_or_default();
        let lights = if w.x3 {
            [a.cbrt(), b.cbrt(), c.cbrt(), (d * d * d).min(1.)]
        } else {
            [a, b, c, d]
        };
        let result = Reading {
            peak: w.channels.each_ref().map(|c| c.peak.sqrt() as f32),
            rms: w
                .channels
                .each_ref()
                .map(|c| (c.squares / n).sqrt().sqrt() as f32),
            slew: w
                .channels
                .each_ref()
                .map(|c| (c.slew * RATE / if w.x3 { 32000. } else { 28000. }) as f32),
            zero: w.channels.each_ref().map(|c| c.longest as f32),
            lights: lights.map(|x| x.clamp(0., 1.) as f32),
        };
        // The zero run restarts every window. Sign and previous sample do not.
        for ch in &mut w.channels {
            *ch = Channel {
                previous: ch.previous,
                positive: ch.positive,
                ..Channel::default()
            };
        }
        w.count = 0;
        w.lights = Some(std::mem::take(&mut w.base));
        Some(result)
    }
}

#[inline]
fn update(f: impl FnOnce(&mut Window)) {
    CURRENT.with_borrow_mut(|current| {
        if let Some(window) = current {
            f(window);
        }
    });
}

/// Observe a post-fader console frame without modifying it.
#[inline]
pub fn sample<const N: usize>(frame: [f64; N]) -> [f64; N] {
    const { assert!(N == 1 || N == 2) }
    update(|w| {
        w.count += 1;
        w.channels[0].push(frame[0]);
        w.channels[1].push(frame[N - 1]);
    });
    frame
}

#[inline]
pub(super) fn input<const N: usize>(frame: [f64; N]) {
    update(|w| {
        w.x3 = true;
        let lights = w.lights.get_or_insert([0.; 4]);
        lights[0] = lights[0].max(crate::math::peak(frame));
    });
}

#[inline]
pub(super) fn reduction(value: f64) {
    update(|w| {
        let lights = w.lights.get_or_insert([0.; 4]);
        lights[1] = lights[1].max(value);
    });
}

// X3 sends a tape lamp to the UI but never updates maxTape upstream.
// Measure the actual peak driving the shaper, weighted by the wet ramp.
// Ignore the input's denormal guard below -120 dBFS.
#[inline]
pub(super) fn tape<const N: usize>(feed: [f64; N], gain: f64) {
    update(|w| {
        let peak = crate::math::peak(feed) * gain;
        if peak > 1e-6 {
            let lights = w.lights.get_or_insert([0.; 4]);
            lights[2] = lights[2].max(peak);
        }
    });
}

#[inline]
pub(super) fn fader<const N: usize>(frame: [f64; N]) {
    update(|w| {
        let lights = w.lights.get_or_insert([0.; 4]);
        lights[3] = lights[3].max(crate::math::peak(frame));
    });
}

#[inline]
pub(super) fn dynamics(peak: f64, threshold: f64, attack: f64, release: f64) {
    update(|w| {
        // Attack and release follow the stereo peak *before* the boost,
        // once per frame even when the two gain detectors are independent.
        let lights = w.lights.get_or_insert([1., 1., 0., 0.]);
        let base = (peak * 64.).min(1.);
        w.base[0] = w.base[0].max(base);
        w.base[1] = w.base[1].max(base);
        let over = peak > threshold;
        lights[2] = (lights[2] + if over { -attack } else { attack }).clamp(0., 1.);
        lights[3] = (lights[3] + if over { -release } else { lights[2] }).clamp(0., 1.);
        w.base[2] = lights[2];
        w.base[3] = lights[3];
    });
}

#[inline]
pub(super) fn detector(gate: f64, level: f64, enabled: bool) {
    update(|w| {
        let lights = w.lights.get_or_insert([1., 1., 0., 0.]);
        if enabled {
            lights[0] = lights[0].min(1. - level * level);
        }
        lights[1] = lights[1].min(gate);
        w.last_gate = Some(gate);
    });
}

// X2Channel pauses its audio detector at bypass. Only the indicator's
// clock keeps running. It cannot change the gate when compression resumes.
#[inline]
pub(super) fn bypass_gate(advance: impl FnOnce(f64) -> f64) {
    update(|w| {
        let lights = w.lights.get_or_insert([1., 1., 0., 0.]);
        let value = advance(w.last_gate.unwrap_or(2.));
        w.last_gate = Some(value);
        lights[1] = lights[1].min(value);
    });
}

#[inline]
pub(super) fn buss(peak: f64, levels: Option<[f64; 2]>) {
    update(|w| {
        let lights = w.lights.get_or_insert([1., 0., 0., 0.]);
        w.base[0] = w.base[0].max((peak * 64.).min(1.));
        if let Some([fast, slow]) = levels {
            lights[0] = lights[0].min((1. - fast.min(slow)).powi(4));
        }
    });
}

#[inline]
pub(super) fn clipped(before: f64, after: f64) {
    update(|w| {
        // The original compares squared pre-darkening amplitude with
        // absolute post-saturation amplitude, accumulating only excess.
        let lights = w.lights.get_or_insert([1., 0., 0., 0.]);
        lights[1] += (before * before - after.abs()).max(0.);
    });
}

#[inline]
pub(super) fn bands(peaks: [f64; 2], comp: [f64; 2], gate: [f64; 2]) {
    update(|w| {
        let lights = w.lights.get_or_insert([1.; 4]);
        for i in 0..2 {
            w.base[i] = w.base[i].max((peaks[i] * [64., 256.][i]).min(1.));
            w.base[i + 2] = w.base[i];
            lights[i] = lights[i].min(comp[i]);
            lights[i + 2] = lights[i + 2].min(gate[i] * gate[i]);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lights(capture: &mut Capture, observe: impl FnOnce()) -> [f32; 4] {
        capture
            .render(|| {
                observe();
                for _ in 0..4095 {
                    sample([0., 0.]);
                }
            })
            .expect("complete window")
            .lights
    }

    #[test]
    fn console_x_minima_start_at_unity_then_follow_the_previous_band_levels() {
        let mut capture = Capture::default();
        let first = lights(&mut capture, || {
            bands([0.5 / 64., 0.25 / 256.], [0.75, 0.5], [0.5, 0.75]);
        });
        assert_eq!(first, [0.75, 0.5, 0.25, 0.5625]);
        let next = lights(&mut capture, || bands([1.; 2], [1.; 2], [1.; 2]));
        assert_eq!(next, [0.5, 0.25, 0.5, 0.25]);
    }

    #[test]
    fn independent_detectors_share_a_single_unboosted_attack_and_release() {
        let mut capture = Capture::default();
        let first = lights(&mut capture, || {
            dynamics(0.4, 0.5, 0.25, 0.125);
            detector(0.75, 0.5, true);
            detector(0.5, 0.25, true);
        });
        assert_eq!(first, [0.75, 0.5, 0.25, 0.25]);
        let next = lights(&mut capture, || {
            dynamics(0.7, 0., 0.25, 0.125);
            bypass_gate(|v| v - 0.125);
        });
        assert_eq!(next, [1., 0.375, 0., 0.125]);
    }

    #[test]
    fn buss_lamp_accumulates_positive_squared_excess_and_recovers_at_bypass() {
        let mut capture = Capture::default();
        let first = lights(&mut capture, || {
            buss(0.5 / 64., Some([0.75, 0.5]));
            clipped(0.5, 0.4);
            clipped(-1., 0.75);
            clipped(0.75, -0.5);
        });
        assert_eq!(first, [0.0625, 0.3125, 0., 0.]);
        assert_eq!(lights(&mut capture, || buss(1., None)), [0.5, 0., 0., 0.]);
        assert_eq!(lights(&mut capture, || buss(1., None)), [1., 0., 0., 0.]);
    }

    #[test]
    fn increments_use_design_ticks_and_carry_sign_and_slew_across_blocks() {
        let mut capture = Capture::default();
        assert!(
            capture
                .render(|| {
                    for _ in 0..4094 {
                        sample([0.25, -1.]);
                    }
                })
                .is_none()
        );
        let first = capture
            .render(|| {
                sample([0.25, -1.]);
            })
            .expect("first increment");
        assert_eq!(first.peak, [0.5, 1.]);
        assert_eq!(first.rms, [0.5, 1.]);
        assert_eq!(first.slew, [6. / 7., 24. / 7.]);
        assert_eq!(
            first.zero,
            [
                (4094. * 44100. / RATE) as f32,
                (4095. * 44100. / RATE) as f32
            ]
        );
        let next = capture
            .render(|| {
                for _ in 0..4095 {
                    sample([0.25, -1.]);
                }
            })
            .expect("second increment");
        assert_eq!(next.zero[0], first.zero[1]);
        assert_eq!(next.slew, [0.; 2]);
    }

    #[test]
    fn nested_renders_are_independent_and_mono_has_one_clock() {
        let mut capture = Capture::default();
        let first = capture
            .render(|| {
                input([0.125]);
                fader([0.25]);
                let nested = Capture::default()
                    .render(|| {
                        for _ in 0..4096 {
                            sample([0., 1.]);
                        }
                    })
                    .expect("inner");
                assert_eq!(nested.peak, [0., 1.]);
                for _ in 0..4096 {
                    sample([0.5]);
                }
            })
            .expect("outer");
        assert_eq!(first.slew, [1.5; 2]);
        assert_eq!(first.lights, [0.5, 0., 0., 0.015625]);
    }
}
