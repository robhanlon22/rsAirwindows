//! ConsoleX2Channel · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console::x2, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleX2Channel",
    "rscx2c",
    &[
        Parameter::new("Trim", 0.25).curve(|x| (x * 4.0).trunc()),
        Parameter::new("More", 0.0),
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("HighF", 0.5).unit("freq"),
        Parameter::new("HMidF", 0.5),
        Parameter::new("LMidF", 0.5),
        Parameter::new("BassF", 0.5),
        Parameter::new("Thresh", 1.0).unit("dyn"),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Lowpass", 1.0).unit("fltr"),
        Parameter::new("Hipass", 0.0),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    tape: x2::Tape,
    eq: x2::Equalizer,
    detector: x2::Detector,
    pan: f64,
    output: x2::Output,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: noise::Stereo::default(),
            tape: x2::Tape::default(),
            eq: x2::Equalizer::default(),
            detector: x2::Detector::default(),
            pan: 0.5,
            output: x2::Output::default(),
        }
    }
}

fn encode(x: f64) -> f64 {
    if x.abs() > 1.0 {
        x.signum()
    } else if x > 0.0 {
        -((-x).ln_1p() * 1.618033988749895).exp_m1()
    } else if x < 0.0 {
        (x.ln_1p() * 1.618033988749895).exp_m1()
    } else {
        x
    }
}

impl Kernel<18> for State {
    fn reset(&mut self) {
        self.noise = noise::Stereo::default();
        self.tape.reset();
        self.eq = x2::Equalizer::default();
        self.detector = x2::Detector::default();
        self.pan = 0.5;
        self.output = x2::Output::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 18],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [
            trim,
            more,
            high,
            high_mid,
            low_mid,
            bass,
            high_f,
            high_mid_f,
            low_mid_f,
            bass_f,
            threshold,
            attack,
            release,
            gate,
            lowpass,
            highpass,
            pan,
            fader,
        ] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let tape = x2::TapeSettings::new(trim, more, scale);
        self.eq.tune(
            [high, high_mid, low_mid, bass],
            [high_f, high_mid_f, low_mid_f, bass_f],
            sample_rate,
        );
        let dynamics = x2::Dynamics::new(threshold, attack, release, gate, scale);
        self.output.prepare(lowpass, highpass, fader, scale);
        let previous_pan = std::mem::replace(&mut self.pan, pan * 1.57079633);

        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.tape.process(self.noise.input(*l, *r), &tape);
            let mut frame = self.eq.process(input);

            // Channel links the detector and pauses its clock on bypass.
            if dynamics.enabled() {
                let peak = frame[0].abs().max(frame[1].abs());
                let gain = self.detector.gain(peak, &dynamics);
                frame = frame.map(|x| dynamics.boost(x) * gain);
            } else {
                self.detector.clear_sum();
            }

            let [left, right] = self.output.filter(frame, ramp);
            let angle = ramp.between(previous_pan, self.pan);
            let gain = self.output.gain(ramp);
            let output = [
                encode(left * (1.57079633 - angle).sin() * gain),
                encode(right * angle.sin() * gain),
            ];
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
