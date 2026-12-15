//! Parametric · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, biquad, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Parametric",
    "rspara",
    &[
        Parameter::new("Tr Freq", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Tr Reso", 0.5),
        Parameter::new("HM Freq", 0.5),
        Parameter::new("HighMid", 0.5),
        Parameter::new("HM Reso", 0.5),
        Parameter::new("LM Freq", 0.5),
        Parameter::new("LowMid", 0.5),
        Parameter::new("LM Reso", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    bands: [Band; 3],
    noise: noise::Stereo,
}

#[derive(Default)]
struct Band {
    sections: [Section; 3],
}

#[derive(Default)]
struct Section {
    feed: f64,
    feedback: [f64; 2],
    history: [[f64; 2]; 2],
}

impl Section {
    fn tune(&mut self, k: f64, q: f64) {
        let norm = 1.0 / (1.0 + k / q + k * k);
        self.feed = k / q * norm;
        self.feedback = [2.0 * (k * k - 1.0) * norm, (1.0 - k / q + k * k) * norm];
    }

    fn filter(&mut self, frame: [f64; 2], drive: f64) -> [f64; 2] {
        std::array::from_fn(|ch| {
            let x = frame[ch];
            let feed = (self.feed * (1.0 + x * drive)).abs().min(1.0);
            let history = &mut self.history[ch];
            let output = x * feed + history[0];
            history[0] = history[1] - output * self.feedback[0];
            history[1] = x * -feed - output * self.feedback[1];
            biquad::bound_history::<16>(history, 0);
            output
        })
    }
}

struct Settings {
    drive: f64,
    level: f64,
}

impl Band {
    fn tune(&mut self, frequency: f64, drive: f64, resonance: f64) -> Settings {
        let q = 0.5 + drive * 0.5 + frequency.sqrt() - (1.0 - (1.0 - resonance).powf(2.0))
            + 0.5
            + drive * 0.5;
        let k = (std::f64::consts::PI * frequency).tan();
        for (section, ratio) in self
            .sections
            .iter_mut()
            .zip([1.93185165, 0.70710678, 0.51763809])
        {
            section.tune(k, q * ratio);
        }
        let level = drive * 2.0 - 1.0;
        Settings {
            drive,
            level: if level > 0.0 { level * 2.0 } else { level },
        }
    }

    fn process(&mut self, input: [f64; 2], settings: &Settings) -> [f64; 2] {
        let level = settings.level;
        let mut frame = input.map(|x| x * level.abs());
        for section in &mut self.sections {
            frame = section.filter(frame, settings.drive);
        }
        frame.map(|x| {
            if level > 1.0 {
                x * level * level
            } else {
                x * level
            }
        })
    }
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [high, treble, hq, mid, high_mid, mq, low, low_mid, lq, wet] = params.map(f64::from);
        let [a, b, c] = &mut self.bands;
        let treble = a.tune(
            ((high.powf(3.0) * 14500.0 + 1500.0) / rate).max(0.0001),
            treble,
            hq,
        );
        let upper = b.tune(
            ((mid.powf(3.0) * 6400.0 + 600.0) / rate).max(0.0001),
            high_mid,
            mq,
        );
        let lower = c.tune(
            ((low.powf(3.0) * 2200.0 + 20.0) / rate).max(0.00001),
            low_mid,
            lq,
        );
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let high = a.process(input, &treble);
            let mid = b.process(input, &upper);
            let low = c.process(input, &lower);
            let frame = std::array::from_fn(|i| input[i] + (high[i] + mid[i] + low[i]) * wet);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
