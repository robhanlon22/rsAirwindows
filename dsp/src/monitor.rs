//! Monitoring processors share the listening modes, but each generation
//! finishes with a different output quantizer.
use crate::{
    Kernel, Menu, Precision,
    delay::{DelayGrid, DelayTap, History},
    listening::{self, SubsOnly},
    noise,
    quantize::{self, Rounding, Scale},
    ramp::Crossfade,
};

mod band;

type Frame = [f64; 2];

pub const MODES: Menu = Menu::new(&[
    "24-bit Output",
    "16-bit Output",
    "Peaks",
    "Slew",
    "Sub Bass",
    "Mono",
    "Side",
    "Vinyl",
    "Small Speakers",
    "Small Speaker Right",
    "Small Speaker Left",
    "Telephone",
    "Headphones A",
    "Headphones B",
    "Headphones C",
    "Headphones D",
    "Voice Trick",
]);

// The longest delay is 223 * 192000 / 44100, under 1,024 frames.
const CAPACITY: usize = 1024;

#[derive(Debug, Default)]
struct Allpass {
    history: History<Frame, CAPACITY>,
    tap: DelayTap,
    filled: usize,
}

impl Allpass {
    // Invalidate in constant time. Even the leading interpolation
    // weights of the next read must not see the previous mode.
    fn restart(&mut self, tap: DelayTap) {
        self.tap = tap;
        self.filled = 0;
    }

    fn push(&mut self, input: Frame) -> (Frame, Frame) {
        let delayed = self.tap.stereo(|age| {
            if age <= self.filled {
                self.history.at(age - 1)
            } else {
                [0.; 2]
            }
        });
        self.filled = (self.filled + 1).min(CAPACITY);
        let stored = std::array::from_fn(|i| input[i] - delayed[i] * 0.5);
        self.history.push(stored);
        (stored, delayed)
    }

    fn peaks(&mut self, input: Frame) -> Frame {
        let (stored, delayed) = self.push(input);
        std::array::from_fn(|i| stored[i] * 0.5 + delayed[i])
    }

    fn headphones(&mut self, input: Frame) -> Frame {
        let (stored, delayed) = self.push(input);
        // The adjacent tap in the descending ring is the slot just written.
        // Preserve the original addition order, including that second half.
        std::array::from_fn(|i| stored[i] * 0.5 + delayed[i] * 0.5 + stored[i] * 0.5)
    }
}

#[derive(Debug, Default)]
struct Listening {
    fade: Crossfade<usize>,
    active: u32,
    scale: f64,
    crossfeed: Frame,
    bands: [band::Speaker; 5],
    subs: [SubsOnly; 2],
    slew: listening::Slew,
    allpasses: [Allpass; 4],
    // Only two of the four allpasses are used in headphones. Keep
    // them independent when listening to Peaks during a transition.
    cans: [Allpass; 2],
    headphone_laws: [[f64; 4]; 4],
}

const CANS: u32 = 0xf << 12;

fn decode(x: f64) -> f64 {
    x.clamp(-1.0, 1.0).asin()
}

impl Listening {
    fn tune(&mut self, rate: f64) {
        let scale = crate::math::scale(rate);
        if self.scale == scale {
            return;
        }
        self.scale = scale;
        let grid = DelayGrid::new(rate);
        for (stage, n) in self.allpasses.iter_mut().zip([149, 179, 191, 223]) {
            stage.restart(grid.tap(n));
        }
        self.cans[0].restart(self.allpasses[0].tap);
        self.cans[1].restart(self.allpasses[3].tap);
        self.crossfeed = [0.; 2];
        self.headphone_laws = std::array::from_fn(|i| {
            let (gain, level) = [(0.855, 0.125), (0.748, 0.25), (0.713, 0.3), (0.68, 0.35)][i];
            let bass = ((i + 12) * (i + 12)) as f64 * 0.00001;
            [
                gain,
                level,
                crate::linked::pole_rate(bass * 0.618, scale),
                crate::linked::pole_rate(bass, scale),
            ]
        });
        self.active = 0;
    }

    fn enter(&mut self, mode: usize) {
        match mode {
            2 => self.allpasses.iter_mut().for_each(|stage| stage.filled = 0),
            4 => self.subs = Default::default(),
            7..=11 => {
                self.bands[mode - 7] = band::Speaker::new(mode, self.scale);
            }
            12..=15 if self.active & CANS == 0 => {
                self.crossfeed = [0.; 2];
                self.cans.iter_mut().for_each(|stage| stage.filled = 0);
            }
            _ => {}
        }
    }

    fn peaks(&mut self, mut frame: Frame) -> Frame {
        for stage in &mut self.allpasses {
            frame = stage.peaks(frame.map(decode));
        }
        frame.map(|x| decode(x) * 0.63679)
    }

    fn small_speaker(&mut self, mode: usize, [left, right]: Frame) -> Frame {
        let mid = (left + right) * 0.5;
        let [l, r] = match mode {
            9 => [0.0, mid],
            10 => [mid, 0.0],
            11 => [mid, mid],
            _ => [left, right],
        };
        self.bands[mode - 7].filter([l.sin(), r.sin()]).map(decode)
    }

    fn headphones(&mut self, [gain, level, send_bass, bass]: [f64; 4], input: Frame) -> Frame {
        let mut dry = input.map(|x| (x * gain).sin());
        let mid = dry[0] + dry[1];
        let mut side = dry[0] - dry[1];
        let [first, last] = &mut self.crossfeed;
        *first = *first * (1.0 - send_bass) + side * send_bass;
        side -= *first;
        let send = [(mid + side) / 2.0, (mid - side) / 2.0];
        let early = self.cans[0].headphones(send).map(|x| x * level);
        dry[0] += early[1];
        dry[1] += early[0];
        let late = self.cans[1].headphones(early);
        dry[0] += late[1] * 0.25;
        dry[1] += late[0] * 0.25;
        let mid = dry[0] + dry[1];
        let mut side = dry[0] - dry[1];
        *last = *last * (1.0 - bass) + side * bass;
        side -= *last;
        [(mid + side) / 2.0, (mid - side) / 2.0].map(decode)
    }

    fn process(
        &mut self,
        request: usize,
        frame: Frame,
        rate: f64,
        amount: f64,
    ) -> (Frame, Option<usize>) {
        // Measure the input continuously, even when leaving slew mode.
        let previous = self.slew.previous(frame, rate);
        let (a, b, mix) = self.fade.advance(request, rate);
        let active = (1 << a) | (1 << b);
        if self.active != active {
            if self.active & (1 << a) == 0 {
                self.enter(a);
            }
            if a != b && self.active & (1 << b) == 0 {
                self.enter(b);
            }
            self.active = active;
        }
        // Interpolate the controls of the one live crossfeed path.
        if a != b && active & !CANS == 0 {
            let [x, y] = [a, b].map(|i| self.headphone_laws[i - 12]);
            let law = std::array::from_fn(|i| x[i] * (1. - mix) + y[i] * mix);
            return (self.headphones(law, frame), None);
        }
        let first = self.path(a, frame, previous, amount);
        if a == b {
            return (
                first,
                if matches!(a, 9 | 10) {
                    Some(a - 9)
                } else {
                    None
                },
            );
        }
        (
            crate::math::mix(first, self.path(b, frame, previous, amount), mix),
            None,
        )
    }

    fn path(&mut self, mode: usize, frame: Frame, previous: Frame, amount: f64) -> Frame {
        let [l, r] = frame;
        match mode {
            2 => self.peaks(frame),
            3 => std::array::from_fn(|i| listening::slew_only(frame[i], previous[i])),
            4 => std::array::from_fn(|i| self.subs[i].process(frame[i], amount)),
            5 => [(l + r) / 2.0; 2],
            6 => [(l - r) / 2.0, (0.0 - (l - r)) / 2.0],
            7..=11 => self.small_speaker(mode, frame),
            12..=15 => self.headphones(self.headphone_laws[mode - 12], frame),
            16 => [-(l + r) * 0.5, (l + r) * 0.5],
            _ => frame,
        }
    }
}

#[derive(Debug, Default)]
pub struct Monitor<Q> {
    modes: Listening,
    out16: bool,
    muted: Option<usize>,
    quantizers: [Q; 2],
    noise: noise::Stereo,
}

impl<Q: Rounding> Kernel<1> for Monitor<Q> {
    fn reset(&mut self) {
        // Force tune() to restart the next listening path in place.
        self.modes.scale = 0.;
        self.modes.slew = Default::default();
        self.modes.fade = Default::default();
        self.out16 = false;
        self.muted = None;
        self.quantizers = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.listen(rate, params, left, right, |noise, l, r| {
            let input = noise.high_gain_input(l, r);
            noise.advance();
            input
        });
    }
}

impl<Q: Rounding> Monitor<Q> {
    /// Apply the selected listening mode and quantizer with the edition's input noise.
    pub fn listen(
        &mut self,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
        input: impl Fn(&mut noise::Stereo, f64, f64) -> Frame,
    ) {
        if left.is_empty() {
            return;
        }
        let mode = MODES.index(params[0]);
        // Out16 has steps 256 times larger than the other modes.
        // Neither the slope nor the error is in the new units.
        if (mode == 1) != self.out16 {
            self.quantizers = Default::default();
            self.out16 = mode == 1;
        }
        let amount = SubsOnly::amount(rate);
        self.modes.tune(rate);
        let steps = if mode == 1 {
            quantize::CD
        } else {
            quantize::HD
        };
        let resolution = Scale {
            input: steps,
            output: steps,
        };
        let depth = quantize::depth(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = input(&mut self.noise, *l, *r);
            // The filters need a small input on silence. Keep that floor
            // below the final quantizer even after the boost in Subs.
            let (frame, muted) = self.modes.process(mode, input, rate, amount);
            if self.muted != muted {
                if let Some(i) = muted {
                    self.quantizers[i] = Q::default();
                }
                self.muted = muted;
            }
            let frame = frame.map(noise::flush_tiny);
            *l = self.quantizers[0].output(frame[0], resolution, depth);
            *r = self.quantizers[1].output(frame[1], resolution, depth);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantize::{Dark32, ShapedDark};

    fn check_speakers<Q: Rounding>() {
        let mut monitor = Monitor::<Q>::default();
        for value in [0.25, 1.] {
            monitor.reset();
            let mut l = [0.; 1024];
            let mut r = l;
            for _ in 0..8 {
                monitor.render(Precision::Double, 44100., &[value], &mut l, &mut r);
                assert_eq!(l, [0.; 1024]);
                assert_eq!(r, l);
            }
            // Keep filter inputs normal even on an empty track.
            assert!(
                monitor
                    .modes
                    .slew
                    .previous([0.; 2], 44100.)
                    .into_iter()
                    .all(f64::is_normal)
            );
        }
        for (mode, left_muted) in [(0.56, true), (0.62, false)] {
            monitor.reset();
            let mut l: [f64; 768] =
                std::array::from_fn(|i| [1., 0.5, -0.5, -1., -0.5, 0.5][i % 6] / 32.);
            let mut r = l;
            monitor.render(Precision::Double, 44100., &[0.], &mut l, &mut r);
            l.fill(0.25);
            r.fill(0.25);
            monitor.render(Precision::Double, 44100., &[mode], &mut l, &mut r);
            let (muted, active) = if left_muted { (l, r) } else { (r, l) };
            assert!(muted[0] > 0.24);
            assert!(muted[..89].windows(2).all(|w| (w[1] - w[0]).abs() < 0.003));
            assert_eq!(muted[89..], [0.; 679]);
            assert!(active.iter().any(|x| x.abs() > 0.01));
        }
    }

    #[test]
    fn returning_to_a_higher_rate_cannot_restore_an_old_out16_code() {
        fn render<Q: Rounding>(signal: f64, floor: f64, probe: f64) {
            let mut monitor = Monitor::<Q>::default();
            let mut block = |rate, input| {
                let mut l = [input; 1024];
                let mut r = l;
                monitor.render(Precision::Double, rate, &[0.09], &mut l, &mut r);
                l
            };
            assert!((block(96_000., signal)[0] - signal).abs() <= 1. / crate::quantize::CD);
            for _ in 0..64 {
                block(44_100., floor);
            }
            assert_eq!(block(96_000., probe), [0.; 1024]);
        }
        render::<Dark32>(-0.125, -5.5e-8, 5.5e-8);
        render::<ShapedDark>(0.125, 0., 0.);
    }

    #[test]
    fn listening_filters_and_disconnected_speakers_stay_quiet() {
        check_speakers::<Dark32>();
        check_speakers::<ShapedDark>();
    }
}
