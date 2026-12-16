//! Leaky level detectors for dynamic cabinet responses and supply sag.

use crate::delay::History;

/// The power supply and cabinet processors add the newest magnitude, remove
/// the one a window ago, then discharge by a fixed amount. Read the retiring
/// value before overwriting its slot so the full window is usable.
#[derive(Debug)]
pub struct Envelope<const N: usize> {
    levels: [f64; N],
    cursor: usize,
    value: f64,
}

impl<const N: usize> Default for Envelope<N> {
    fn default() -> Self {
        const { assert!(N > 0) }
        Self {
            levels: [0.; N],
            cursor: 0,
            value: 0.,
        }
    }
}

impl<const N: usize> Envelope<N> {
    #[inline]
    fn advance(&mut self) {
        self.cursor = self.cursor.checked_sub(1).unwrap_or(N - 1);
    }

    #[inline]
    fn demand(&mut self, magnitude: f64, window: usize, leak: f64) -> f64 {
        let window = window.clamp(1, N);
        let retired = self.levels[(self.cursor + window) % N];
        self.levels[self.cursor] = magnitude;
        self.advance();
        let divisor = window as f64;
        self.value + magnitude / divisor - retired / divisor - leak
    }

    /// Return the bounded envelope for one cabinet response.
    #[inline]
    pub fn response(&mut self, sample: f64, window: usize, leak: f64, limit: f64) -> f64 {
        self.value = self.demand(sample.abs(), window, leak).clamp(0., limit);
        self.value
    }
}

/// The saturation stage also uses excess demand above the upper limit
/// to attenuate the current sample. Only the bounded value carries over.
#[derive(Debug, Default)]
pub struct Supply<const N: usize> {
    envelope: Box<Envelope<N>>,
}

impl<const N: usize> Supply<N> {
    pub fn reset(&mut self) {
        self.envelope.levels.fill(0.);
        self.envelope.cursor = 0;
        self.envelope.value = 0.;
    }

    /// Logical4 advances the common sample clock even for inactive stages.
    #[inline]
    pub fn skip(&mut self) {
        self.envelope.advance();
    }

    #[inline]
    pub fn apply(&mut self, x: f64, delay: usize, intensity: f64) -> f64 {
        let demand = self.envelope.demand(x.abs() * intensity, delay, 1e-6);
        saturate(x, demand, &mut self.envelope.value)
    }
}

/// Both channels draw from the same window of time. Their supply levels
/// are independent, including when only one side overloads.
#[derive(Debug, Default)]
pub struct StereoSupply<const N: usize> {
    history: History<[f64; 2], N>,
    levels: [f64; 2],
}

impl<const N: usize> StereoSupply<N> {
    pub fn reset(&mut self) {
        self.history.reset();
        self.levels = [0.; 2];
    }

    #[inline]
    pub fn apply(&mut self, frame: [f64; 2], window: usize, intensity: f64) -> [f64; 2] {
        let window = window.clamp(1, N);
        // Before the push, delay zero holds the preceding sample.
        let retired = self.history.at(window - 1);
        let incoming = frame.map(|x| x.abs() * intensity);
        self.history.push(incoming);
        let divisor = window as f64;
        std::array::from_fn(|i| {
            let level = &mut self.levels[i];
            let demand = *level + incoming[i] / divisor - retired[i] / divisor - 1e-6;
            saturate(frame[i], demand, level)
        })
    }
}

#[inline]
fn saturate(x: f64, demand: f64, level: &mut f64) -> f64 {
    let gain = (1.0 - (demand - 1.0).max(0.)).max(0.5);
    *level = demand.clamp(0.0, 1.0);
    color(x, (1.0 - *level) * 2.0 - 1.0) * gain
}

fn color(x: f64, thickness: f64) -> f64 {
    let level = x.abs().min(crate::clip::SINE_LIMIT);
    let bridge = if thickness > 0.0 {
        level.sin()
    } else {
        1.0 - level.cos()
    };
    let wet = thickness.abs();
    x * (1.0 - wet) + bridge.copysign(x) * wet
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_envelope<const N: usize>(window: usize, leak: f64, limit: f64) {
        let mut detector = Envelope::<N>::default();
        for i in 0..3 * N {
            let input = if i % N == 0 { -0.75 } else { 0. };
            let level = detector.response(input, window, leak, limit);
            let age = i % N;
            let expected = if age < window {
                (0.75 / window as f64 - leak * (age + 1) as f64).max(0.)
            } else {
                0.
            };
            assert!(
                (level - expected).abs() < 1e-12,
                "window {window} at {i} got {level}"
            );
        }
    }

    #[test]
    fn cabinet_envelopes_release_once_at_every_window_width() {
        for width in 4..=9 {
            check_envelope::<10>(width, 0.0001, 13.);
        }
        for width in 3..=36 {
            check_envelope::<44>(width, 1e-6, 100.);
        }
        check_envelope::<4>(4, 0., 1.);
    }

    #[test]
    fn stereo_supply_tracks_two_independent_detectors_through_wrap_and_reset() {
        const N: usize = 7;
        let mut stereo = StereoSupply::<N>::default();
        for pass in 0..=N {
            stereo.reset();
            let mut mono: [Supply<N>; 2] = Default::default();
            for i in 0..4 * N + 1 {
                let window = if pass == 0 { i % N + 1 } else { pass };
                let intensity = [0.1, 2.0, 0.0, 1.5, 4.0][i % 5];
                let frame = [
                    if i % N == 0 { 1.0 } else { -0.125 },
                    if i % 4 == 1 { -0.75 } else { 0.0 },
                ];
                let expected =
                    std::array::from_fn(|ch| mono[ch].apply(frame[ch], window, intensity));
                assert_eq!(stereo.apply(frame, window, intensity), expected);
                assert_eq!(stereo.levels, mono.each_ref().map(|m| m.envelope.value));
            }
        }
    }

    #[test]
    fn inactive_stages_still_advance_the_clock() {
        let mut supply = Supply::<8>::default();
        supply.apply(0.5, 3, 1.);
        supply.skip();
        supply.skip();
        supply.apply(0., 3, 1.);
        assert_eq!(supply.envelope.value, 0.);
    }
}
