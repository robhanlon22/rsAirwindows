//! ContentHideD · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug)]
struct State {
    demotimer: f64,
    phase: f64,
    rate: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            demotimer: 0.0,
            phase: 0.,
            rate: 0.,
            fpd: noise::Stereo::default().left,
        }
    }
}

impl State {
    fn next_gain(&mut self, rate: f64) -> f64 {
        // The next random duration depends on every skipped RNG draw.
        // Start the design sequence at t=0 and evaluate the fade at the
        // fractional position between draws.
        let tick = self.phase >= 0.;
        if tick {
            self.demotimer -= 1.;
            self.phase -= rate;
        }
        let timer = self.demotimer - (self.phase + rate) / rate;
        self.phase += 44100.;
        let duck = if timer < 441.0 {
            1.0 - timer / 441.0
        } else if timer > 44100.0 {
            (timer - 44100.0) / 441.0
        } else {
            0.0
        };
        if self.demotimer < 1.0 || self.demotimer > 441000.0 {
            let random = f64::from(self.fpd) / noise::UINT_MAX;
            self.demotimer = 100000.0 * (random + 2.0);
        }
        if tick {
            noise::xorshift(&mut self.fpd);
        }
        ((1.0 - duck.min(1.0)) * 1.57).sin()
    }
}
impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if self.rate != sample_rate {
            if self.rate != 0. {
                self.phase *= sample_rate / self.rate;
            }
            self.rate = sample_rate;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let gain = self.next_gain(sample_rate);
            *l *= gain;
            *r *= gain;
        }
    }
}
