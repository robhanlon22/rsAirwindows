//! Five bandpasses evenly spaced on the Region control scale.
use super::{Bandpass, Coefficients, Lowpass, limits::Direct};
use crate::{Precision, clip, math, noise};

#[derive(Debug)]
struct Band {
    tuning: Coefficients,
    compensation: f64,
    drive: f64,
    mix: f64,
}

#[derive(Debug)]
pub struct Bands([Band; 5]);
impl Bands {
    pub fn new(rate: f64, first: f64, last: f64, poles: f64) -> Self {
        let middle = (first + last) * 0.5;
        let points = [
            first,
            (first + middle) * 0.5,
            middle,
            (middle + last) * 0.5,
            last,
        ];
        let spread = 1.001 - (first - last).abs();
        let [a, b, c, d] = math::stage_mix(poles);
        let levels = [1.0, a, b, c, d];
        Self(std::array::from_fn(|i| {
            let frequency = (points[i].powf(3.0) * 20000.0 / rate).max(9e-05);
            Band {
                tuning: Coefficients::tune::<Bandpass>(frequency, super::REGION_Q),
                compensation: frequency.sqrt() * 6.4 * spread,
                drive: 0.75 + frequency * poles * 37.0,
                mix: levels[i],
            }
        }))
    }
}

#[derive(Debug, Default)]
pub struct Region([Direct; 5]);
impl Region {
    pub fn process(&mut self, mut frame: [f64; 2], bands: &Bands) -> [f64; 2] {
        for (stage, band) in self.0.iter_mut().zip(&bands.0) {
            if band.mix <= 0.0 {
                break;
            }
            let input = frame.map(|x| clip::sine(x * band.drive));
            let filtered = stage
                .filter(input, band.tuning)
                .map(|x| x / band.compensation);
            stage.bound::<4096>();
            frame = math::mix(frame, filtered, band.mix);
        }
        frame
    }
}

/// ZRegion2 ramps filter coefficients even when a section is bypassed.
/// Drive and compensation change immediately. Inactive histories freeze.
#[derive(Debug, Default)]
pub struct RampedRegion([super::sections::RampedSection; 5]);
impl RampedRegion {
    pub fn tune(&mut self, bands: &Bands) {
        for (stage, band) in self.0.iter_mut().zip(&bands.0) {
            stage.ramp_from_zero(band.tuning);
        }
    }
    pub fn process(
        &mut self,
        mut frame: [f64; 2],
        bands: &Bands,
        poles: f64,
        ramp: crate::ramp::Ramp,
    ) -> [f64; 2] {
        let [a, b, c, d] = math::stage_mix(poles);
        for ((stage, band), level) in self.0.iter_mut().zip(&bands.0).zip([1.0, a, b, c, d]) {
            if level <= 0.0 {
                break;
            }
            let input = frame.map(|x| clip::sine(x * band.drive));
            let filtered = stage.filter(input, ramp).map(|x| x / band.compensation);
            stage.bound::<4096>();
            frame = math::mix(frame, filtered, level);
        }
        frame
    }
}

#[derive(Debug, Default)]
pub struct Isolator {
    stages: [Direct; 3],
    noise: noise::Stereo,
}

impl Isolator {
    pub fn render(
        &mut self,
        precision: Precision,
        frequency: f64,
        gains: Option<[f64; 2]>,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let tuning = [0.5, 0.6180339887498949, 1.618033988749895]
            .map(|q| Coefficients::tune::<Lowpass>(frequency, q));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [*l, *r];
            let mut frame = self.noise.input(*l, *r).map(f64::sin);
            for (stage, coeffs) in self.stages.iter_mut().zip(tuning) {
                frame = stage.filter(frame, coeffs);
                stage.bound::<4096>();
            }
            // Bypass returns the original input while the filters keep tracking.
            let output = if let Some([high, low]) = gains {
                std::array::from_fn(|ch| {
                    let bass = frame[ch].clamp(-1.0, 1.0).asin();
                    bass * low + (dry[ch] - bass) * high
                })
            } else {
                dry
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
