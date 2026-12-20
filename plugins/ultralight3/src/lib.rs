//! Ultralight3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise, propagation,
    reverb::ultralight::{FixedDelay, Predelay, RoomClock, delay_lengths, feedback},
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<
            State,
            8,
            airwindows_dsp::distance::Routing<4, true>,
            48000,
        >,
        8,
        0b11110000,
    >,
    metadata::METADATA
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
    clock: RoomClock,
    monitor: airwindows_dsp::ramp::Switch,
    pre: Predelay<1>,
    network: [[FixedDelay<1>; 4]; 4],
    feedback: Feedback,
    distance: [propagation::FastDistance; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            clock: RoomClock::default(),
            monitor: Default::default(),
            pre: Predelay::default(),
            network: LENGTHS.map(|row| row.map(FixedDelay::new)),
            feedback: Default::default(),
            distance: Default::default(),
            noise: Default::default(),
        }
    }
}

impl State {
    fn reflect(&mut self, input: f32, damping: f32) -> [Row; 2] {
        let mut frame = self
            .feedback
            .taps
            .map(|tap| feedback(tap * damping) + input);
        let mut floor = [0.0; 4];
        for (stage, lines) in self.network.iter_mut().enumerate() {
            if stage != 0 {
                frame = diffuse(frame);
            }
            for (tap, line) in frame.iter_mut().zip(lines) {
                [*tap] = line.process([*tap]);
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
        self.clock = RoomClock::default();
        self.monitor = Default::default();
        self.pre.reset();
        self.network
            .iter_mut()
            .flatten()
            .for_each(FixedDelay::reset);
        self.feedback = Default::default();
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
        let step = RoomClock::step(sample_rate);
        let lengths = delay_lengths(pre);
        let bypass_pre = pre * 998.0 < 1.0;
        let damping = (damping * 9.99) as usize;
        let decay = 0.0625 - damping.max(1) as f32 * 0.003125;
        let solid = (solid * 4.99) as usize;
        let reflect = (reflect * 4.99) as usize;
        // FastDistance2 colors even its nearest setting. Introduce it
        // continuously over the first eighth of the knob's travel.
        let amount = (f64::from(distance) * 8.).min(1.);
        let distance = f64::from(1.0 - distance).powf(scale + 1.0) as f32;
        for (l, r) in left.iter_mut().zip(right) {
            let admitted = [*l, *r].map(noise::float_history_sample);
            let dry = self.noise.input(admitted[0], admitted[1]);
            if let Some(input) = self.clock.accumulate(dry, step) {
                let mono = (input[0] + input[1]) * 0.5;
                let [delayed] = self.pre.process([mono], lengths);
                let input = if bypass_pre { mono } else { delayed };
                // Damping zero auditions the predelay. Drain the old room
                // at the longest finite decay without charging it again.
                let room = self.reflect(if damping == 0 { 0. } else { input }, decay);
                self.feedback.damp(solid, reflect);
                let room = position(room, back, ceiling);
                let blend = self.monitor.advance(damping == 0, sample_rate.min(48000.));
                self.clock
                    .push(room.map(|x| (f64::from(input) * blend + x * (1. - blend)) as f32));
            }
            let mixed = self.clock.mix(admitted, wet);
            let frame = std::array::from_fn(|ch| {
                // The distance filter also stores f32 velocities. Keep the
                // same headroom as the room input, independently per channel.
                let source = noise::float_history_sample(mixed[ch]);
                let point = self.distance[ch].process(source, distance, Precision::Double);
                point * amount + mixed[ch] * (1. - amount)
            });
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}

#[test]
fn zero_distance_keeps_the_dry_signal_at_host_rate() {
    airwindows_validation::checks::assert_direct_path(&DESCRIPTOR);
}
