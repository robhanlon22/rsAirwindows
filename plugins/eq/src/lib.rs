//! EQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::strip::{Cuts, Filters, Tone};

#[derive(Default)]
struct State {
    filters: Filters,
    silence: airwindows_dsp::stages::StereoSilence,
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
        let quiet = self.silence.count_block([left, right]);
        let channels = self.filters.prepare(&cuts, &tone, left.len(), quiet);
        for (l, r) in left.iter_mut().zip(right) {
            self.bank ^= 1;
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let channel = &mut channels[i];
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
