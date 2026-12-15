//! Ditherbox · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Menu, Parameter, Precision,
    listening::{self, HighGloss, Silhouette, SubsOnly},
    noise,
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
    flip: bool,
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
    flip: bool,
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
                self.gloss.offset(self.flip)
            } else {
                0.0
            };
            let settings = FrameSettings {
                mode,
                scale,
                flip: self.flip,
                gloss,
            };
            let frame = [
                self.left.process(a, &mut self.noise.left, settings),
                self.right.process(b, &mut self.noise.right, settings),
            ];
            self.flip = !self.flip;
            // All modes consume one final draw. Never add host dither here.
            [*l, *r] = self.noise.output(frame, Precision::Double);
        }
    }
}

#[derive(Debug, Default)]
struct Channel {
    // Keep shared histories intact across automated changes of mode.
    previous: f64,   // Paul, SlewOnly and Silhouette
    taps: [f64; 16], // DoublePaul, Tape and Vinyl
    vinyl: Vinyl,
    spatial_error: f64,
    benford: Benford,
    subs: SubsOnly,
    silhouette: Silhouette,
}

impl Channel {
    fn process(&mut self, input: f64, seed: &mut u32, settings: FrameSettings) -> f64 {
        let FrameSettings {
            mode,
            scale,
            flip,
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
            Mode::DoublePaul => self.double_paul(sample, draw(*seed)),
            Mode::Tape => self.tape(sample, draw(*seed)),
            Mode::HighGloss => (sample + gloss).floor(),
            Mode::Vinyl(precision) => {
                return self
                    .vinyl
                    .process(input, scale, &mut self.taps, seed, precision);
            }
            Mode::Spatial => self.spatial(sample, seed, flip),
            Mode::Natural => {
                let biased = bias_away_from_zero(sample, 0.3333333333);
                self.benford.quantize(biased + draw(*seed) * 0.6666666666)
            }
            Mode::Njad => self.benford.quantize(sample),
            Mode::SlewOnly => return listening::slew_only(input, &mut self.previous),
            Mode::SubsOnly(amount) => return self.subs.process(input, amount),
            Mode::Silhouette => return self.silhouette.process(input, &mut self.previous, seed),
        };
        quantized / scale
    }

    fn double_paul(&mut self, sample: f64, current: f64) -> f64 {
        let taps = &mut self.taps;
        taps.copy_within(..9, 1);
        taps[0] = current;
        // Preserve the evaluation order of the weighted taps.
        let mut offset = taps[0] * 0.061;
        offset -= taps[1] * 0.11;
        offset += taps[8] * 0.126;
        offset -= taps[7] * 0.23;
        offset += taps[2] * 0.25;
        offset -= taps[3] * 0.43;
        offset += taps[6] * 0.5;
        offset -= taps[5];
        offset += taps[4];
        (sample + offset).floor()
    }

    fn tape(&mut self, sample: f64, current: f64) -> f64 {
        let delayed = self.taps[4];
        self.taps.copy_within(1..4, 2);
        self.taps[1] = current;
        (sample + current - delayed).floor()
    }

    fn spatial(&mut self, sample: f64, seed: &mut u32, flip: bool) -> f64 {
        const OMEGA: f64 = 0.5671432904097838;
        let sample = bias_away_from_zero(sample, 0.383);
        let triangular = draw(*seed) + (next_draw(seed) - 1.0);
        let offset = triangular * 1.618033988749895 - self.spatial_error * OMEGA;

        // Taper the alternating offset near the edges of each quantization step.
        self.spatial_error = sample.abs().fract();
        let distance = self.spatial_error * 2.0;
        let folded = if distance > 1.0 {
            2.0 - distance
        } else {
            distance
        };
        let weight = folded * OMEGA + 0.06598803584531254;
        let signed = if flip { weight } else { -weight };
        let dither = offset * (1.0 - weight) + signed + 0.5;
        (sample + dither * weight).floor()
    }
}

fn draw(seed: u32) -> f64 {
    f64::from(seed) / noise::UINT_MAX
}

fn next_draw(seed: &mut u32) -> f64 {
    noise::xorshift(seed);
    draw(*seed)
}

fn bias_away_from_zero(sample: f64, bias: f64) -> f64 {
    if sample > 0.0 {
        sample + bias
    } else if sample < 0.0 {
        sample - bias
    } else {
        sample
    }
}

#[derive(Debug, Default)]
struct Vinyl {
    feedback: f64,
    odd: f64,
    previous_error: f64,
}

impl Vinyl {
    fn process(
        &mut self,
        input: f64,
        scale: f64,
        taps: &mut [f64; 16],
        seed: &mut u32,
        precision: Precision,
    ) -> f64 {
        let sample = (input - self.feedback) * scale;
        let offset = Self::filtered_noise(taps, seed);
        let quantized = (offset + sample + self.odd_harmonics()).floor();
        self.previous_error = quantized - sample;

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

    fn filtered_noise(taps: &mut [f64; 16], seed: &mut u32) -> f64 {
        let mut residual = 0.0;
        for (i, tap) in taps.iter_mut().enumerate() {
            let random = if i == 0 { draw(*seed) } else { next_draw(seed) };
            residual += random - 0.5;
            *tap = (*tap + residual) / 2.0;
            residual -= *tap;
        }
        residual
    }

    fn odd_harmonics(&mut self) -> f64 {
        // These are sequential tests. The first adjustment can cross zero.
        if self.odd > 0.0 {
            self.odd -= 0.97;
        }
        if self.odd < 0.0 {
            self.odd += 0.97;
        }
        self.odd -= self.odd * self.odd * self.odd * 0.475;
        self.odd += self.previous_error;
        self.odd * 0.475
    }
}

#[derive(Debug)]
struct Benford {
    bins: [f64; 11],
}

impl Default for Benford {
    fn default() -> Self {
        Self { bins: Self::TARGET }
    }
}

impl Benford {
    const TARGET: [f64; 11] = [
        1000.0, 301.0, 176.0, 125.0, 97.0, 79.0, 67.0, 58.0, 51.0, 46.0, 1000.0,
    ];

    fn quantize(&mut self, sample: f64) -> f64 {
        let lower = sample.floor();
        let upper = sample.ceil();
        let (a, lower_score) = self.score(lower);
        let (b, upper_score) = self.score(upper);
        let (bin, quantized) = if lower_score < upper_score {
            (a, lower)
        } else {
            (b, upper)
        };
        self.bins[bin] += 1.0;
        self.bins[10] /= 2.0;
        quantized
    }

    // Both candidates are integers. Nonpositive values use the unscored bin.
    fn score(&mut self, mut candidate: f64) -> (usize, f64) {
        if !candidate.is_finite() || candidate <= 0.0 {
            return (10, 0.0);
        }
        while candidate >= 1.0 {
            candidate /= 10.0;
        }
        while candidate < 1.0 {
            candidate *= 10.0;
        }
        let digit = candidate.floor() as usize;
        self.bins[digit] += 1.0;
        let mut score = 0.0;
        for (target, count) in Self::TARGET[1..=9].iter().zip(&self.bins[1..=9]) {
            score += target - count;
        }
        self.bins[digit] -= 1.0;
        (digit, score)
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
