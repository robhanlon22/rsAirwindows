//! Chamber2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    resample::WetClock,
    reverb::{
        RoomTap,
        galactic::{Tank, chamber_lengths},
    },
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const RATIO: f64 = 0.6180339887498949;

#[derive(Debug)]
struct State {
    tank: Tank,
    predelay: RoomTap,
    previous: [[f64; 2]; 4],
    interpolation: WetClock,
    blend: airwindows_dsp::ramp::Controls<2>,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tank: Tank::chamber2(),
            predelay: RoomTap::recall(99),
            previous: [[0.0; 2]; 4],
            interpolation: WetClock::default(),
            blend: Default::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.tank.reset();
        self.predelay.reset();
        self.previous = [[0.0; 2]; 4];
        self.interpolation = WetClock::default();
        self.blend = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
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
        let balance = math::WetDry::new(params[3]);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(send) = self.interpolation.input(dry, sample_rate) {
                let input = self.predelay.push(send, predelay);
                self.tank.smooth_feedback(&mut self.previous, damping);
                self.interpolation
                    .push(self.tank.process(input, &lengths, regen));
                // Only the first and third feedback lines cross channels.
                self.tank.cross_feedback(&[0, 2]);
            }
            let wet = self.interpolation.smooth();
            let mixed = balance.ramped(&mut self.blend, sample_rate).mix(wet, dry);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
