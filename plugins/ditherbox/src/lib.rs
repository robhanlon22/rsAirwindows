//! Ditherbox · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, dither,
    listening::{self, HighGloss, Silhouette, SubsOnly},
    noise,
    quantize::Benford,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    left: Channel,
    right: Channel,
    gloss: HighGloss,
    clock: dither::PhaseClock,
    noise: noise::Stereo,
    monitor: airwindows_dsp::ramp::Crossfade<usize>,
    active: u32,
    slew: listening::Slew,
}

#[derive(Clone, Copy)]
enum Mode {
    Truncate,
    Flat,
    Triangular,
    Paul,
    DoublePaul,
    Tape,
    HighGloss,
    Vinyl(Precision),
    Spatial,
    Natural,
    Njad,
    Monitor,
}

impl Mode {
    fn select(index: usize, precision: Precision) -> (Self, f64) {
        // The first two banks use the same algorithms at 16 and 24 bits.
        // The last three entries monitor the signal without quantizing it.
        let quantizers = [
            Self::Truncate,
            Self::Flat,
            Self::Triangular,
            Self::Paul,
            Self::DoublePaul,
            Self::Tape,
            Self::HighGloss,
            Self::Vinyl(precision),
            Self::Spatial,
            Self::Natural,
            Self::Njad,
        ];
        match index {
            22..=24 => (Self::Monitor, 1.),
            index => {
                let scale = if index < quantizers.len() {
                    32_768.0
                } else {
                    8_388_608.0
                };
                (quantizers[index % quantizers.len()], scale)
            }
        }
    }
}

#[derive(Clone, Copy)]
struct FrameSettings {
    mode: Mode,
    scale: f64,
    phase: dither::Phase,
    gloss: f64,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let index = MODES.index(params[0]);
        let (mode, scale) = Mode::select(index, precision);
        let monitor = index.saturating_sub(21);
        let amount = SubsOnly::amount(sample_rate);
        for channel in [&mut self.left, &mut self.right] {
            channel.previous_draw.prepare(sample_rate);
            channel.double.prepare(sample_rate);
            channel.tape.prepare(sample_rate);
            channel.spatial.prepare(sample_rate);
            channel.vinyl.shaper.prepare(sample_rate);
            channel.vinyl.feedback.prepare(sample_rate);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            // All quantizers share the unprocessed input. Only the three
            // listening paths require a crossfade, before final rounding.
            let previous = self.slew.previous([a, b], sample_rate);
            let mut active = 0;
            let [a, b] = self.monitor.render(monitor, sample_rate, |path| {
                let flag = 1 << path;
                let start = self.active & flag == 0;
                active |= flag;
                let listen = |channel: &mut Channel, x: f64, last: f64, seed: &mut u32| match path {
                    1 => listening::slew_only(x, last),
                    2 => {
                        if start {
                            channel.subs = SubsOnly::default();
                        }
                        channel.subs.process(x, amount)
                    }
                    3 => {
                        if start {
                            channel.silhouette = Default::default();
                        }
                        channel.silhouette.prepare(sample_rate);
                        Silhouette::native(&mut channel.silhouette, x, seed)
                    }
                    _ => x,
                };
                [
                    listen(&mut self.left, a, previous[0], &mut self.noise.left),
                    listen(&mut self.right, b, previous[1], &mut self.noise.right),
                ]
            });
            self.active = active;
            let (phase, tick) = self.clock.tick(sample_rate);
            let gloss = if matches!(mode, Mode::HighGloss) {
                self.gloss.offset(phase, tick)
            } else {
                0.0
            };
            let settings = FrameSettings {
                mode,
                scale,
                phase,
                gloss,
            };
            let frame = [
                self.left.process(a, &mut self.noise.left, settings),
                self.right.process(b, &mut self.noise.right, settings),
            ];
            // All modes consume one final draw. Never add host dither here.
            [*l, *r] = self.noise.output(frame, Precision::Double);
        }
    }
}

#[derive(Debug, Default)]
struct Channel {
    previous_draw: dither::DrawHistory<f64, 8>,
    double: dither::DrawHistory<f64, 64>,
    tape: dither::DrawHistory<f64, 32>,
    vinyl: Vinyl,
    spatial: dither::Spatial,
    benford: Benford,
    subs: SubsOnly,
    silhouette: dither::DrawHistory<[f64; 2], 8>,
}

impl Channel {
    fn process(&mut self, input: f64, seed: &mut u32, settings: FrameSettings) -> f64 {
        let FrameSettings {
            mode,
            scale,
            phase,
            gloss,
        } = settings;
        let sample = input * scale;
        let quantized = match mode {
            Mode::Truncate => sample.floor(),
            Mode::Flat => (sample + draw(*seed) - 0.5).floor(),
            Mode::Triangular => (sample + draw(*seed) + next_draw(seed) - 1.0).floor(),
            Mode::Paul => {
                let current = draw(*seed);
                self.previous_draw.push(current);
                let last = self.previous_draw.at(1);
                (sample + current - last).floor()
            }
            Mode::DoublePaul => {
                self.double.push(draw(*seed));
                (sample + dither::double_paul(&self.double.taps())).floor()
            }
            Mode::Tape => {
                let current = draw(*seed);
                self.tape.push(current);
                (sample + current - self.tape.at(4)).floor()
            }
            Mode::HighGloss => (sample + gloss).floor(),
            Mode::Vinyl(precision) => {
                return self.vinyl.process(input, scale, seed, precision);
            }
            Mode::Spatial => self.spatial.add(sample, seed, phase).floor(),
            Mode::Natural => dither::naturalize(&mut self.benford, sample, *seed),
            Mode::Njad => self.benford.round_legacy(sample),
            Mode::Monitor => return input,
        };
        quantized / scale
    }
}

fn draw(seed: u32) -> f64 {
    f64::from(seed) / noise::UINT_MAX
}

fn next_draw(seed: &mut u32) -> f64 {
    noise::xorshift(seed);
    draw(*seed)
}

#[derive(Debug, Default)]
struct Vinyl {
    feedback: dither::DrawHistory<f64, 8>,
    shaper: dither::Vinyl,
}

impl Vinyl {
    fn process(&mut self, input: f64, scale: f64, seed: &mut u32, precision: Precision) -> f64 {
        let feedback = self.feedback.previous();
        let sample = (input - feedback) * scale;
        let quantized = self.shaper.shape(sample, seed).floor();

        // The outer feedback path measures error at the host's dry precision.
        let dry = if precision.is_single() {
            f64::from(input as f32)
        } else {
            input
        };
        let output = quantized / scale;
        self.feedback.push(feedback + (output - dry));
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paul_keeps_its_draws_separate_from_the_slew_monitor() {
        let mut state = State::default();
        let mut draws = noise::Stereo::default();
        // A Vinyl frame consumes all sixteen draws, including the final advance.
        for _ in 0..16 {
            noise::xorshift(&mut draws.left);
            noise::xorshift(&mut draws.right);
        }

        let mut render = |index: usize, mut l: f64, mut r: f64| {
            let control = index as f32 / 24.0;
            state.render(
                Precision::Double,
                48000.0,
                &[control],
                std::slice::from_mut(&mut l),
                std::slice::from_mut(&mut r),
            );
            [l, r]
        };
        // After Vinyl 16, Paul 24 saves the next draw on each side.
        render(7, 0.25, -0.25);
        render(14, 0.125, -0.125);
        // Once the interpolation window is full the only audible
        // contribution is the input, fading out over 96 frames.
        // Paul keeps both random values for the next dither step.
        for i in 1..=96 {
            let [l, r] = render(22, 0.125, -0.125);
            if i > 3 {
                let expected = 0.125 * (1. - f64::from(i) / 96.);
                assert!((l - expected).abs() < 1e-15);
                assert!((r + expected).abs() < 1e-15);
            }
        }
        assert!(render(22, 0.125, -0.125).iter().all(|x| x.abs() < 1e-15));
        assert_eq!(state.left.previous_draw.at(0), draw(draws.left));
        assert_eq!(state.right.previous_draw.at(0), draw(draws.right));
    }
}
