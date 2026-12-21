//! BeziCompMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, MonoKernel, Precision, Preparation,
    bezi::{Compression, TimedEnvelopes},
    clip::TimedClipOnly2,
    noise, ramp,
};

type Processor<T> = ramp::Continuous<T, 3, { u64::MAX }, ramp::Reversible<0b010>>;

airwindows_dsp::plugin!(
    paired,
    Processor<State>,
    metadata::METADATA,
    Processor<State<2>>
);

#[derive(Debug)]
struct State<const N: usize = 1> {
    envelope: TimedEnvelopes<N>,
    clips: [TimedClipOnly2; N],
    seeds: [u32; N],
}

const SEED: u32 = 123_456_789;

impl<const N: usize> Default for State<N> {
    fn default() -> Self {
        Self::new(Preparation::default())
    }
}

impl<const N: usize> State<N> {
    fn new(c: Preparation) -> Self {
        Self {
            envelope: TimedEnvelopes::prepared(c),
            clips: [TimedClipOnly2::default(); N],
            seeds: [SEED; N],
        }
    }
    fn clear(&mut self) {
        self.envelope.reset();
        self.clips = [TimedClipOnly2::default(); N];
        self.seeds = [SEED; N];
    }
    fn process(&mut self, rate: f64, params: &[f32; 3], mut samples: [&mut [f64]; N]) {
        let settings = Compression::new(*params, rate);
        for clip in &mut self.clips {
            clip.prepare(rate);
        }
        for i in 0..samples[0].len() {
            let dry: [f64; N] =
                std::array::from_fn(|ch| noise::denormal(samples[ch][i], self.seeds[ch]));
            let compressed = self.envelope.frame(dry, &settings);
            // BeziCompMono applies float dither in both precision modes.
            for (ch, lane) in samples.iter_mut().enumerate() {
                let mut output = self.clips[ch].process(compressed[ch]);
                noise::xorshift(&mut self.seeds[ch]);
                noise::dither(&mut output, self.seeds[ch], 5.5e-36);
                lane[i] = output;
            }
        }
    }
}

impl MonoKernel<3> for State {
    fn prepared(c: Preparation) -> Self {
        Self::new(c)
    }
    fn reset(&mut self) {
        self.clear();
    }
    fn render_mono(&mut self, _: Precision, rate: f64, params: &[f32; 3], samples: &mut [f64]) {
        self.process(rate, params, [samples]);
    }
}

impl Kernel<3> for State<2> {
    fn prepared(c: Preparation) -> Self {
        Self::new(c)
    }
    fn reset(&mut self) {
        self.clear();
    }
    fn render(
        &mut self,
        _: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process(rate, params, [left, right]);
    }
}
