//! ConsoleX3Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{MonoKernel, Precision, console::x3::Strip, noise};

type Processor<T> = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Serial<T, 21, 96000>,
    21,
    0b10100011100011110000,
>;

airwindows_dsp::plugin!(
    paired,
    Processor<State>,
    metadata::METADATA,
    Processor<State<2>>; editor = airwindows_editor::EDITOR
);

const INITIAL_SEED: u32 = 123_456_789;

// The coefficient clock and converter are shared. Each side has its own
// compressor, filters, tape, dither and silence history.
struct State<const N: usize = 1> {
    strip: Strip<N, N>,
    seeds: [u32; N],
}
impl<const N: usize> Default for State<N> {
    fn default() -> Self {
        Self {
            strip: Default::default(),
            seeds: [INITIAL_SEED; N],
        }
    }
}

impl<const N: usize> State<N> {
    fn clear(&mut self) {
        self.strip.reset();
        self.seeds = [INITIAL_SEED; N];
    }
    fn process(&mut self, rate: f64, params: &[f32; 21], mut audio: [&mut [f64]; N]) {
        let [controls @ .., fader] = *params;
        let settings = self.strip.prepare(
            rate,
            &controls,
            [f64::from(fader).powf(2.0); 2],
            audio.each_ref().map(|x| &x[..]),
        );
        let mut start = 0;
        while start + 2 <= audio[0].len() {
            self.group::<2>(&settings, &mut audio, start);
            start += 2;
        }
        if start < audio[0].len() {
            self.group::<1>(&settings, &mut audio, start);
        }
    }

    #[inline]
    fn group<const B: usize>(
        &mut self,
        settings: &airwindows_dsp::console::x3::Settings,
        audio: &mut [&mut [f64]; N],
        start: usize,
    ) {
        // Guard each tick with its current seed, then retain that tick's
        // next draw for the tiny dither applied in both host formats.
        let mut draws = [[0; N]; B];
        let input: [_; B] = std::array::from_fn(|i| {
            std::array::from_fn(|ch| {
                let x = noise::high_gain_denormal(audio[ch][start + i], self.seeds[ch]);
                noise::xorshift(&mut self.seeds[ch]);
                draws[i][ch] = self.seeds[ch];
                x
            })
        });
        for (i, frame) in self.strip.group(input, settings).into_iter().enumerate() {
            for ((samples, seed), value) in audio.iter_mut().zip(draws[i]).zip(frame) {
                samples[start + i] = value;
                noise::dither(&mut samples[start + i], seed, 3.553e-44);
            }
        }
    }
}

impl MonoKernel<21> for State {
    const GROUP_TICKS: bool = true;

    fn reset(&mut self) {
        self.clear();
    }
    fn render_mono(&mut self, _: Precision, rate: f64, params: &[f32; 21], samples: &mut [f64]) {
        self.process(rate, params, [samples]);
    }
}

impl airwindows_dsp::Kernel<21> for State<2> {
    const GROUP_TICKS: bool = true;

    fn reset(&mut self) {
        self.clear();
    }
    fn render(
        &mut self,
        _: Precision,
        rate: f64,
        params: &[f32; 21],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process(rate, params, [left, right]);
    }
}

#[test]
fn shared_clock_matches_two_independent_mono_processors() {
    let separate = airwindows_dsp::Descriptor::mono::<Processor<State>, 21>(metadata::METADATA);
    for rate in [44100., 48000., 47952.048, 96000., 192000.] {
        let mut paired = (DESCRIPTOR.activate)(rate);
        let mut mono = (separate.activate)(rate);
        for single in [false, true] {
            paired.reset();
            mono.reset();
            let mut params: [f32; 21] = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
            for block in 0..128 {
                if (10..72).contains(&block) {
                    for (i, control) in params.iter_mut().enumerate() {
                        *control = ((block * 13 + i * 7) % 31) as f32 / 30.;
                    }
                    params[8] = 0.2;
                    params[11] = 1.;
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
