//! Ultralight3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, noise, propagation,
    reverb::ultralight::{Delay, Predelay, delay_lengths},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Ultralight3",
    "rsutl3",
    &[
        Parameter::new("Damping", 0.3).curve(|x| (x * 9.99).trunc()),
        Parameter::new("UnSolid", 0.0).curve(|x| (x * 4.99).trunc()),
        Parameter::new("UnReflc", 0.0).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Predlay", 0.0).curve(|x| (x * 998.0).trunc()),
        Parameter::new("Dry/Wet", 0.5),
        Parameter::new("Frnt/Bk", 0.0),
        Parameter::new("Bot/Top", 0.0),
        Parameter::new("Distnce", 0.0),
    ],
);

const LENGTHS: [[usize; 4]; 4] = [
    [1626, 650, 470, 47],
    [1149, 575, 456, 52],
    [1756, 888, 173, 49],
    [1798, 776, 152, 21],
];

type Row = [f32; 4];
fn diffuse(row: Row) -> Row {
    let [a, b, c, d] = row;
    let sum = -(a + b + c + d);
    row.map(|x| x * 2.0 + sum)
}

#[derive(Default)]
struct Feedback {
    taps: Row,
    highs: Row,
    lows: Row,
}

impl Feedback {
    fn damp(&mut self, solid: usize, reflect: usize) {
        for i in 4 - solid..4 {
            self.highs[i] *= 0.25;
            self.taps[i] -= self.highs[i] * 0.125;
            self.highs[i] += self.taps[i];
        }
        for i in 0..reflect {
            self.taps[i] = (self.taps[i] + self.lows[i]) * 0.5;
            self.lows[i] = self.taps[i];
        }
    }
}

struct State {
    pre: Predelay<1>,
    network: [[Delay<1>; 4]; 4],
    feedback: Feedback,
    previous: [f32; 2],
    current: [f32; 2],
    phase: f32,
    distance: [propagation::FastDistance; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            pre: Predelay::default(),
            network: LENGTHS.map(|row| row.map(Delay::new)),
            feedback: Default::default(),
            previous: [0.0; 2],
            current: [0.0; 2],
            phase: 0.0,
            distance: Default::default(),
            noise: Default::default(),
        }
    }
}

impl State {
    fn reflect(&mut self, input: f32, damping: f32) -> [Row; 2] {
        let mut frame = self.feedback.taps.map(|tap| tap * damping + input);
        let mut floor = [0.0; 4];
        for (stage, lines) in self.network.iter_mut().enumerate() {
            if stage != 0 {
                frame = diffuse(frame);
            }
            for (tap, (line, length)) in frame.iter_mut().zip(lines.iter_mut().zip(LENGTHS[stage]))
            {
                [*tap] = line.push([*tap], length);
            }
            if stage == 2 {
                floor = frame.map(|x| x * 0.25);
            }
        }
        self.feedback.taps = diffuse(frame);
        [floor, frame.map(|x| x * 0.125)]
    }
}

fn position([floor, top]: [Row; 2], back: f32, ceiling: f32) -> [f64; 2] {
    std::array::from_fn(|ch| {
        let low =
            floor[ch + 2] * back * (1.0 - ceiling) + floor[ch] * (1.0 - ceiling) * (1.0 - back);
        let high = top[ch + 2] * back * ceiling + top[ch] * ceiling * (1.0 - back);
        f64::from(low) + f64::from(high)
    })
}

impl Kernel<8> for State {
    fn reset(&mut self) {
        self.pre.reset();
        self.network.iter_mut().flatten().for_each(Delay::reset);
        self.feedback = Default::default();
        self.previous = [0.0; 2];
        self.current = [0.0; 2];
        self.phase = 0.0;
        self.distance = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[damping, solid, reflect, pre, wet, back, ceiling, distance] = params;
        let scale = (1.0 / 48000.0) * sample_rate;
        let step = (1.0 / scale) as f32;
        let lengths = delay_lengths(pre);
        let bypass_pre = pre * 998.0 < 1.0;
        let damping = (damping * 9.99) as usize;
        let decay = 0.0625 - damping as f32 * 0.003125;
        let solid = (solid * 4.99) as usize;
        let reflect = (reflect * 4.99) as usize;
        let distance = f64::from(1.0 - distance).powf(scale + 1.0) as f32;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.float_history_input(*l, *r);
            self.phase += step;
            if self.phase > 0.999_999_9 {
                let mono = ((dry[0] + dry[1]) * 0.5) as f32;
                let [delayed] = self.pre.process([mono], lengths);
                let input = if bypass_pre { mono } else { delayed };
                let room = self.reflect(input, decay);
                self.feedback.damp(solid, reflect);
                let output = if damping == 0 {
                    [f64::from(input); 2]
                } else {
                    position(room, back, ceiling)
                };
                self.previous = self.current;
                self.current = std::array::from_fn(|ch| {
                    (output[ch] * f64::from(wet) + f64::from(dry[ch] as f32 * (1.0 - wet))) as f32
                });
                self.phase = 0.0;
            }
            let frame = std::array::from_fn(|ch| {
                let point = self.previous[ch] + (self.current[ch] - self.previous[ch]) * self.phase;
                self.distance[ch].process(f64::from(point), distance, Precision::Double)
            });
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
