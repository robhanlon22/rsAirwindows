//! Ditherbox · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Menu, Parameter, Precision, dither,
    listening::{self, HighGloss, Silhouette, SubsOnly},
    noise,
    quantize::Benford,
};

const MODES: Menu = Menu::new(&[
    "Trunc 16",
    "Flat 16",
    "TPDF 16",
    "Paul 16",
    "DbPaul 16",
    "Tape 16",
    "HiGloss 16",
    "Vinyl 16",
    "Spatial 16",
    "Natural 16",
    "NJAD 16",
    "Trunc 24",
    "Flat 24",
    "TPDF 24",
    "Paul 24",
    "DbPaul 24",
    "Tape 24",
    "HiGloss 24",
    "Vinyl 24",
    "Spatial 24",
    "Natural 24",
    "NJAD 24",
    "SlewOnly",
    "SubsOnly",
    "Silhouette",
]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Ditherbox",
    "rsdith",
    &[Parameter::new("Type", 0.86).menu(MODES)],
);

#[derive(Debug, Default)]
struct State {
    left: Channel,
    right: Channel,
    gloss: HighGloss,
    phase: dither::Phase,
    noise: noise::Stereo,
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
    SlewOnly,
    SubsOnly(f64),
    Silhouette,
}

impl Mode {
    fn select(control: f32, rate: f64, precision: Precision) -> (Self, f64) {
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
        match MODES.index(control) {
            22 => (Self::SlewOnly, 1.0),
            23 => (Self::SubsOnly(SubsOnly::amount(rate)), 1.0),
            24 => (Self::Silhouette, 1.0),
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
        let (mode, scale) = Mode::select(params[0], sample_rate, precision);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let gloss = if matches!(mode, Mode::HighGloss) {
                self.gloss.offset(self.phase)
            } else {
                0.0
            };
            let settings = FrameSettings {
                mode,
                scale,
                phase: self.phase,
                gloss,
            };
            let frame = [
                self.left.process(a, &mut self.noise.left, settings),
                self.right.process(b, &mut self.noise.right, settings),
            ];
            self.phase.advance();
            // All modes consume one final draw. Never add host dither here.
            [*l, *r] = self.noise.output(frame, Precision::Double);
        }
    }
}

#[derive(Debug, Default)]
struct Channel {
    // Keep shared histories intact across automated changes of mode.
    previous: f64,    // Paul, SlewOnly and Silhouette
    taps: SharedTaps, // DoublePaul, Tape and Vinyl
    vinyl: Vinyl,
    spatial: dither::Spatial,
    benford: Benford,
    subs: SubsOnly,
    silhouette: Silhouette,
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
                let last = std::mem::replace(&mut self.previous, current);
                (sample + current - last).floor()
            }
            Mode::DoublePaul => self.taps.double_paul(sample, draw(*seed)),
            Mode::Tape => self.taps.tape(sample, draw(*seed)),
            Mode::HighGloss => (sample + gloss).floor(),
            Mode::Vinyl(precision) => {
                return self
                    .vinyl
                    .process(input, scale, &mut self.taps, seed, precision);
            }
            Mode::Spatial => self.spatial.add(sample, seed, phase).floor(),
            Mode::Natural => dither::naturalize(&mut self.benford, sample, *seed),
            Mode::Njad => self.benford.round_legacy(sample),
            Mode::SlewOnly => return listening::slew_only(input, &mut self.previous),
            Mode::SubsOnly(amount) => return self.subs.process(input, amount),
            Mode::Silhouette => return self.silhouette.process(input, &mut self.previous, seed),
        };
        quantized / scale
    }
}

#[derive(Debug, Default)]
struct SharedTaps([f64; 16]);

impl SharedTaps {
    fn double_paul(&mut self, sample: f64, current: f64) -> f64 {
        self.0.copy_within(..9, 1);
        self.0[0] = current;
        (sample + dither::double_paul(&self.0)).floor()
    }

    fn tape(&mut self, sample: f64, current: f64) -> f64 {
        let delayed = self.0[4];
        self.0.copy_within(1..4, 2);
        self.0[1] = current;
        (sample + current - delayed).floor()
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
    feedback: f64,
    shaper: dither::Vinyl,
}

impl Vinyl {
    fn process(
        &mut self,
        input: f64,
        scale: f64,
        taps: &mut SharedTaps,
        seed: &mut u32,
        precision: Precision,
    ) -> f64 {
        let sample = (input - self.feedback) * scale;
        let quantized = self.shaper.shape(sample, &mut taps.0, seed).floor();

        // The outer feedback path measures error at the host's dry precision.
        let dry = if precision.is_single() {
            f64::from(input as f32)
        } else {
            input
        };
        let output = quantized / scale;
        self.feedback += output - dry;
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_to_slew_preserves_paul_draws_after_vinyl() {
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
        // Replaying the saved samples in SlewOnly must produce exactly zero.
        let output = render(22, draw(draws.left), draw(draws.right));
        assert_eq!(output.map(f64::to_bits), [0; 2]);
    }
}
