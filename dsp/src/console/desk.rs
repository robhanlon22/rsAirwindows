//! Desk-family slew saturation.
use crate::clip::SINE_LIMIT;

#[derive(Debug)]
pub struct Response {
    gain: f64,
    slew: f64,
    comb: f64,
    balance: f64,
}

impl Response {
    pub fn new(scale: f64, gain: f64, slew: f64, comb: f64) -> Self {
        Self {
            gain,
            slew: slew * scale,
            comb: comb * scale,
            balance: 0.0001 / scale,
        }
    }
}

#[derive(Debug, Default)]
pub struct Desk {
    last: f64,
    output: f64,
    slew: f64,
}

fn saturate(x: f64) -> f64 {
    let value = if x.abs() > SINE_LIMIT {
        1.0
    } else {
        x.abs().sin()
    };
    if x > 0.0 { value } else { -value }
}

impl Desk {
    pub fn process(&mut self, dry: f64, sample: f64, response: &Response) -> f64 {
        let slew = saturate((sample - self.last) * response.slew) / response.slew;
        self.last = sample;
        self.output = self.output * (1.0 - response.balance) + sample * response.balance + slew;
        let comb = (dry * sample).abs().min(1.0);
        let mixed = self.output - self.slew * comb * response.comb;
        self.slew = slew;
        saturate(mixed * response.gain) / response.gain
    }
}
