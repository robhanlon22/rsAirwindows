//! Input amplifier common to Mackity and MackEQ.
use super::{Lowpass, channel, mackity_gain, mackity_saturate};

const HZ: f64 = 19_160.;
const Q: [f64; 2] = [0.431684981684982, 1.1582298];

mod bandwidth;
pub use bandwidth::Bandwidth;

/// The shared squared input gain reaches unity at 10% travel.
pub const INPUT_TRIM: crate::Parameter =
    crate::Parameter::new("Input Trim", 0.1).gain_db(100.0, 2.0);

#[derive(Debug, Default)]
pub struct Input {
    pre: Lowpass,
    post: Lowpass,
    low: [f64; 2],
    dc: [f64; 2],
}

#[derive(Debug)]
pub struct Drive {
    gain: f64,
    bass: f64,
    dc: f64,
}

fn highpass(input: [f64; 2], bass: &mut [f64; 2], amount: f64) -> [f64; 2] {
    std::array::from_fn(|i| {
        if bass[i].abs() < 1.18e-37 {
            bass[i] = 0.0;
        }
        channel::highpass(input[i], &mut bass[i], amount)
    })
}

impl Input {
    pub fn tune(&mut self, drive: f32, rate: f64) -> Drive {
        let scale = crate::math::scale(rate);
        let cutoff = HZ / rate;
        self.pre.tune(cutoff, Q[0]);
        self.post.tune(cutoff, Q[1]);
        Drive {
            gain: mackity_gain(f64::from(drive)),
            bass: 0.001860867 / scale,
            dc: 0.000287496 / scale,
        }
    }
    #[inline]
    pub fn process(&mut self, input: [f64; 2], drive: &Drive) -> [f64; 2] {
        let high = highpass(input, &mut self.low, drive.bass);
        let driven = self.pre.filter(high.map(|x| x * drive.gain));
        let shaped = self.post.filter(driven.map(mackity_saturate));
        highpass(shaped, &mut self.dc, drive.dc)
    }
}
