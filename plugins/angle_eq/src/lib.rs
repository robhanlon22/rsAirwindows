//! AngleEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::angle::Bank, math, noise, stages::SilentFrames};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Default)]
struct Channel {
    silence: SilentFrames,
    high: Bank,
    mid_low: Bank,
    mid_high: Bank,
    low: Bank,
}
impl Channel {
    fn prepare(&mut self, input: &[f64], [hi, upper, lower, lo]: [f64; 4]) {
        let quiet = self.silence.count_block(input);
        self.high.prepare(hi, input.len(), quiet);
        self.mid_high.prepare(upper, input.len(), quiet);
        self.mid_low.prepare(lower, input.len(), quiet);
        self.low.prepare(lo, input.len(), quiet);
    }

    fn equalize(&mut self, input: f64, gains: [f64; 3]) -> f64 {
        let (high, _) = self.high.split(input);
        let (mid, low) = self.mid_low.split(input);
        let (_, mid) = self.mid_high.split(mid);
        let (_, low) = self.low.split(low);
        high * gains[0] + mid * gains[1] + low * gains[2]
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
        let [high, mid, low, hi, upper, lower, lo, mix] = params.map(f64::from);
        let scale = math::scale(rate);
        let cutoffs = [
            hi.powf(scale),
            upper.powf(scale),
            lower.powf(scale + 3.0),
            lo.powf(scale + 3.0),
        ];
        self.channels[0].prepare(left, cutoffs);
        self.channels[1].prepare(right, cutoffs);
        let gains = [high, mid, low].map(|x| (x * 2.0).powf(2.0));
        let wet = mix * 2.0 - 1.0;
        let dry = (2.0 - mix * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                input[i] * dry + self.channels[i].equalize(input[i], gains) * wet
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
