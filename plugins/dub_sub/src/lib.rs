//! DubSub · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, linked::dub, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DubSub",
    "rsdbsb",
    &[
        Parameter::new("TGrind", 0.9),
        Parameter::new("Grd/Out", 0.5).linear(-1.0, 1.0),
        Parameter::new("XOver", 0.74),
        Parameter::new("BsDrive", 1.0),
        Parameter::new("BsVoice", 0.95),
        Parameter::new("BassOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("SbDrive", 0.2),
        Parameter::new("SbVoice", 0.2),
        Parameter::new("SubOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    crossover: dub::Crossover,
    bass: [dub::Bass; 2],
    residue: [i32; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            crossover: Default::default(),
            bass: Default::default(),
            residue: [0, 850010],
            noise: Default::default(),
        }
    }
}

// The original double path uses unipolar, squared outputs.
fn levels(params: &[f32; 10], precision: Precision) -> [f64; 3] {
    let gains = [params[1], params[5], params[8]].map(f64::from);
    if precision.is_single() {
        gains.map(|x| x * 2.0 - 1.0)
    } else {
        let [drive, bass, sub] = gains.map(|x| x.powf(2.0));
        [drive, bass * 0.5, sub * 0.45]
    }
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = dub::Settings::new(params, sample_rate, levels(params, precision));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [
                noise::residue(*l, &mut self.residue[0]),
                noise::residue(*r, &mut self.residue[1]),
            ];
            let (high, low) = self.crossover.split(dry, &settings);
            let seeds = [self.noise.left, self.noise.right];
            let bass = std::array::from_fn(|i| {
                self.bass[i].process(low[i], dry[i] * 10.0, seeds[i], &settings)
            });
            [*l, *r] = self.noise.output(settings.mix(dry, high, bass), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midpoint_is_muted_only_on_the_single_path() {
        assert_eq!(levels(&[0.5; 10], Precision::Single), [0.0; 3]);
        assert_eq!(levels(&[0.5; 10], Precision::Double), [0.25, 0.125, 0.1125]);
    }
}
