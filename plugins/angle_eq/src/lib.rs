//! AngleEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::angle::Bank, noise, stages::SilentFrames};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::RampedSplit<State,8>, metadata::METADATA);

#[derive(Default)]
struct State {
    gains: airwindows_dsp::ramp::Controls<5>,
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
    fn prepare(&mut self, input: &[f64], [hi, upper, lower, lo]: [f64; 4], rate: f64) {
        let quiet = self.silence.count_block(input);
        self.high.prepare_at(hi, input.len(), quiet, rate);
        self.mid_high.prepare_at(upper, input.len(), quiet, rate);
        self.mid_low.prepare_at(lower, input.len(), quiet, rate);
        self.low.prepare_at(lo, input.len(), quiet, rate);
    }

    fn equalize(&mut self, input: f64, gains: [f64; 3]) -> f64 {
        let (high, _) = self.high.split(input);
        let (mid, low) = self.mid_low.split(input);
        let (_, mid) = self.mid_high.split(mid);
        let (_, low) = self.low.split(low);
        high * gains[0] + mid * gains[1] + low * gains[2]
    }
}
// Evaluate the stationary angle loop for alternating +1/-1 samples.
// At the top of the design band each stage therefore retains the
// same ratio of its input. Above it, extend that gain without folding
// the host's ultrasonic content through the resonators.
fn edge(f: f64) -> (f64, f64) {
    let a = f * (2. - f * f) / (2. - f);
    let ratio = (a + (1. - a) * f) / (1. + (1. - a) * (1. + f));
    let depth = 3. + 32. * f;
    let mut sum = 0.;
    let mut low = 1.;
    let count = airwindows_dsp::filters::angle::ceiling_depth(depth);
    for _ in 0..count as usize {
        low *= ratio;
        sum += low;
    }
    let partial = count.fract();
    sum += low * ratio * partial;
    low += low * (ratio - 1.) * partial;
    (1. - sum / depth, low)
}

impl airwindows_dsp::resample::Balance<8> for State {
    fn gains(p: &[f32; 8]) -> [f64; 2] {
        let [high, mid, bass, hi, upper, lower, lo, mix] = p.map(f64::from);
        let (body, bottom) = edge(lower.powi(4));
        let full = edge(hi).0 * high * high
            + body * edge(upper).1 * mid * mid
            + bottom * edge(lo.powi(4)).1 * bass * bass;
        [4. * full * (2. * mix - 1.), (2. - 2. * mix).min(1.)]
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
        let cutoffs = [hi, upper, lower.powf(4.), lo.powf(4.)];
        self.channels[0].prepare(left, cutoffs, rate);
        self.channels[1].prepare(right, cutoffs, rate);
        let [high, mid, low] = [high, mid, low].map(|x| (x * 2.0).powf(2.0));
        let wet = mix * 2.0 - 1.0;
        let dry = (2.0 - mix * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let [high, mid, low, wet, dry] = self.gains.follow([high, mid, low, wet, dry], rate);
            let gains = [high, mid, low];
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                input[i] * dry + self.channels[i].equalize(input[i], gains) * wet
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn edge_matches_the_alternating_input_gain() {
    for f in [0.05, 0.19, 0.4, 0.625, 0.971, 1.] {
        let mut bank = Bank::default();
        bank.prepare(f, 8192, 0);
        let mut last = (0., 0.);
        for _ in 0..4096 {
            bank.split(-1.);
            last = bank.split(1.);
        }
        let (high, low) = edge(f);
        assert!(
            (high - last.0).abs() < 1e-10 && (low - last.1).abs() < 1e-10,
            "{f}: {last:?} vs {high} {low}"
        );
    }
}
