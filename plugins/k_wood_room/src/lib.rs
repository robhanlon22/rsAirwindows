//! kWoodRoom · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise,
    reverb::{
        CaptureFade, Clock, PositionedEarly,
        matrix::{LateMatrix, Topology},
        render::Accumulator,
    },
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::reverb::EarlyReturn<State>;

const LATE_DELAYS: [[usize; 6]; 6] = [
    [154, 832, 109, 685, 33, 12],
    [27, 30, 339, 499, 296, 169],
    [169, 831, 15, 411, 238, 68],
    [0, 8, 655, 581, 465, 173],
    [3, 96, 573, 243, 30, 188],
    [291, 11, 372, 574, 100, 598],
];

#[derive(Default, Clone)]
struct Band {
    sampler: Accumulator,
    lowpass: [f64; 2],
}

impl Band {
    fn accumulate(&mut self, input: [f64; 2], clock: &Clock) -> Option<[f64; 2]> {
        self.sampler
            .accumulate(input, clock.step, 1.0, clock.phase_reset())
    }

    fn output(&mut self, clock: &Clock, gain: f64) -> [f64; 2] {
        let frame = self.sampler.interpolate(clock.trim(), gain);
        self.lowpass = std::array::from_fn(|ch| {
            frame[ch] * clock.step + self.lowpass[ch] * (1.0 - clock.step)
        });
        self.lowpass
    }
}

struct State {
    early: PositionedEarly,
    late: LateMatrix,
    room: Band,
    filter: CaptureFade<Band>,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            early: PositionedEarly::new(LATE_DELAYS),
            late: LateMatrix::new(LATE_DELAYS),
            room: Default::default(),
            filter: Default::default(),
            noise: Default::default(),
        }
    }
}
impl State {
    fn reflect(
        &mut self,
        input: [f64; 2],
        regen: f64,
        level: f64,
        clock: Clock,
        rate: f64,
    ) -> [f64; 2] {
        let early = self.early.first_reflection(input);
        let residual = std::array::from_fn(|ch| input[ch] - early[ch]);
        let late = self
            .late
            .process(residual, regen, 0.001953125, Topology::Householder);
        let filtered = self.filter.render(clock, rate, |filter, clock| {
            if let Some(frame) = filter.accumulate(late, clock) {
                filter.sampler.push(frame);
            }
            filter.output(clock, 0.125)
        });
        std::array::from_fn(|ch| filtered[ch] + early[ch] * level)
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.early.reset();
        self.late.reset();
        self.room = Default::default();
        self.filter = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[regen, derez, filter, early, position, _] = params;
        let feedback = (0.0009765625 + 0.0009765625 + 0.001953125) * 0.3333333;
        let regen = (1.0 - (1.0 - f64::from(regen)).powf(1.618033988749894)) * feedback;
        let rate = Clock::room(derez);
        let filter = Clock::filter(filter);
        let level = f64::from(early).powf(2.0);
        self.early.set_position(position);
        for (l, r) in left.iter_mut().zip(right) {
            let frame = self.noise.high_gain_input(*l, *r);
            if let Some(input) = self.room.accumulate(frame, &rate) {
                let response = self.reflect(input, regen, level, filter, rate.ticks_per_second());
                self.room.sampler.push(response);
            }
            let output = self.room.output(&rate, -0.25);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
