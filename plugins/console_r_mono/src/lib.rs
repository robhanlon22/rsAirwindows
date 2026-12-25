//! ConsoleRMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel, Precision,
    console::r::{Block, Processor},
    noise,
};

type Continuous<T> =
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Serial<T, 17, 48000>, 17, 1>;

airwindows_dsp::plugin!(
    paired,
    Continuous<State>,
    metadata::METADATA,
    Continuous<State<2>>; editor = airwindows_editor::EDITOR
);

#[derive(Debug)]
struct State<const N: usize = 1> {
    strip: Processor<N, N>,
    seeds: [u32; N],
}

impl<const N: usize> Default for State<N> {
    fn default() -> Self {
        Self {
            strip: Processor::default(),
            seeds: [123_456_789; N],
        }
    }
}

impl<const N: usize> State<N> {
    fn process(&mut self, rate: f64, params: &[f32; 17], mut audio: [&mut [f64]; N]) {
        let [controls @ .., fader] = params;
        let block = Block::new(rate, controls, [f64::from(*fader).powf(2.0); N]);
        for i in 0..audio[0].len() {
            let x =
                std::array::from_fn(|ch| noise::high_gain_denormal(audio[ch][i], self.seeds[ch]));
            let output = self.strip.process(x, &block);
            // The mono processor dithers at both host precisions.
            for ((samples, seed), value) in audio.iter_mut().zip(&mut self.seeds).zip(output) {
                samples[i] = value;
                noise::xorshift(seed);
                noise::dither(&mut samples[i], *seed, 3.553e-44);
            }
        }
    }
}

impl MonoKernel<17> for State {
    const GROUP_TICKS: bool = true;
    fn render_mono(&mut self, _: Precision, rate: f64, params: &[f32; 17], samples: &mut [f64]) {
        self.process(rate, params, [samples]);
    }
}

impl airwindows_dsp::Kernel<17> for State<2> {
    const GROUP_TICKS: bool = true;
    fn render(
        &mut self,
        _: Precision,
        rate: f64,
        params: &[f32; 17],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process(rate, params, [left, right]);
    }
}

#[test]
fn shared_clock_matches_two_independent_mono_processors() {
    let separate = airwindows_dsp::Descriptor::mono::<Continuous<State>, 17>(metadata::METADATA);
    for rate in [44100., 48000., 47952.048, 96000., 192000.] {
        let mut paired = (DESCRIPTOR.activate)(rate);
        let mut mono = (separate.activate)(rate);
        for single in [false, true] {
            paired.reset();
            mono.reset();
            let mut params: [f32; 17] = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
            for block in 0..128 {
                if (10..72).contains(&block) {
                    for (i, control) in params.iter_mut().enumerate() {
                        *control = ((block * 13 + i * 7) % 31) as f32 / 30.;
                    }
                    params[1] = 0.;
                    params[3] = 0.85;
                }
                let mut l: [f64; 32] =
                    std::array::from_fn(|i| if i == 0 { 3. } else { (i as f64 * 0.21).sin() });
                let mut r = [0.; 32];
                if block % 7 == 0 {
                    r[11] = -0.001;
                }
                let (mut a, mut b) = (l, r);
                if single {
                    paired.process_f32(rate, &params, &mut l, &mut r);
                    mono.process_f32(rate, &params, &mut a, &mut b);
                } else {
                    paired.process(rate, &params, &mut l, &mut r);
                    mono.process(rate, &params, &mut a, &mut b);
                }
                assert_eq!(
                    l.map(f64::to_bits),
                    a.map(f64::to_bits),
                    "left at {rate} block {block}"
                );
                assert_eq!(
                    r.map(f64::to_bits),
                    b.map(f64::to_bits),
                    "right at {rate} block {block}"
                );
            }
        }
    }
}
