//! Monitoring processors share the listening modes, but each generation
//! finishes with a different output quantizer.
use crate::{
    Kernel, Menu, Precision, biquad,
    listening::{self, SubsOnly},
    noise,
    quantize::{self, Rounding, Scale},
};

type Frame = [f64; 2];

pub const MODES: Menu = Menu::new(&[
    "Out24", "Out16", "Peaks", "Slew", "Subs", "Mono", "Side", "Vinyl", "Aurat", "MonoRat",
    "MonoLat", "Phone", "Cans A", "Cans B", "Cans C", "Cans D", "V Trick",
]);

#[derive(Debug)]
struct Allpass {
    history: Box<[Frame]>,
    position: usize,
    delay: usize,
}

impl Default for Allpass {
    fn default() -> Self {
        Self {
            history: vec![[0.0; 2]; 1503].into_boxed_slice(),
            position: 1,
            delay: 0,
        }
    }
}

impl Allpass {
    fn push(&mut self, input: Frame) -> Frame {
        let next = self
            .position
            .checked_sub(1)
            .filter(|&index| index <= self.delay)
            .unwrap_or(self.delay);
        let stored: Frame = std::array::from_fn(|i| input[i] - self.history[next][i] * 0.5);
        self.history[self.position] = stored;
        self.position = next;
        stored.map(|x| x * 0.5)
    }

    fn peaks(&mut self, input: Frame) -> Frame {
        let half = self.push(input);
        std::array::from_fn(|i| half[i] + self.history[self.position][i])
    }

    fn headphones(&mut self, input: Frame) -> Frame {
        let half = self.push(input);
        let adjacent = if self.position == self.delay {
            0
        } else {
            self.position + 1
        };
        std::array::from_fn(|i| {
            half[i] + self.history[self.position][i] * 0.5 + self.history[adjacent][i] * 0.5
        })
    }
}

#[derive(Debug, Default)]
struct Listening {
    band: biquad::Stereo,
    subs: [SubsOnly; 2],
    previous: Frame,
    allpasses: [Allpass; 4],
}

fn decode(x: f64) -> f64 {
    x.clamp(-1.0, 1.0).asin()
}

impl Listening {
    fn tune(&mut self, mode: usize, scale: f64) {
        for (stage, samples) in self.allpasses.iter_mut().zip([149., 179., 191., 223.]) {
            stage.delay = (samples * scale) as usize;
        }
        let (frequency, resonance) = match mode {
            7 => (0.0385, 0.0825), // vinyl
            11 => (0.1245, 0.46),  // telephone
            _ => (0.0375, 0.1575),
        };
        self.band.tune_bandpass(frequency / scale, resonance);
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
        [self.band.left(l.sin()), self.band.right(r.sin())].map(decode)
    }

    fn headphones(&mut self, mode: usize, input: Frame, scale: f64) -> Frame {
        let (gain, level) = [(0.855, 0.125), (0.748, 0.25), (0.713, 0.3), (0.68, 0.35)][mode - 12];
        let bass = (mode * mode) as f64 * 1e-5 / scale;
        let mut dry = input.map(|x| (x * gain).sin());
        let mid = dry[0] + dry[1];
        let mut side = dry[0] - dry[1];
        // Both crossfeed filters borrow the first pole of the Subs bank.
        let first = self.subs[0].bass_history();
        *first = *first * (1.0 - bass * 0.618) + side * bass * 0.618;
        side -= *first;
        let send = [(mid + side) / 2.0, (mid - side) / 2.0];
        let early = self.allpasses[0].headphones(send).map(|x| x * level);
        dry[0] += early[1];
        dry[1] += early[0];
        let late = self.allpasses[3].headphones(early);
        dry[0] += late[1] * 0.25;
        dry[1] += late[0] * 0.25;
        let mid = dry[0] + dry[1];
        let mut side = dry[0] - dry[1];
        let last = self.subs[1].bass_history();
        *last = *last * (1.0 - bass) + side * bass;
        side -= *last;
        [(mid + side) / 2.0, (mid - side) / 2.0].map(decode)
    }

    fn process(&mut self, mode: usize, frame: Frame, scale: f64, amount: f64) -> Frame {
        let [l, r] = frame;
        match mode {
            2 => self.peaks(frame),
            3 => std::array::from_fn(|i| listening::slew_only(frame[i], &mut self.previous[i])),
            4 => std::array::from_fn(|i| self.subs[i].process(frame[i], amount)),
            5 => [(l + r) / 2.0; 2],
            6 => [(l - r) / 2.0, (0.0 - (l - r)) / 2.0],
            7..=11 => self.small_speaker(mode, frame),
            12..=15 => self.headphones(mode, frame, scale),
            16 => [-(l + r) * 0.5, (l + r) * 0.5],
            _ => frame,
        }
    }
}

#[derive(Debug, Default)]
pub struct Monitor<Q> {
    modes: Listening,
    quantizers: [Q; 2],
    noise: noise::Stereo,
}

impl<Q: Rounding> Kernel<1> for Monitor<Q> {
    fn reset(&mut self) {
        for ap in &mut self.modes.allpasses {
            ap.history.fill([0.0; 2]);
            ap.position = 1;
        }
        self.modes.band = Default::default();
        self.modes.subs = Default::default();
        self.modes.previous = [0.0; 2];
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
            let input = noise.input(l, r);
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
        let mode = MODES.index(params[0]);
        let scale = crate::math::scale(rate);
        let amount = SubsOnly::amount(rate);
        self.modes.tune(mode, scale);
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
            let frame = self.modes.process(mode, input, scale, amount);
            *l = self.quantizers[0].output(frame[0], resolution, depth);
            *r = self.quantizers[1].output(frame[1], resolution, depth);
        }
    }
}
