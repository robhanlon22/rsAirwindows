//! Chamber · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    resample::WetClock,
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
    input_high: [f64; 2],
    input_low: [f64; 2],
    output_low: [f64; 2],
    previous: [[f64; 2]; 4],
    interpolation: WetClock,
    blend: airwindows_dsp::ramp::Controls<2>,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tank: Tank::new(chamber_lengths(19900, RATIO)),
            input_high: [0.0; 2],
            input_low: [0.0; 2],
            output_low: [0.0; 2],
            previous: [[0.0; 2]; 4],
            interpolation: WetClock::default(),
            blend: Default::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.tank.reset();
        self.input_high = [0.0; 2];
        self.input_low = [0.0; 2];
        self.output_low = [0.0; 2];
        self.previous = [[0.0; 2]; 4];
        self.interpolation = WetClock::default();
        self.blend = Default::default();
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
        let size = room_size(params[0]);
        let lengths = chamber_lengths((19900.0 * size) as usize, RATIO);
        let [controls @ .., wetness] = *params;
        let [_, length, light, dark] = controls.map(f64::from);
        let regen = (1.0 - (1.0 - length).powf(6.0)) * 0.123;
        let highpass = light.powf(2.0);
        let lowpass_amount = 1.0 - dark.powf(2.0);
        let damping = size * 0.381966011250105;

        let balance = math::WetDry::new(wetness);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(input) = self.interpolation.input(dry, sample_rate) {
                let bass = lowpass(&mut self.input_high, input, highpass);
                let above = std::array::from_fn(|ch| input[ch] - bass[ch]);
                let send = lowpass(&mut self.input_low, above, lowpass_amount);
                self.tank.smooth_feedback(&mut self.previous, damping);
                let wet = self.tank.process(send, &lengths, regen);
                self.interpolation
                    .push(lowpass(&mut self.output_low, wet, lowpass_amount));
            }
            let wet = self.interpolation.smooth();
            let mixed = balance.ramped(&mut self.blend, sample_rate).mix(wet, dry);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
