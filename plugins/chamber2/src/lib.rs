//! Chamber2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise,
    reverb::{
        RoomTap,
        galactic::{Tank, chamber_lengths},
    },
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Return<State, 4, 3, true>,
    4,
    0b1000,
>;

const RATIO: f64 = 0.6180339887498949;

#[derive(Debug)]
struct State {
    tank: Tank,
    predelay: RoomTap,
    previous: [[f64; 2]; 4],

    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tank: Tank::chamber2(),
            predelay: RoomTap::recall(99),
            previous: [[0.0; 2]; 4],

            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.tank.reset();
        self.predelay.reset();
        self.previous = [[0.0; 2]; 4];

        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [delay, regen, thickness, _] = params.map(f64::from);
        let size = delay * 0.9 + 0.1;
        let regen = (1.0 - (1.0 - regen).powf(2.0)) * 0.123;
        let ratio = RATIO + (1.0 - RATIO) * (1.0 - thickness);
        let damping = (1.0 - ratio) * 0.381966011250105;
        let predelay = (9900.0 * size).sqrt() as usize;
        let lengths = chamber_lengths((9900.0 * size) as usize, ratio);
        for (l, r) in left.iter_mut().zip(right) {
            let send = self.noise.input(*l, *r);
            let input = self.predelay.push(send, predelay);
            self.tank.smooth_feedback(&mut self.previous, damping);
            let wet = self.tank.process(input, &lengths, regen);
            // Only the first and third feedback lines cross channels.
            self.tank.cross_feedback(&[0, 2]);
            [*l, *r] = self.noise.output(wet, precision);
        }
    }
}
