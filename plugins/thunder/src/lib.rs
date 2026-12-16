//! Thunder · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, linked, math, noise};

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

#[derive(Default)]
struct Bass {
    gate: f64,
    resonator: f64,
    low: f64,
}
impl Bass {
    fn process(&mut self, x: f64, tone: &Tone, side: bool) -> f64 {
        let block = tone.eq / 300.0;
        self.resonator += x * tone.eq * tone.amount;
        math::cubic_feedback(&mut self.resonator, tone.eq);
        if side {
            // Each side follows its signed sample. The center has no DC gate.
            self.gate = if self.gate < x.abs() {
                x
            } else {
                self.gate - block
            };
            if self.resonator > self.gate {
                self.resonator -= block;
            }
            if self.resonator < -self.gate {
                self.resonator += block;
            }
        }
        self.low = self.low * (1.0 - tone.eq) + self.resonator * tone.trim * tone.eq;
        self.low
    }
}
struct Tone {
    amount: f64,
    eq: f64,
    trim: f64,
}
#[derive(Default)]
struct State {
    sides: [Bass; 2],
    center: Bass,
    low: f64,
    compressor: linked::pressure::Envelope,
    noise: noise::Stereo,
}
impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_thunder, control_output_trim] = params;
        let overallscale = math::scale(sample_rate);
        let thunder = f64::from(control_thunder) * 0.4;
        let mut threshold: f64 = 1.0 - thunder * 2.0;
        if threshold < 0.01 {
            threshold = 0.01;
        }
        let mu_makeup_gain: f64 = 1.0 / threshold;
        let mut release = f64::powf(1.28 - thunder, 5.0) * 32768.0;
        release /= overallscale;
        let fastest = f64::sqrt(release);
        let eq: f64 = 0.0275 / sample_rate * 32000.0;

        let basstrim: f64 = 0.01 / eq + 1.0;
        let output_gain = f64::from(control_output_trim);

        let tone = Tone {
            amount: thunder,
            eq,
            trim: basstrim,
        };
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r).map(|x| x * mu_makeup_gain);
            let low_l = self.sides[0].process(a, &tone, true);
            let low_r = self.sides[1].process(b, &tone, true);
            let mid = self.center.process(a + b, &tone, false);
            self.low = self.low * (1.0 - eq) + mid * eq;
            let left = a - low_l * thunder;
            let right = b - low_r * thunder;
            let peak = left.abs().max(right.abs());
            let gain = self
                .compressor
                .track(peak, threshold, release, fastest)
                .powf(2.0);
            let frame = [
                (left * gain + low_l * self.low.abs()) * output_gain,
                (right * gain + low_r * self.low.abs()) * output_gain,
            ];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
