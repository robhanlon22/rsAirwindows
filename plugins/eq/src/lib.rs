//! EQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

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
