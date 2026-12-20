//! Interleaved treble and bass shelves.
use super::integrator::{Stereo, Tuning};

/// The two alternating banks have independent memories. A one-frame
/// shelf edit must only adjust the gain trajectory of the bank that
/// processed it. Each bank therefore advances at half the design rate.
pub type Smoothed<T> = crate::resample::Calibrated<T, 2, T, 44100, ShelfMotion>;

/// DubPlate2 encodes the input before either shelf. The first control
/// is a shared drive, the following two belong to alternating filters.
pub type Cutter<T> = crate::resample::Calibrated<T, 3, (), 44100, ShelfBanks>;

#[derive(Debug, Default)]
pub struct ShelfMotion {
    banks: ShelfBanks,
    full_band: crate::ramp::Gains<2>,
}

#[derive(Debug, Default)]
pub struct ShelfBanks {
    ramps: [ShelfRamp; 2],
    phase: usize,
}

impl ShelfBanks {
    fn follow(&mut self, p: [f32; 2], wide: bool) -> [f32; 2] {
        let bank = &mut self.ramps[self.phase];
        self.phase ^= 1;
        bank.follow(p, wide)
    }
}

impl crate::resample::Routing<3> for ShelfBanks {
    const PER_TICK: bool = true;
    fn controls(&mut self, [drive, treble, bass]: [f32; 3]) -> [f32; 3] {
        let [treble, bass] = self.follow([treble, bass], false);
        [drive, treble, bass]
    }
}

#[derive(Debug, Default)]
struct ShelfRamp {
    gains: crate::ramp::Gains<2>,
    previous: [f32; 2],
}
impl ShelfRamp {
    fn follow(&mut self, p: [f32; 2], wide: bool) -> [f32; 2] {
        for (i, target) in p.iter().enumerate() {
            // On a large cut release the previous +24 dB setting
            // before it can amplify the ringing of that crossover.
            if wide && self.previous[i] - target > 0.125 {
                self.gains.remap(i, |v| v.min(f64::from(*target) + 0.125));
            }
        }
        self.previous = p;
        self.gains
            .follow(p.map(f64::from), 22050.)
            .map(|v| v as f32)
    }
}

impl crate::resample::Routing<2> for ShelfMotion {
    const PER_TICK: bool = true;
    fn controls(&mut self, p: [f32; 2]) -> [f32; 2] {
        self.banks.follow(p, true)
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
            let gain = self.full_band.follow(p.map(f64::from), rate);
            R::direct(input, &gain.map(|v| v as f32))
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
