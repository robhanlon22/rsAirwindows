//! Five bandpasses evenly spaced on the Region control scale.
use super::{
    Bandpass, Coefficients, Lowpass,
    direct::{Direct, Silence},
};
use crate::{Precision, clip, math, noise, ramp, stages};

#[derive(Debug, Clone, Copy)]
struct Band {
    warped: f64,
    radius: f64,
    tuning: Coefficients,
    compensation: f64,
    drive: f64,
    mix: f64,
}

impl Band {
    fn levels(&self) -> [f64; 3] {
        [self.drive, self.compensation, self.warped]
    }
}

// Work backwards through the five bands. Stored audio can pass through four
// more gain stages after the controls change. Count each gain once.
fn carry_gain(
    [old_drive, old_compensation, old_frequency]: [f64; 3],
    [drive, compensation, frequency]: [f64; 3],
    mix: f64,
    downstream: &mut f64,
) -> f64 {
    let overlap = super::retune::band_overlap(old_frequency, frequency, super::REGION_Q);
    let gain = *downstream * overlap * (compensation / old_compensation).min(1.);
    let available = (old_drive / old_compensation * overlap).max(1.);
    *downstream *= super::retune::upstream_gain(available, drive / compensation, mix);
    gain
}

#[derive(Debug, Clone, Copy)]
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
            let warped = (std::f64::consts::PI * frequency).tan();
            let tuning = Coefficients::from_warped::<Bandpass>(warped, super::REGION_Q);
            Band {
                warped,
                radius: tuning.pole_radius(),
                tuning,
                compensation: frequency.sqrt() * 6.4 * spread,
                drive: 0.75 + frequency * poles * 37.0,
                mix: levels[i],
            }
        }))
    }
}

#[derive(Debug, Default)]
pub struct Region {
    silence: Silence,
    previous: Option<Bands>,
    stages: [Direct; 5],
    depth: stages::Depth<5>,
}
impl Region {
    fn retune(&mut self, bands: &Bands) {
        let Some(old) = self.previous.replace(*bands) else {
            return;
        };
        let mut downstream = 1.0;
        for ((stage, prev), next) in self.stages.iter_mut().zip(old.0).zip(&bands.0).rev() {
            let gain = carry_gain(prev.levels(), next.levels(), next.mix, &mut downstream);
            stage.retune(prev.tuning, next.tuning, gain);
        }
    }

    /// Tuning and depth are constant for one host block in XRegion and ZRegion.
    pub fn prepare<'a>(&'a mut self, bands: &'a Bands, frames: usize) -> RegionBlock<'a> {
        self.retune(bands);
        let count = bands.0.iter().take_while(|band| band.mix > 0.).count();
        let (active, idle) = self.depth.split(&mut self.stages, count, frames);
        RegionBlock {
            active,
            idle,
            bands,
            silence: &mut self.silence,
        }
    }
}

/// Active and temporarily bypassed filters for a single block.
#[derive(Debug)]
pub struct RegionBlock<'a> {
    active: &'a mut [Direct],
    idle: &'a mut [Direct],
    bands: &'a Bands,
    silence: &'a mut Silence,
}

impl RegionBlock<'_> {
    pub fn process(&mut self, mut frame: [f64; 2]) -> [f64; 2] {
        let (bands, idle) = self.bands.0.split_at(self.active.len());
        self.silence.advance(frame, self.idle, |i| idle[i].radius);
        for (stage, band) in self.active.iter_mut().zip(bands) {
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
/// Drive and compensation must follow the same ramp as the poles.
#[derive(Debug, Default)]
pub struct RampedRegion {
    levels: [ramp::Targets<3>; 5],
    last: Option<[[f64; 3]; 5]>,
    stages: [super::sections::RampedSection; 5],
    depth: stages::DampedDepth<5, 2>,
}
impl RampedRegion {
    fn retune_levels(&mut self, current: [[f64; 3]; 5], mixes: [f64; 5]) {
        if self.last.as_ref() == Some(&current) {
            return;
        }
        let Some(previous) = self.last.replace(current) else {
            return;
        };
        let mut downstream = 1.0;
        for i in (0..self.stages.len()).rev() {
            let gain = carry_gain(previous[i], current[i], mixes[i], &mut downstream);
            self.stages[i].attenuate(gain);
        }
    }

    pub fn tune(&mut self, bands: &Bands) -> [ramp::Block<3>; 5] {
        std::array::from_fn(|i| {
            let band = &bands.0[i];
            self.stages[i].retune(band.tuning);
            self.levels[i].update(band.levels())
        })
    }

    pub fn process(
        &mut self,
        mut frame: [f64; 2],
        gains: &[ramp::Block<3>; 5],
        poles: f64,
        ramp: ramp::Ramp,
        quiet: [usize; 2],
    ) -> [f64; 2] {
        let [a, b, c, d] = math::stage_mix(poles);
        let levels = [1., a, b, c, d];
        let count = stages::count(&levels);
        if let Some((idle, missed)) = self
            .depth
            .advance(count, 1, quiet, |i| self.stages[i].clear())
        {
            for stage in &mut self.stages[idle] {
                stage.release(missed);
            }
        }
        let values = std::array::from_fn(|i| gains[i].at_or_hold(ramp));
        self.retune_levels(values, levels);
        for ((stage, [drive, compensation, _]), level) in
            self.stages[..count].iter_mut().zip(values).zip(levels)
        {
            let input = frame.map(|x| clip::sine(x * drive));
            let filtered = stage.filter(input, ramp).map(|x| x / compensation);
            stage.bound::<4096>();
            frame = math::mix(frame, filtered, level);
        }
        frame
    }
}

#[derive(Debug, Default)]
pub struct Isolator {
    last: Option<[Coefficients; 3]>,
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
        if let Some(previous) = self.last.replace(tuning) {
            for ((stage, old), next) in self.stages.iter_mut().zip(previous).zip(tuning) {
                stage.retune(old, next, 1.);
            }
        }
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
