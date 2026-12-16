//! ConsoleX2Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    console::{curve, strip::Pan, x2},
    math, noise, ramp,
};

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

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    tape: x2::Tape,
    eq: x2::Equalizer,
    detector: x2::Detector,
    pan: Pan,
    output: x2::Output,
}

impl Kernel<18> for State {
    fn reset(&mut self) {
        self.noise = noise::Stereo::default();
        self.tape.reset();
        self.eq = x2::Equalizer::default();
        self.detector = x2::Detector::default();
        self.pan = Pan::default();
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
            eq @ ..,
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
        self.eq.prepare(eq, sample_rate, left.len());
        let dynamics = x2::Dynamics::new(threshold, attack, release, gate, scale);
        self.output.prepare(lowpass, highpass, fader, scale);
        self.pan.set(pan);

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

            let filtered = self.output.filter(frame, ramp);
            let output = self
                .pan
                .apply(filtered, self.output.gain(ramp), ramp)
                .map(curve::power_encode);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
