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
    #[inline]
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

    #[inline]
    pub fn encode(&self, mut input: f64, low: &mut f64) -> f64 {
        if self.encode > 0.0 {
            input += log_highs(input, low, self.encode_freq) * self.encode;
        } else {
            *low = low_pass(*low, input, self.encode_freq);
        }
        input * self.drive
    }

    #[inline]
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
struct EmphasisBand {
    pole: crate::math::Lowpass,
    amount: f64,
}

impl EmphasisBand {
    #[inline]
    fn new(frequency: f64, amount: f64, rate: f64) -> Self {
        Self {
            pole: crate::math::Lowpass::new(frequency, rate),
            amount,
        }
    }
}

#[derive(Debug)]
pub struct Tilt {
    drive: f64,
    encode: EmphasisBand,
    decode: EmphasisBand,
    output_gain: f64,
    previous: crate::delay::AudioTap,
}

impl Tilt {
    #[inline]
    pub fn new(drive: f32, tilt: f32, shape: f32, output: f32, scale: f64) -> Self {
        Self::settings(drive, tilt, shape, output, 1., scale * 44100.)
    }

    /// ToTape9 divides the pole coefficients by the host rate ratio.
    /// Keep the grid at unity so the poles see no additional warping
    /// and both weighted pairs read the previous host sample.
    #[inline]
    pub fn native(drive: f32, tilt: f32, shape: f32, output: f32, scale: f64) -> Self {
        Self::settings(drive, tilt, shape, output, scale, 44100.)
    }

    fn settings(drive: f32, tilt: f32, shape: f32, output: f32, scale: f64, rate: f64) -> Self {
        let tilt = f64::from(tilt);
        let shape = f64::from(shape);
        Self {
            drive: input_gain(drive),
            encode: EmphasisBand::new((1. - shape) / scale, tilt * 2., rate),
            decode: EmphasisBand::new(shape / scale, ((1. - tilt) * -2.).max(-1.), rate),
            previous: crate::delay::AudioGrid::new(rate).tap(1),
            output_gain: f64::from(output) * 2.0,
        }
    }

    /// ToTape9Mono repeats this gain after hysteresis.
    #[inline]
    pub fn input_gain(&self) -> f64 {
        self.drive
    }

    #[inline]
    pub fn encode(&self, input: f64, state: &mut Emphasis) -> f64 {
        state.process(
            input * self.drive,
            &self.encode,
            &self.previous,
            [2.848, 1.152],
        )
    }

    #[inline]
    pub fn decode(&self, input: f64, state: &mut Emphasis) -> f64 {
        state.process(input, &self.decode, &self.previous, [2.628, 1.372]) * self.output_gain
    }
}

/// ToTape7 uses a static logarithmic curve on the isolated high band.
#[inline]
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
    previous: [f64; 8],
    gain: f64,
}

impl Default for Emphasis {
    fn default() -> Self {
        Self {
            low: 0.0,
            previous: [0.; 8],
            gain: 1.0,
        }
    }
}

impl Emphasis {
    #[inline]
    fn process(
        &mut self,
        input: f64,
        band: &EmphasisBand,
        tap: &crate::delay::AudioTap,
        weights: [f64; 2],
    ) -> f64 {
        // The two poles see the same clock. The weighted pair must also
        // span one 44.1 kHz instant when Dubly3 runs at the host rate.
        let high = input - band.pole.process(&mut self.low, input);
        self.low = crate::noise::flush_tiny(self.low);
        self.previous.copy_within(..7, 1);
        self.previous[0] = high * weights[1];
        let weighted = (high * weights[0] + tap.read(|i| self.previous[i])).clamp(-1., 1.);
        let mut gain = weighted.abs();
        if gain > 0.0 {
            let adjustment = log_magnitude(gain);
            if adjustment > 0.0 {
                gain /= adjustment;
            }
            // A closed highpass still releases its signal memory. Its
            // multiplier is a held level and must keep its original value.
            let adjust = band.pole.follow(&mut self.gain, gain);
            input + weighted * adjust * band.amount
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
        let tilt = Tilt::new(0.5, 0.5, 0.9, 0.5, 1.);
        tilt.encode(0.7, &mut dynamic);
        log_highs(0.7, &mut low, 0.1);
        for _ in 0..16384 {
            tilt.encode(0., &mut dynamic);
            log_highs(0.0, &mut low, 0.1);
        }
        assert_eq!([low, dynamic.low], [0.; 2]);
        assert_eq!(dynamic.previous, [0.; 8]);
    }
}
