//! Five bandpasses evenly spaced on the Region control scale.
use super::{
    Bandpass, Coefficients, Lowpass,
    direct::{Direct, Silence},
    feedback::Swept,
};
use crate::{Precision, clip, math, noise, ramp, stages};

/// Keep the five overlapping bandpasses and their saturation on the
/// same physical timeline. Only the wet signal crosses both filters.
pub type Clocked<T> = ramp::Continuous<crate::resample::Wet<Endpoint<T>, 5, 4>, 5, 0b10000>;

/// At depth zero the first band uses the distance to Last for gain
/// compensation, but not the direction of the remaining four bands.
/// Keep their last active direction while fading depth in either
/// direction. A mirrored edit in the dormant range cannot retune a tail.
#[derive(Debug, Default)]
pub struct Endpoint<T> {
    above: Option<bool>,
    inner: ramp::Continuous<T, 5, 0b01111>,
}

impl<T: crate::Kernel<5>> crate::Kernel<5> for Endpoint<T> {
    fn reset(&mut self) {
        self.above = None;
        self.inner.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mut p = *params;
        let [_, first, last, depth, _] = p;
        let above = self.above.get_or_insert(first < 0.5);
        if depth != 0. {
            *above = last > first;
        } else if (last > first) != *above {
            let reflected = 2. * f64::from(first) - f64::from(last);
            // Only the exactly equivalent point preserves first-band gain.
            if (0. ..=1.).contains(&reflected) && f64::from(reflected as f32) == reflected {
                p[2] = reflected as f32;
            }
        }
        self.inner.render(precision, rate, &p, left, right);
    }
}

#[derive(Debug, Clone, Copy)]
struct Band {
    warped: f64,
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
        let design = |point: f64, mix| {
            let frequency = (point.powf(3.0) * 20000.0 / 44100.).max(9e-05);
            let drive = 0.75 + frequency * poles * 37.0;
            // A suspended band tracks drive only. Its stored tuning still
            // belongs to the last active sample and controls the release.
            if mix == 0. {
                return Band {
                    drive,
                    mix,
                    warped: 0.,
                    tuning: Coefficients::default(),
                    compensation: 0.,
                };
            }
            let warped = (std::f64::consts::PI * (frequency / math::scale(rate))).tan();
            Band {
                warped,
                tuning: Coefficients::from_warped::<Bandpass>(warped, super::REGION_Q),
                compensation: frequency.sqrt() * 6.4 * spread,
                drive,
                mix,
            }
        };
        // When First and Last coincide each section has exactly the same
        // center. The depth, histories and gain transfers remain independent.
        if first == last {
            let band = design(first, 1.);
            Self(levels.map(|mix| Band { mix, ..band }))
        } else {
            Self(std::array::from_fn(|i| design(points[i], levels[i])))
        }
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
    /// Tuning and depth are constant for one host block in XRegion and ZRegion.
    pub fn prepare(&mut self, bands: &Bands, frames: usize) -> RegionBlock<'_> {
        let stored = self.previous.get_or_insert(*bands);
        let count = bands.0.iter().take_while(|b| b.mix > 0.).count();
        let (active, idle) = self.depth.split(&mut self.stages, count, frames);
        // Keep the last active tuning for each suspended section. An
        // expired section, like a never-used one, has no stored gain.
        for (i, (old, next)) in stored.0[count..]
            .iter_mut()
            .zip(&bands.0[count..])
            .enumerate()
        {
            if i >= idle.len() {
                old.mix = 0.;
            }
            // Track the depth control even when the filter is idle.
            old.drive = next.drive;
        }
        // Only active stages can carry a tail through a change of tuning.
        let mut downstream = 1.;
        for ((stage, old), next) in active.iter_mut().zip(&mut stored.0).zip(&bands.0).rev() {
            if old.mix == 0. {
                downstream *=
                    super::retune::upstream_gain(1., next.drive / next.compensation, next.mix);
                *old = *next;
                continue;
            }
            if downstream == 1. && old.levels() == next.levels() {
                old.mix = next.mix;
                continue;
            }
            let gain = carry_gain(old.levels(), next.levels(), next.mix, &mut downstream);
            stage.retune(old.tuning, next.tuning, gain);
            *old = *next;
        }
        RegionBlock {
            active,
            idle,
            bands: stored,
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
        self.silence
            .advance(frame, self.idle, |i| idle[i].tuning.pole_radius());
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

/// ZRegion2 receives each point of the continuous ramp at the design
/// rate. It always consumed the coefficient endpoint. Transfer each active
/// section once at that point, then run every sample through the same poles.
#[derive(Debug, Default)]
pub struct TransposedRegion {
    // A zero compensation marks a section that has no active history.
    last: [[f64; 3]; 5],
    stages: [Swept; 5],
    depth: stages::DampedDepth<5, 2>,
}

impl TransposedRegion {
    pub fn prepare<'a>(
        &'a mut self,
        bands: &'a Bands,
        frames: usize,
        quiet: [usize; 2],
    ) -> TransposedBlock<'a> {
        let count = bands.0.iter().take_while(|b| b.mix > 0.).count();
        if let Some((idle, missed)) = self.depth.advance(count, frames, quiet, |i| {
            self.stages[i].clear_history();
            self.last[i] = [0.; 3];
        }) {
            for stage in &mut self.stages[idle] {
                stage.release(missed);
            }
        }
        for (old, next) in self.last[count..].iter_mut().zip(&bands.0[count..]) {
            old[0] = next.drive;
        }
        let mut downstream = 1.;
        let active = &mut self.stages[..count];
        for ((stage, last), band) in active.iter_mut().zip(&mut self.last).zip(&bands.0).rev() {
            let next = band.levels();
            if downstream == 1. && *last == next {
                continue;
            }
            if last[1] == 0. {
                downstream *=
                    super::retune::upstream_gain(1., band.drive / band.compensation, band.mix);
            } else {
                let gain = carry_gain(*last, next, band.mix, &mut downstream);
                for z in &mut stage.state.history {
                    z.z1 *= gain;
                    z.z2 *= gain;
                }
            }
            *last = next;
            stage.retune(band.tuning);
        }
        TransposedBlock { active, bands }
    }
}

#[derive(Debug)]
pub struct TransposedBlock<'a> {
    active: &'a mut [Swept],
    bands: &'a Bands,
}

impl TransposedBlock<'_> {
    #[inline]
    pub fn process(&mut self, mut frame: [f64; 2]) -> [f64; 2] {
        for (stage, band) in self.active.iter_mut().zip(&self.bands.0) {
            let input = frame.map(|x| clip::sine(x * band.drive));
            let filtered = stage
                .state
                .filter(input, stage.coefficients)
                .map(|x| x / band.compensation);
            stage.state.bound::<4096>();
            frame = math::mix(frame, filtered, band.mix);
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
    /// Ease the last 1/127 of travel to the equivalent dry mix.
    /// This depends only on the current settings. Isolator can still
    /// switch on every sample, while Isolator2 ramps the result.
    pub fn crossover<const N: usize>(mut settings: [f32; N]) -> [f32; N] {
        const { assert!(N == 3 || N == 4) }
        let high = f64::from(settings[N - 2]);
        let resonance = if N == 4 { f64::from(settings[1]) } else { 0. };
        let distance = (1. - f64::from(settings[0]))
            .max(resonance)
            .max(high)
            .max(1. - f64::from(settings[N - 1]));
        settings[N - 2] = (high + (1. - high) * (1. - ramp::engagement(distance))) as f32;
        settings
    }

    pub fn render(
        &mut self,
        precision: Precision,
        frequency: f64,
        gains: Option<[f64; 2]>,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let tuning = [0.5, 0.6180339887498949, std::f64::consts::GOLDEN_RATIO]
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

/// A fully open low-pass explicitly bypasses the original filter. In
/// gain space that is High=Low=1. Ramp to that equivalent mix before
/// splitting off the dry branch, so a one-frame visit to the endpoint
/// cannot insert a single dry sample into a phase-shifted waveform.
#[derive(Debug, Default)]
pub struct IsolatorControls<T, const N: usize>(
    ramp::Continuous<crate::resample::Calibrated<T, N>, N>,
);

impl<T: crate::Kernel<N> + crate::resample::Direct<N>, const N: usize> crate::Kernel<N>
    for IsolatorControls<T, N>
{
    fn prepared(c: crate::Preparation) -> Self {
        Self(crate::Kernel::prepared(c))
    }
    fn reset(&mut self) {
        self.0.reset();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Isolator::crossover(*params);
        self.0.render(precision, rate, &settings, left, right);
    }
}

#[cfg(test)]
mod tests {
    use super::{Bands, Region};

    #[test]
    fn transposed_blocks_match_individual_endpoints_across_depth_changes() {
        use super::TransposedRegion;
        let mut blocks = TransposedRegion::default();
        let mut ticks = TransposedRegion::default();
        for (index, (first, last, depth, len)) in [
            (0.5, 0.5, 1., 40),
            (0.38, 0.7, 0.25, 109),
            (0.7, 0.04, 0.75, 81),
            (0.25, 0.1875, 0., 2047),
            (0.25, 0.3125, 1., 43),
            (0.1, 0.5, 0.2, 2048),
            (0.4, 0.4, 1., 64),
        ]
        .into_iter()
        .enumerate()
        {
            let bands = Bands::new(44_100., first, last, depth);
            let quiet = [usize::from(index % 2 == 1), usize::from(index % 3 == 2)];
            let mut block = blocks.prepare(&bands, len, quiet.map(|x| x * len));
            for i in 0..len {
                let input = std::array::from_fn(|ch| {
                    if quiet[ch] > 0 {
                        -0.
                    } else {
                        (i as f64 * 0.137).sin()
                    }
                });
                let expected = ticks.prepare(&bands, 1, quiet).process(input);
                let actual = block.process(input);
                assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
            }
        }
    }

    #[test]
    fn skipped_bands_keep_their_last_active_tuning() {
        let rate = 44100.;
        let run = |last| {
            let mut region = Region::default();
            let settings = Bands::new(rate, 0.5, 0.25, 1.);
            let mut active = region.prepare(&settings, 128);
            for i in 0..128 {
                let x = 0.125 * (std::f64::consts::TAU * 1000. * f64::from(i) / rate).cos();
                active.process([x, -x]);
            }
            // Equal spread keeps the first (only active) band identical.
            let skipped = Bands::new(rate, 0.5, last, 0.);
            let mid = region.prepare(&skipped, 1).process([0.; 2]);
            let mut resumed = region.prepare(&settings, 128);
            let tail = std::array::from_fn::<_, 128, _>(|_| resumed.process([0.; 2]));
            (mid, tail)
        };
        let (middle, tail) = run(0.25);
        assert!(tail.iter().flatten().any(|x| x.abs() > 0.05));
        assert_eq!((middle, tail), run(0.75));
        assert!((tail[0][0].sin() - 0.700347035).abs() < 1e-7);
    }

    #[test]
    fn opening_a_band_for_the_first_time_ignores_earlier_inactive_tunings() {
        let resume = |last| {
            let mut region = Region::default();
            let bypassed = Bands::new(44100., 0.25, last, 0.);
            region.prepare(&bypassed, 1).process([0.125, -0.125]);
            let bands = Bands::new(44100., 0.25, 0.1875, 1.);
            let mut active = region.prepare(&bands, 128);
            std::array::from_fn::<_, 128, _>(|_| active.process([0.; 2]))
        };
        assert_eq!(resume(0.1875), resume(0.3125));
    }
}
