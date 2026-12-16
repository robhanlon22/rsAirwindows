//! DustBunny · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("DustBunny", "rsdbny", &[Parameter::new("Bunny", 0.0)]);

#[derive(Default)]
struct Channel {
    history: [f32; 3],
    a: f32,
    b: f32,
    previous: f32,
}
impl Channel {
    fn halfway(&mut self, x: f64, single: bool) -> f32 {
        let [recent, middle, older] = self.history;
        self.history = [x as f32, recent, middle];
        let tweak = (-middle + older) * 0.041_421_358_f32;
        if single {
            (x as f32 + recent + tweak) * 0.5
        } else {
            ((x + f64::from(recent) + f64::from(tweak)) / 2.0) as f32
        }
    }
    fn process(&mut self, input: f64, mask: u32, single: bool) -> f64 {
        let dry = input as f32;
        let halfway = self.halfway(input, single);
        let half_delta = if halfway.to_bits() & mask == 0 {
            0.0
        } else {
            halfway
        } - halfway;
        let half = filter(&mut self.b, &mut self.a, half_delta);
        let bits = if single {
            dry.to_bits()
        } else {
            input.to_bits() as u32
        };
        let sample = if bits & mask == 0 { 0.0 } else { input };
        let delta = filter(&mut self.a, &mut self.b, (sample - f64::from(dry)) as f32);
        let correction = f64::from(delta + half + self.previous);
        self.previous = delta * 0.5;
        f64::from(dry) + correction / if single { 2.5 } else { 0.734 }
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
}
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let bits = ((1.255 - f64::from(params[0])).powf(5.0) * 1000.0) as u32;
        let mask = bits.wrapping_mul(bits);
        let round = |x| clip::working_sample(x, precision);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.float_history_input(round(*l), round(*r));
            *l = round(self.channels[0].process(round(a), mask, precision.is_single()));
            *r = round(self.channels[1].process(round(b), mask, precision.is_single()));
        }
    }
}
