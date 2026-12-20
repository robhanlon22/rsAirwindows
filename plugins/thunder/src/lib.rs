//! Thunder · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, linked, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 2>, metadata::METADATA);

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
        let timing =
            linked::pressure::Ballistics::new(f64::powf(1.28 - thunder, 5.) * 32768., overallscale);
        let eq: f64 = 0.0275 / sample_rate * 32000.0;

        // EQ is a time step. The makeup gain is dimensionless and must
        // stay fixed as the resonator takes more steps per second.
        let basstrim: f64 = 0.01 / (0.0275 / 44100. * 32000.) + 1.;
        let output_gain = f64::from(control_output_trim);

        let tone = Tone {
            amount: thunder,
            eq,
            trim: basstrim,
        };
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self
                .noise
                .high_gain_input(*l, *r)
                .map(|x| x * mu_makeup_gain);
            let low_l = self.sides[0].process(a, &tone, true);
            let low_r = self.sides[1].process(b, &tone, true);
            let mid = self.center.process(a + b, &tone, false);
            self.low = self.low * (1.0 - eq) + mid * eq;
            let left = a - low_l * thunder;
            let right = b - low_r * thunder;
            let peak = left.abs().max(right.abs());
            let gain = self.compressor.track_at(peak, threshold, timing).powf(2.0);
            let frame = [
                (left * gain + low_l * self.low.abs()) * output_gain,
                (right * gain + low_r * self.low.abs()) * output_gain,
            ];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
