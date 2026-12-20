//! EQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Tapered<State, 8, 3, 44100, true, State>,
        8,
        0b10111111,
        airwindows_dsp::ramp::Reversible<0b10001000>,
    >,
    metadata::METADATA
);

use airwindows_dsp::strip::{Cuts, Filters, Tone};

#[derive(Default)]
struct State {
    filters: Filters,
    silence: airwindows_dsp::stages::StereoSilence,
    bank: usize,
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Direct<8> for State {
    fn direct(input: [f64; 2], params: &[f32; 8]) -> [f64; 2] {
        let gain = 10f64.powf((f64::from(params[7]) * 36. - 18.) / 20.);
        input.map(|x| x * gain)
    }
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
        let channels = self
            .filters
            .prepare(&cuts, &tone, self.bank, left.len(), quiet);
        for (l, r) in left.iter_mut().zip(right) {
            self.bank ^= 1;
            let input = self.noise.high_gain_input(*l, *r);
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

#[test]
fn lowpass_can_miss_the_same_bank_across_many_short_gaps() {
    for precision in [Precision::Single, Precision::Double] {
        let mut eq = State::default();
        let mut render = |lowpass, l: &mut [f64], r: &mut [f64]| {
            let params = [0.5, 0.5, 0.5, lowpass, 0.4, 0.4, 0., 0.5];
            eq.render(precision, 44100., &params, l, r);
        };
        render(0., &mut [0.125; 1024], &mut [-0.125; 1024]);
        for _ in 0..4096 {
            render(1., &mut [1e-5], &mut [-0.125]);
            render(0., &mut [1e-5], &mut [-0.125]);
        }
        let mut l = [1e-5; 8];
        let mut r = [-0.125; 8];
        render(0., &mut l, &mut r);
        for (x, y) in l.into_iter().zip(r) {
            assert!(
                (x - 1e-5).abs() < 1e-9 && (y + 0.125).abs() < 1e-7,
                "{x}, {y}"
            );
        }
    }
}
