//! DustBunny · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct Channel {
    history: [f32; 3],
    a: f32,
    b: f32,
    previous: f32,
}
impl Channel {
    fn halfway(&mut self, input: f32) -> f32 {
        let [recent, middle, older] = self.history;
        self.history = [input, recent, middle];
        let tweak = (-middle + older) * 0.041_421_358_f32;
        (input + recent + tweak) * 0.5
    }

    fn process(&mut self, input: f32, mask: (u32, u32, f64)) -> f32 {
        let halfway = self.halfway(input);
        let half = filter(&mut self.b, &mut self.a, dropout(halfway, mask));
        let delta = filter(&mut self.a, &mut self.b, dropout(input, mask));
        let correction = f64::from(delta + half + self.previous);
        self.previous = delta * 0.5;
        (f64::from(input) + correction / 2.5) as f32
    }
}

fn mask(amount: f32) -> u32 {
    let bits = ((1.255 - f64::from(amount)).powf(5.0) * 1000.0) as u32;
    bits.wrapping_mul(bits)
}

/// AU and the VST float path inspect both float mantissas. Testing the low
/// word of a widened float would always drop the second sample.
fn dropout(sample: f32, (old, new, mix): (u32, u32, f64)) -> f32 {
    let kept = |mask| sample.to_bits() & mask != 0;
    match (kept(old), kept(new)) {
        (true, true) => 0.,
        (false, false) => -sample,
        (false, true) => (f64::from(sample) * mix) as f32 - sample,
        (true, false) => (f64::from(sample) * (1. - mix)) as f32 - sample,
    }
}

fn filter(active: &mut f32, other: &mut f32, delta: f32) -> f32 {
    const DECAY: f32 = 0.915_965_6;
    *active = *active * DECAY + delta;
    *other = *other * DECAY - delta;
    *active * DECAY
}

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [Channel; 2],
    clock: airwindows_dsp::resample::Parallel<u32>,
    mask: airwindows_dsp::ramp::Crossfade<u32>,
}

impl Kernel<1> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            noise: Default::default(),
            channels: Default::default(),
            clock: airwindows_dsp::resample::Parallel::prepared(c),
            mask: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.noise = Default::default();
        self.channels = Default::default();
        self.clock.reset();
        self.mask = Default::default();
    }

    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mask = mask(params[0]);
        self.clock.start_at_zero(rate);
        for (l, r) in left.iter_mut().zip(right) {
            // The midpoint predictor, mantissa decisions and alternating
            // residue filters share a clock. Preserve the full native dry path.
            let dry = [*l, *r].map(noise::float_history_sample);
            if let Some((input, mask)) = self.clock.capture(dry, dry, mask) {
                let clean = self.noise.float_history_input(input[0], input[1]);
                let masks = self.mask.advance(mask, 44100.);
                let changes = std::array::from_fn(|ch| {
                    let sample = self.channels[ch].process(clean[ch] as f32, masks);
                    f64::from(sample) - input[ch]
                });
                self.clock.push(changes);
            }
            let (changes, original) = self.clock.frame();
            *l = original[0] + changes[0];
            *r = original[1] + changes[1];
        }
    }
}

#[test]
fn dropouts_follow_the_input_and_midpoint_mantissas() {
    // Permute every 12-bit suffix once while varying the upper mantissa.
    // The midpoint predictor creates its own distribution of low bits.
    for (amount, counts) in [(0.68, [128, 126]), (0.9, [512, 1021]), (1., [2048, 4094])] {
        let bits = mask(amount);
        let mut channel = Channel::default();
        let mut lost = [0; 2];
        for k in 1..=4096_u32 {
            let x = f32::from_bits(0x3e80_0000 | (k.wrapping_mul(0x3dc1a5) & 0x7f_ffff));
            for (i, sample) in [x, channel.halfway(x)].into_iter().enumerate() {
                if dropout(sample, (bits, bits, 0.)) != 0. {
                    lost[i] += 1;
                }
            }
        }
        assert_eq!(lost, counts);
    }
}
