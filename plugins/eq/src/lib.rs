//! EQ · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "EQ",
    "rseqeq",
    &[
        Parameter::new("Treble", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Lowpass", 1.0)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("TrebFrq", 0.4)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("BassFrq", 0.4)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("Hipass", 0.0)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("OutGain", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
    ],
);

use airwindows_dsp::strip::{Cuts, Filters, Tone};

#[derive(Default)]
struct State {
    channels: [Filters; 2],
    bank: usize,
    noise: noise::Stereo,
}

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[treble, mid, bass, lowpass, high, low, highpass, output] = params;
        let tone = Tone::new(rate, [treble, mid, bass], high, low);
        let cuts = Cuts::new(rate, lowpass, highpass, output);
        for channel in &mut self.channels {
            channel.prepare(&cuts, &tone, left.len());
        }
        for (l, r) in left.iter_mut().zip(right) {
            self.bank ^= 1;
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let channel = &mut self.channels[i];
                let reference = channel.eq.advance(input[i]);
                let mut sample = channel.highpass(input[i], self.bank, &cuts);
                if tone.active() {
                    sample = channel.eq.process(sample, reference, self.bank, &tone);
                }
                channel.lowpass(sample, self.bank, &cuts)
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
