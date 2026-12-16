//! ConsoleHPre · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    console::{h, x2},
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
    eq: h::Equalizer,
    detectors: [x2::Detector; 2],
    output: x2::Output,
}

impl Kernel<25> for State {
    fn reset(&mut self) {
        self.noise = Default::default();
        self.tape.reset();
        self.eq = Default::default();
        self.detectors = Default::default();
        self.output = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 25],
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
            fader,
        ] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let tape = x2::TapeSettings::new(trim, more, scale);
        self.eq.prepare(eq, sample_rate, left.len());
        let dynamics = x2::Dynamics::new(threshold, attack, release, gate, scale);
        self.output.prepare(lowpass, highpass, fader, scale);

        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.tape.process(self.noise.input(*l, *r), &tape);
            let frame = self.eq.process(input, [*l, *r], &dynamics);
            // ConsoleH keeps the detector running on the tape signal even at bypass.
            let compressed = std::array::from_fn(|ch| {
                let gain = self.detectors[ch].gain(input[ch].abs(), &dynamics);
                frame[ch] * gain
            });
            let output = self.output.preamp(compressed, ramp);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
