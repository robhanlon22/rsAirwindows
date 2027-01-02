//! Interleaved treble and bass shelves.
use super::integrator::{Stereo, Tuning};
use crate::ramp::Retarget;

/// The two alternating banks have independent memories. A one-frame
/// shelf edit must only adjust the gain trajectory of the bank that
/// processed it. At half the design rate, a 44-step ramp per stage
/// spreads a full-scale reversal across about 4 ms. This limits the
/// alternating-bank ripple at high shelf boost. The cutter retains
/// 22 steps per stage because its shelves have less gain.
pub type Smoothed<T> = crate::resample::Calibrated<T, 2, T, 44100, ShelfMotion>;

/// The encoded models have a third control before or after the shelves.
/// FIRST locates their adjacent treble and bass settings.
pub type Encoded<T, const FIRST: usize> =
    crate::resample::Calibrated<T, 3, (), 44100, ShelfBanks<FIRST, true>>;
/// DubPlate2 already limits the two bands in its cutter.
pub type Cutter<T> = crate::resample::Calibrated<T, 3, (), 44100, ShelfBanks<1, false>>;

/// Apply the two alternating shelf gain trajectories at the project
/// rate. Each bank advances only on frames it processes, preserving the
/// original interleaved topology without a round-trip converter.
#[derive(Debug, Default)]
pub struct NativeShelves<T, const FIRST: usize> {
    kernel: T,
    banks: ShelfBanks<FIRST, true>,
}

impl<T: crate::Kernel<N>, const N: usize, const FIRST: usize> crate::Kernel<N>
    for NativeShelves<T, FIRST>
{
    fn prepared(clock: crate::Preparation) -> Self {
        Self {
            kernel: T::prepared(clock),
            banks: ShelfBanks::default(),
        }
    }

    fn reset(&mut self) {
        self.kernel.reset();
        self.banks = ShelfBanks::default();
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const { assert!(FIRST + 1 < N) }
        let controls = |banks: &mut ShelfBanks<FIRST, true>, input| {
            let mut p = *params;
            [p[FIRST], p[FIRST + 1]] =
                banks.follow([params[FIRST], params[FIRST + 1]], input, rate);
            p
        };
        if left.is_empty() {
            return;
        }
        let mut start = 0;
        let mut current = controls(&mut self.banks, [left[0], right[0]]);
        // The control trajectories observe the raw input, not the
        // kernel's output. Group identical targets without retuning
        // a settled biquad on every individual high-rate frame.
        for i in 1..left.len() {
            let next = controls(&mut self.banks, [left[i], right[i]]);
            if next != current {
                self.kernel.render(
                    precision,
                    rate,
                    &current,
                    &mut left[start..i],
                    &mut right[start..i],
                );
                start = i;
                current = next;
            }
        }
        self.kernel.render(
            precision,
            rate,
            &current,
            &mut left[start..],
            &mut right[start..],
        );
    }
}

#[derive(Debug, Default)]
pub struct ShelfMotion {
    banks: ShelfBanks<0, true>,
    full_band: ShelfRamp,
}

#[derive(Debug, Default)]
pub struct ShelfBanks<const FIRST: usize, const LIMIT: bool> {
    ramps: [ShelfRamp; 2],
    phase: usize,
    recent: [[f64; 2]; 3],
}

impl<const FIRST: usize, const LIMIT: bool> ShelfBanks<FIRST, LIMIT> {
    fn follow(&mut self, p: [f32; 2], input: [f64; 2], rate: f64) -> [f32; 2] {
        let bank = &mut self.ramps[self.phase];
        self.phase ^= 1;
        let mut peak = crate::math::peak(input);
        if LIMIT {
            // The energy x[n]² − x[n-1] x[n+1] is constant for a
            // steady sinusoid, even on a simultaneous zero crossing.
            // Keep the slow trajectory at a predictable null. Otherwise
            // a hard cut there would splice the old and new responses.
            let [a, b, c] = self.recent;
            if p != bank.previous && peak < 1. / 32768. {
                let energy = |x: [f64; 2], y: [f64; 2], z: [f64; 2]| {
                    (y[0] * y[0] - x[0] * z[0]) + (y[1] * y[1] - x[1] * z[1])
                };
                let now = energy(b, c, input);
                if now > 1e-12 {
                    peak = peak.max((1. - 8. * (energy(a, b, c) / now - 1.).abs()) / 32768.);
                }
            }
            self.recent = [b, c, input];
        }
        bank.follow::<LIMIT>(p, peak, rate * 0.5)
    }
}

impl<const FIRST: usize, const LIMIT: bool> crate::resample::Routing<3>
    for ShelfBanks<FIRST, LIMIT>
{
    const PER_TICK: bool = true;
    fn controls(&mut self, mut p: [f32; 3], input: [f64; 2]) -> [f32; 3] {
        const {
            assert!(FIRST <= 1);
        }
        [p[FIRST], p[FIRST + 1]] = self.follow([p[FIRST], p[FIRST + 1]], input, 44100.);
        p
    }
}

#[derive(Debug, Default)]
struct ShelfRamp {
    gains: crate::ramp::Gains<2>,
    motion: crate::ramp::Reversible<3>,
    previous: [f32; 2],
}
impl ShelfRamp {
    fn follow<const LIMIT: bool>(&mut self, p: [f32; 2], peak: f64, rate: f64) -> [f32; 2] {
        if LIMIT && peak < 1. / 32768. {
            for (i, target) in p.iter().enumerate() {
                // Release the previous boost promptly on a quiet
                // tail. Do not project the ramp across live audio.
                if self.previous[i] - target > 0.125 {
                    let live = crate::math::smoothstep(peak * 32768.);
                    let top = f64::from(*target) + 0.125;
                    self.gains
                        .remap(i, |v| v.min(top) + (v - top).max(0.) * live);
                }
            }
        }
        if LIMIT && p != self.previous {
            self.motion.retarget(&mut self.gains, &self.previous, &p);
        }
        self.previous = p;
        self.gains
            .follow(p.map(f64::from), if LIMIT { 2. * rate } else { rate })
            .map(|v| v as f32)
    }
}

impl crate::resample::Routing<2> for ShelfMotion {
    const PER_TICK: bool = true;
    fn controls(&mut self, p: [f32; 2], input: [f64; 2]) -> [f32; 2] {
        self.banks.follow(p, input, 44100.)
    }
    fn direct<R: crate::resample::Direct<2>>(
        &mut self,
        input: [f64; 2],
        p: &[f32; 2],
        rate: f64,
        design: bool,
    ) -> [f64; 2] {
        if design {
            R::direct(input, p)
        } else {
            let gain = self.full_band.follow::<true>(*p, 1., rate);
            R::direct(input, &gain)
        }
    }
}

#[derive(Debug, Default)]
pub struct Shelves {
    treble: Tuning,
    bass: Tuning,
    high: f64,
    low: f64,
}

impl Shelves {
    /// Both low passes include an instantaneous feedthrough term.
    /// Only the remaining, history-dependent part needs conversion.
    pub fn direct(&self) -> f64 {
        self.low * self.bass.direct + self.high * (1. - self.treble.direct)
    }

    pub fn new(treble: [f64; 3], bass: [f64; 3]) -> Self {
        let [high, treble_freq, treble_q] = treble;
        let [low, bass_freq, bass_q] = bass;
        Self {
            treble: Tuning::lowpass(treble_freq.min(0.45), treble_q),
            bass: Tuning::lowpass(bass_freq.min(0.45), bass_q),
            high,
            low,
        }
    }

    pub fn quadratic(rate: f64, treble: f64, bass: f64) -> Self {
        let level = |x: f64| (x * 2.0).powf(2.0);
        let frequency = |x: f64| (2000.0 * level(x) + 200.0) / rate;
        Self::new(
            [level(treble), frequency(treble), 0.57735026919],
            [level(bass), frequency(1.0 - bass), 0.57735026919],
        )
    }

    pub fn decibels(rate: f64, treble: f64, bass: f64, range: f64) -> Self {
        let gain = |control: f64| (control * range - range * 0.5) / 20.0;
        let high = 10.0f64.powf(gain(treble));
        let low = 10.0f64.powf(gain(bass));
        Self::new(
            [high, 4410.0 * high / rate, 0.4],
            [low, 8820.0 * 10.0f64.powf(-gain(bass)) / rate, 0.2],
        )
    }
}

#[derive(Debug, Default)]
pub struct Tone {
    high: [Stereo; 2],
    low: [Stereo; 2],
    bank: usize,
    gains: [[f64; 2]; 2],
    settings: Shelves,
}

impl Tone {
    /// A gain increase should boost new audio without amplifying a tail
    /// from the old setting. A cut already attenuates both on output.
    pub fn tune(&mut self, settings: Shelves, frames: usize) {
        // A one-frame block only advances one crossover. Apply the
        // gain correction when that bank next processes a sample.
        for offset in 0..frames.min(2) {
            let i = self.bank ^ offset;
            let [high, low] = std::mem::replace(&mut self.gains[i], [settings.high, settings.low]);
            if settings.high > high {
                self.high[i].attenuate(high / settings.high);
            }
            if settings.low > low {
                self.low[i].attenuate(low / settings.low);
            }
        }
        self.settings = settings;
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let high = &mut self.high[self.bank];
        let low = &mut self.low[self.bank];
        self.bank ^= 1;
        let crossover = high.filter(input, self.settings.treble);
        let bass = low.filter(input, self.settings.bass);
        high.bound::<16>();
        low.bound::<16>();
        std::array::from_fn(|ch| {
            bass[ch] * self.settings.low + (input[ch] - crossover[ch]) * self.settings.high
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_one_frame_cut_leaves_the_other_crossover_alone() {
        for low in [false, true] {
            let shelves = |gain| {
                if low {
                    Shelves::quadratic(44100., 0., gain)
                } else {
                    Shelves::quadratic(44100., gain, 0.)
                }
            };
            for lead in 0..2 {
                let [plain, cut] = [1., 0.].map(|level| {
                    let mut tone = Tone::default();
                    if lead != 0 {
                        tone.tune(shelves(1.), 1);
                        tone.process([0.; 2]);
                    }
                    tone.tune(shelves(1.), 1);
                    tone.process([0.125, -0.125]);
                    tone.tune(shelves(level), 1);
                    tone.process([0.25, -0.25]);
                    tone.tune(shelves(1.), 2);
                    [tone.process([0.; 2]), tone.process([0.; 2])]
                });
                assert_ne!(plain[0], [0.; 2]);
                assert_eq!(plain[0], cut[0]);
                assert_ne!(plain[1], cut[1]);
                assert_eq!(cut[1], [0.; 2]);
            }
        }
    }

    #[test]
    fn opening_a_muted_shelf_leaves_both_banks_quiet() {
        let mut tone = Tone::default();
        tone.tune(Shelves::quadratic(48000., 0., 0.), 513);
        for _ in 0..513 {
            assert_eq!(tone.process([0.5, -0.25]), [0., 0.]);
        }
        tone.tune(Shelves::quadratic(48000., 1., 1.), 65);
        for _ in 0..64 {
            assert_eq!(tone.process([0.; 2]), [0.; 2]);
        }
        assert_ne!(tone.process([0.25, -0.125]), [0.; 2]);
    }
}
