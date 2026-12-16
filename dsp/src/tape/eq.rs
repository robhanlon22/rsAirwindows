//! Encode and decode controls, evaluated once per block.
//! The static curve applies input gain after encoding. The dynamic one
//! applies it before encoding and trims after decoding.

use super::low_pass;

fn input_gain(drive: f32) -> f64 {
    (f64::from(drive) * 2.0).powf(2.0)
}

#[derive(Debug)]
pub struct LogCurve {
    drive: f64,
    encode: f64,
    decode: f64,
    encode_freq: f64,
    decode_freq: f64,
}

impl LogCurve {
    pub fn new(
        enc_amount: f32,
        enc_freq: f32,
        drive: f32,
        dec_amount: f32,
        dec_freq: f32,
        scale: f64,
    ) -> Self {
        Self {
            drive: input_gain(drive),
            encode: f64::from(enc_amount).powf(3.0) * 0.105468,
            decode: f64::from(dec_amount).powf(3.0) * 0.109744,
            encode_freq: f64::from(enc_freq) / scale,
            decode_freq: f64::from(dec_freq) / scale,
        }
    }

    pub fn encode(&self, mut input: f64, low: &mut f64) -> f64 {
        if self.encode > 0.0 {
            input += log_highs(input, low, self.encode_freq) * self.encode;
        } else {
            *low = low_pass(*low, input, self.encode_freq);
        }
        input * self.drive
    }

    pub fn decode(&self, mut input: f64, low: &mut f64) -> f64 {
        if self.decode > 0.0 {
            input -= log_highs(input, low, self.decode_freq) * self.decode;
        } else {
            *low = low_pass(*low, input, self.decode_freq);
        }
        input
    }
}

#[derive(Debug)]
pub struct Tilt {
    drive: f64,
    encode: f64,
    decode: f64,
    encode_freq: f64,
    decode_freq: f64,
    output_gain: f64,
}

impl Tilt {
    pub fn new(drive: f32, tilt: f32, shape: f32, output: f32, scale: f64) -> Self {
        Self {
            drive: input_gain(drive),
            encode: f64::from(tilt) * 2.0,
            decode: ((1.0 - f64::from(tilt)) * -2.0).max(-1.0),
            encode_freq: (1.0 - f64::from(shape)) / scale,
            decode_freq: f64::from(shape) / scale,
            output_gain: f64::from(output) * 2.0,
        }
    }

    pub fn encode(&self, input: f64, state: &mut Emphasis) -> f64 {
        state.encode(input * self.drive, self.encode_freq, self.encode)
    }

    pub fn decode(&self, input: f64, state: &mut Emphasis) -> f64 {
        state.decode(input, self.decode_freq, self.decode) * self.output_gain
    }
}

/// ToTape7 uses a static logarithmic curve on the isolated high band.
pub fn log_highs(input: f64, low: &mut f64, frequency: f64) -> f64 {
    *low = low_pass(*low, input, frequency);
    let high = (input - *low).clamp(-1.0, 1.0);
    log_magnitude(high.abs()).copysign(high)
}

fn log_magnitude(value: f64) -> f64 {
    (1.0 + 255.0 * value).ln() / 2.40823996531
}

/// Dubly3 and ToTape8–9 track the logarithmic gain separately on encode and decode.
#[derive(Debug)]
pub struct Emphasis {
    low: f64,
    previous: f64,
    gain: f64,
}

impl Default for Emphasis {
    fn default() -> Self {
        Self {
            low: 0.0,
            previous: 0.0,
            gain: 1.0,
        }
    }
}

impl Emphasis {
    fn encode(&mut self, input: f64, frequency: f64, amount: f64) -> f64 {
        self.process(input, frequency, amount, 2.848, 1.152)
    }

    fn decode(&mut self, input: f64, frequency: f64, amount: f64) -> f64 {
        self.process(input, frequency, amount, 2.628, 1.372)
    }

    fn process(
        &mut self,
        input: f64,
        frequency: f64,
        amount: f64,
        current_weight: f64,
        delayed_weight: f64,
    ) -> f64 {
        // At either Shape endpoint the closed filter must forget its
        // sample. Its gain is a multiplier, so the held gain can stay.
        self.low = low_pass(self.low, input, frequency);
        let high = input - self.low;
        let weighted = (high * current_weight + self.previous).clamp(-1.0, 1.0);
        self.previous = high * delayed_weight;
        let mut gain = weighted.abs();
        if gain > 0.0 {
            let adjustment = log_magnitude(gain);
            if adjustment > 0.0 {
                gain /= adjustment;
            }
            self.gain = self.gain * (1.0 - frequency) + gain * frequency;
            input + weighted * self.gain * amount
        } else {
            input
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_drive_clears_the_emphasis_memories() {
        let mut dynamic = Emphasis::default();
        let mut low = 0.0;
        dynamic.encode(0.7, 0.1, 1.0);
        log_highs(0.7, &mut low, 0.1);
        for _ in 0..16384 {
            dynamic.encode(0.0, 0.1, 1.0);
            log_highs(0.0, &mut low, 0.1);
        }
        assert_eq!([low, dynamic.low, dynamic.previous], [0.0; 3]);
    }
}
