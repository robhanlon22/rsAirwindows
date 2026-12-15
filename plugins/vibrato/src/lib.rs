//! Vibrato · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, propagation};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Vibrato",
    "rsvibr",
    &[
        Parameter::new("Speed", 0.3),
        Parameter::new("Depth", 0.0),
        Parameter::new("FMSpeed", 0.4),
        Parameter::new("FMDepth", 0.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    line: propagation::ModulatedDelay<8192>,
    sweep: f64,
    sweep_b: f64,
    air: [propagation::Air; 2],
    flip: bool,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            line: Default::default(),
            sweep: std::f64::consts::FRAC_PI_2,
            sweep_b: std::f64::consts::FRAC_PI_2,
            air: Default::default(),
            flip: false,
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    fn advance(&mut self, speed: f64, fm_speed: f64, fm_depth: f64) {
        use std::f64::consts::TAU;
        self.sweep += speed + fm_speed * self.sweep_b.sin() * fm_depth;
        self.sweep_b += fm_speed;
        if self.sweep > TAU {
            self.sweep -= TAU;
        }
        if self.sweep < 0.0 {
            self.sweep += TAU;
        }
        if self.sweep_b > TAU {
            self.sweep_b -= TAU;
        }
    }

    fn modulate(&mut self, dry: [f64; 2], depth: f64) -> [f64; 2] {
        let input = std::array::from_fn(|ch| self.air[ch].process(dry[ch], self.flip));
        self.line.record(input);
        let offset = depth + depth * self.sweep.sin();
        let frame = self.line.tap(offset).map(|x| x * 0.5);
        self.flip = !self.flip;
        frame
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.line.reset();
        self.sweep = std::f64::consts::FRAC_PI_2;
        self.sweep_b = std::f64::consts::FRAC_PI_2;
        self.air = Default::default();
        self.flip = false;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [speed, depth, mod_speed, mod_depth, mix] = params.map(f64::from);
        let speed = (0.1 + speed).powf(6.0);
        let depth = depth.powf(3.0) / speed.sqrt() * 4.0;
        let mod_speed = (0.1 + mod_speed).powf(6.0);
        let mod_depth = mod_depth.powf(3.0) / mod_speed.sqrt();
        let wet = mix * 2.0 - 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let output = self.modulate(dry, depth);
            self.advance(speed, mod_speed, mod_depth);
            let frame = if wet != 1.0 {
                std::array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet.abs()))
            } else {
                output
            };
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
