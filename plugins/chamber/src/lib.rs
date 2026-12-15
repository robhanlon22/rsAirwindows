//! Chamber · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, math, noise,
    resample::Interpolator,
    reverb::galactic::{Tank, chamber_lengths, lowpass},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Chamber",
    "rscham",
    &[
        Parameter::new("Bigness", 0.35),
        Parameter::new("Longness", 0.35),
        Parameter::new("Liteness", 0.35),
        Parameter::new("Darkness", 0.35),
        Parameter::new("Wetness", 0.35),
    ],
);

const RATIO: f64 = 0.6180339887498949;

#[derive(Debug)]
struct State {
    tank: Tank,
    input_high: [f64; 2],
    input_low: [f64; 2],
    output_low: [f64; 2],
    previous: [[f64; 2]; 4],
    interpolation: Interpolator,
    smooth: [[f64; 3]; 2],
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
            interpolation: Interpolator::default(),
            smooth: [[0.0; 3]; 2],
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
        self.interpolation = Interpolator::default();
        self.smooth = [[0.0; 3]; 2];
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
        let [size, length, light, dark, mix] = params.map(f64::from);
        let size = size.powf(2.0) * 0.9 + 0.1;
        let regen = (1.0 - (1.0 - length).powf(6.0)) * 0.123;
        let highpass = light.powf(2.0) / scale.sqrt();
        let lowpass_amount = (1.0 - dark.powf(2.0)) / scale.sqrt();
        let damping = size * 0.381966011250105;
        let lengths = chamber_lengths((19900.0 * size) as usize, RATIO);
        let wet_gain = (mix * 2.0).clamp(0.0, 1.0);
        let dry_gain = (2.0 - mix * 2.0).clamp(0.0, 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let bass = lowpass(&mut self.input_high, dry, highpass);
            let above = std::array::from_fn(|ch| dry[ch] - bass[ch]);
            let input = lowpass(&mut self.input_low, above, lowpass_amount);
            if self.interpolation.advance() {
                self.tank.smooth_feedback(&mut self.previous, damping);
                self.interpolation
                    .push(self.tank.process(input, &lengths, regen));
            }
            let frame = self.interpolation.frame();
            let wet: [f64; 2] = std::array::from_fn(|ch| {
                self.interpolation.smooth(frame[ch], &mut self.smooth[ch])
            });
            let wet = lowpass(&mut self.output_low, wet, lowpass_amount);
            let mixed = std::array::from_fn(|ch| wet[ch] * wet_gain + dry[ch] * dry_gain);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
