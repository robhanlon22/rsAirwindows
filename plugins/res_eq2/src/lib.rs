//! ResEQ2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug)]
struct State {
    mpk_l: Box<[f64]>,
    mpk_r: Box<[f64]>,
    f: [f64; 66],
    prevfreq_m_peak: f64,
    prevamount_m_peak: f64,
    mpc: i32,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mpk_l: vec![0.0; 2005].into_boxed_slice(),
            mpk_r: vec![0.0; 2005].into_boxed_slice(),
            f: [0.0; 66],
            prevfreq_m_peak: -1.0,
            prevamount_m_peak: -1.0,
            mpc: 1,
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    fn tune(&mut self, frequency: f64, amount: f64) -> usize {
        let count = (amount * 63.0 + 1.0) as usize;
        if frequency != self.prevfreq_m_peak || amount != self.prevamount_m_peak {
            for (i, weight) in self.f[..count].iter_mut().enumerate() {
                let phase = i as f64 * frequency;
                let wave = if phase < std::f64::consts::FRAC_PI_4 {
                    (phase * 4.0).sin()
                } else {
                    phase.cos()
                };
                let window =
                    ((count - i) as f64 / count as f64 * std::f64::consts::FRAC_PI_2).sin();
                *weight = wave * frequency * window;
            }
            self.prevfreq_m_peak = frequency;
            self.prevamount_m_peak = amount;
        }
        count
    }
}

fn convolve(line: &[f64], write: usize, taps: &[f64], stride: usize) -> f64 {
    let weight = [1.0, 0.5, 0.333, 0.25][stride - 1];
    let mut peak = 0.0;
    for (i, &tap) in taps.iter().enumerate() {
        let delay = i * stride;
        for offset in 0..stride {
            let position = write + offset;
            let read = if position > delay {
                position - delay
            } else {
                position + 2001 - delay
            };
            peak += line[read] * tap * weight;
        }
    }
    peak
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.mpk_l.fill(0.0);
        self.mpk_r.fill(0.0);
        self.f = [0.0; 66];
        self.prevfreq_m_peak = -1.0;
        self.prevamount_m_peak = -1.0;
        self.mpc = 1;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [sweep, boost] = params.map(f64::from);
        let stride = math::scale(sample_rate).floor().clamp(1.0, 4.0) as usize;
        let frequency = (sweep + 0.15).powf(3.0);
        let amount = boost.powf(2.0);
        let count = self.tune(frequency, amount);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            self.mpc = self.mpc % 2001 + 1;
            let write = self.mpc as usize;
            let mut lines = [&mut self.mpk_l, &mut self.mpk_r];
            let frame = std::array::from_fn(|ch| {
                lines[ch][write] = input[ch];
                let peak = convolve(lines[ch], write, &self.f[..count], stride);
                peak * amount + input[ch] * (1.5 - amount).min(1.0)
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
