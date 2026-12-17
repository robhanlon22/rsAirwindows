//! Chamber · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    resample::Smoothed,
    reverb::RoomHistory,
    reverb::galactic::{Tank, chamber_lengths, lowpass},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const RATIO: f64 = 0.6180339887498949;

fn room_size(control: f32) -> f64 {
    f64::from(control).powf(2.0) * 0.9 + 0.1
}

#[derive(Debug)]
struct State {
    tank: Tank,
    history: RoomHistory<3, 4>,
    input_high: [f64; 2],
    input_low: [f64; 2],
    output_low: [f64; 2],
    previous: [[f64; 2]; 4],
    interpolation: Smoothed,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            history: RoomHistory::default(),
            tank: Tank::new(chamber_lengths(19900, RATIO)),
            input_high: [0.0; 2],
            input_low: [0.0; 2],
            output_low: [0.0; 2],
            previous: [[0.0; 2]; 4],
            interpolation: Smoothed::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.tank.reset();
        self.history = RoomHistory::default();
        self.input_high = [0.0; 2];
        self.input_low = [0.0; 2];
        self.output_low = [0.0; 2];
        self.previous = [[0.0; 2]; 4];
        self.interpolation = Smoothed::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(sample_rate);
        self.interpolation.configure(scale);
        let size = room_size(params[0]);
        let lengths = |size: f64| chamber_lengths((19900.0 * size) as usize, RATIO);
        let moving = self.tank.prepare_chamber(
            &mut self.history,
            size,
            self.interpolation.updates(left.len()),
            lengths,
        );

        if moving {
            self.process_block::<true>(precision, scale, params, left, right);
        } else {
            self.process_block::<false>(precision, scale, params, left, right);
        }
    }
}

impl State {
    fn process_block<const MOVING: bool>(
        &mut self,
        precision: Precision,
        scale: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [controls @ .., wetness] = *params;
        let [_, length, light, dark] = controls.map(f64::from);
        let regen = (1.0 - (1.0 - length).powf(6.0)) * 0.123;
        let highpass = light.powf(2.0) / scale.sqrt();
        let lowpass_amount = (1.0 - dark.powf(2.0)) / scale.sqrt();
        let damping = room_size(params[0]) * 0.381966011250105;

        let balance = math::WetDry::new(wetness);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let bass = lowpass(&mut self.input_high, dry, highpass);
            let above = std::array::from_fn(|ch| dry[ch] - bass[ch]);
            let input = lowpass(&mut self.input_low, above, lowpass_amount);
            if self.interpolation.advance() {
                self.tank.smooth_feedback(&mut self.previous, damping);
                let wet = self
                    .tank
                    .process_chamber::<MOVING>(input, regen, &mut self.history);
                self.interpolation.push(wet);
            }
            let wet = self.interpolation.frame();
            let wet = lowpass(&mut self.output_low, wet, lowpass_amount);
            let mixed = balance.mix(wet, dry);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
