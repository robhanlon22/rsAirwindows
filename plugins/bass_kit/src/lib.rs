//! BassKit · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    bass::resonance::{Excitation, Octave, Oscillator, highpass, lowpass},
    math, noise,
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

#[derive(Default)]
struct State {
    drive: [f64; 2],
    highpass: [f64; 22],
    head: [f64; 3],
    head_cut: [f64; 2],
    sub_cut: f64,
    sub_filter: [f64; 2],
    sub: [f64; 3],
    output: [f64; 3],
    oscillator: Oscillator,
    octave: Octave,
    noise: noise::Stereo,
}

impl State {
    fn bass(&mut self, mono: f64, gain: f64, frequency: f64, cut: f64) -> (f64, f64) {
        let excitation = self.oscillator.advance(
            mono * 10.,
            self.noise.left,
            self.highpass
                .iter_mut()
                .chain(&mut self.head)
                .chain(&mut self.head_cut)
                .chain(std::iter::once(&mut self.sub_cut))
                .chain(&mut self.sub_filter)
                .chain(&mut self.sub)
                .chain(&mut self.output),
        );
        self.octave.track(mono);
        let drive = highpass(mono, &mut self.highpass, cut) * gain;
        let Some(excitation) = excitation else {
            return (0., 0.);
        };
        let head = excitation.resonate(&mut self.head, drive, frequency);
        let head = highpass(head, &mut self.head_cut, cut);
        (head, self.sub_bass(head, &excitation, frequency, cut))
    }

    fn sub_bass(&mut self, head: f64, excitation: &Excitation, frequency: f64, cut: f64) -> f64 {
        let mut sub = head - lowpass(&mut self.sub_cut, head, cut);
        for stage in &mut self.sub_filter {
            sub = lowpass(stage, sub, frequency);
        }
        sub = excitation.resonate(&mut self.sub, self.octave.rectify(sub), frequency);
        sub = lowpass(&mut self.output[0], sub, frequency);
        sub = lowpass(&mut self.output[1], sub, cut);
        lowpass(&mut self.output[2], sub, cut)
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, voice, bass, sub] = params.map(f64::from);
        let gain = drive * 0.1;
        let frequency = (voice * 0.1 + 0.02) / math::scale(rate);
        let cut = frequency / 44.1;
        let level = |x: f64| {
            let x = x * 2.0 - 1.0;
            x * x.abs()
        };
        let bass_gain = level(bass);
        let sub_gain = level(sub) * 4.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut mono = (input[0] + input[1]) / 2.0;
            for stage in &mut self.drive {
                mono = lowpass(stage, mono, frequency);
            }
            let (head, sub) = self.bass(mono, gain, frequency, cut);
            let frame = input.map(|x| x + head * bass_gain + sub * sub_gain);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
