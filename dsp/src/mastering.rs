//! Signal chain common to Mastering, Mastering2 and MasteringMono.
//! Mastering2 inserts a side filter after input drive. The mono AU runs
//! independent channels and always uses its single-precision dither path.

mod dither;

use crate::{clip::ClipOnly2, math, noise, Menu, Precision};
use dither::{Dither, Mode};

#[derive(Debug)]
pub(crate) struct Settings {
    drive_in: f64,
    drive_out: f64,
    air_limit: f64,
    air_mix: f64,
    bass_cutoff: f64,
    sub_cutoff: f64,
    treble: Band,
    mid: Band,
    bass: Band,
    sub_gain: f64,
    slew_threshold: f64,
    slew_depth: f64,
    dither: Mode,
}

impl Settings {
    pub(crate) fn new(
        rate: f64,
        [glue, scope, skronk, girth, drive, dither]: [f32; 6],
        menu: Menu,
        precision: Precision,
    ) -> Self {
        let scale = math::scale(rate);
        let glue = f64::from(glue);
        let skronk = f64::from(skronk);
        let girth = f64::from(girth);
        let drive = f64::from(drive) - 0.5;

        let mut treble = Band::new(f64::from(scope) - 0.5);
        if treble.gain > 1.0 {
            treble.gain = treble.gain.powf(3.0 + scale.sqrt());
        }
        let bass_zoom = girth * 0.5 - 0.25;
        Self {
            drive_in: drive + 1.0,
            drive_out: -drive * drive.abs() + 1.0,
            air_limit: 0.3 * scale.sqrt(),
            air_mix: 0.457 - 0.017 * scale,
            bass_cutoff: 0.35 - skronk * 0.25,
            sub_cutoff: 0.45 + skronk * 0.25,
            treble,
            mid: Band::new(skronk - 0.5),
            bass: Band {
                zoom: bass_zoom,
                gain: -bass_zoom * bass_zoom.abs() + 1.0,
            },
            sub_gain: (girth * 0.25 - 0.125 + 1.0).max(1.0),
            slew_threshold: (0.25 + (1.0 - glue) * 0.333) / scale,
            slew_depth: 1.0 - (1.0 - glue).powf(2.0),
            dither: Mode::new(menu.index(dither), scale, precision),
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct Stereo {
    left: Channel,
    right: Channel,
    noise: noise::Stereo,
}

impl Stereo {
    pub(crate) fn process_block(
        &mut self,
        left: &mut [f64],
        right: &mut [f64],
        settings: &Settings,
        mut filter: impl FnMut([f64; 2]) -> [f64; 2],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r).map(|x| x * settings.drive_in);
            let [filtered_l, filtered_r] = filter(input);
            let frame = [
                self.left.process(filtered_l, settings),
                self.right.process(filtered_r, settings),
            ];
            [*l, *r] = Dither::stereo(
                [&mut self.left.dither, &mut self.right.dither],
                frame,
                settings.dither,
                &mut self.noise,
            );
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct Channel {
    air: Air,
    bass: Kalman,
    sub: Kalman,
    clip: ClipOnly2,
    last_sinew: f64,
    dither: Dither,
}

impl Channel {
    pub(crate) fn mono(&mut self, sample: f64, settings: &Settings, seed: &mut u32) -> f64 {
        let input = noise::denormal(sample, *seed) * settings.drive_in;
        let output = self.process(input, settings);
        self.dither.mono(output, settings.dither, seed)
    }

    fn process(&mut self, input: f64, settings: &Settings) -> f64 {
        let mid = self.air.low_pass(input, settings);
        let bass = self.bass.low_pass(mid, settings.bass_cutoff);
        let sub = self.sub.low_pass(bass, settings.sub_cutoff);

        // Recombine from the lowest band upward to preserve rounding.
        let mixed = sub * settings.sub_gain
            + settings.bass.shape(bass - sub)
            + settings.mid.shape(mid - bass)
            + settings.treble.shape(input - mid);
        let clipped = self.clip.process(mixed * settings.drive_out);
        self.limit_slew(clipped, settings)
    }

    fn limit_slew(&mut self, sample: f64, settings: &Settings) -> f64 {
        let last = self.last_sinew;
        let limit = settings.slew_threshold * (last * last).cos();
        let change = sample - last;
        self.last_sinew = if -change > limit {
            last - limit
        } else if change > limit {
            last + limit
        } else {
            sample
        };
        sample * (1.0 - settings.slew_depth) + self.last_sinew * settings.slew_depth
    }
}

/// Split off the highest band using four previous samples and their differences.
#[derive(Debug, Default)]
struct Air {
    history: [f64; 4],
    gain: f64,
    previous: f64,
}

impl Air {
    fn low_pass(&mut self, input: f64, settings: &Settings) -> f64 {
        let [a, b, c, d] = self.history;
        let [s1, s2, s3, s4] = [a - input, b - a, c - b, d - c];
        let [a1, a2, a3] = [s2 - s1, s3 - s2, s4 - s3];
        let [j1, j2] = [a2 - a1, a3 - a2];
        let prediction = -(a + s3 + j2 - (j2 + j1) * 0.5);
        self.gain = (self.gain * 0.5 + (input - prediction).abs() * 0.5).min(settings.air_limit);
        self.history = [self.gain * prediction + input, a, b, c];
        let low = input - (prediction * 0.5 + input * settings.air_mix);
        let average = (low + self.previous) * 0.5;
        self.previous = low;
        average
    }
}

/// Adaptive crossover used twice, first for bass and then for sub-bass.
#[derive(Debug, Default)]
struct Kalman {
    history: [f64; 3],
    slew: [f64; 3],
    acceleration: [f64; 2],
    jerk: f64,
    estimate: f64,
    gain: f64,
    previous: f64,
}

impl Kalman {
    fn low_pass(&mut self, input: f64, cutoff: f64) -> f64 {
        let [a, b, c] = self.history;
        for (state, delta) in self.slew.iter_mut().zip([a - input, b - a, c - b]) {
            *state = (*state + delta) * 0.5;
        }
        let [s1, s2, s3] = self.slew;
        let [low, high] = &mut self.acceleration;
        *low = (*low + (s2 - s1)) * 0.5;
        *high = (*high + (s3 - s2)) * 0.5;
        self.jerk = (self.jerk + (*high - *low)) * 0.5;
        self.estimate = (self.estimate + (a + s2 + self.jerk)) * 0.5;
        self.gain =
            ((self.gain + (input - self.estimate).abs() * cutoff * 8.0) * 0.5).min(cutoff * 0.5);
        self.estimate += input * (1.0 - (0.68 + cutoff * 0.157));
        let next = self.gain * self.estimate + (1.0 - self.gain) * input;
        self.history = [next, a, b];
        let average = (self.estimate + self.previous) * 0.5;
        self.previous = self.estimate;
        average
    }
}

#[derive(Debug)]
struct Band {
    zoom: f64,
    gain: f64,
}

impl Band {
    fn new(zoom: f64) -> Self {
        Self {
            zoom,
            gain: zoom * zoom.abs() + 1.0,
        }
    }

    fn shape(&self, sample: f64) -> f64 {
        use crate::clip::SINE_LIMIT as LIMIT;
        let shaped = if self.zoom > 0.0 {
            let angle = (sample * LIMIT).clamp(-LIMIT, LIMIT);
            sample * (1.0 - self.zoom) + angle.sin() * self.zoom
        } else if self.zoom < 0.0 && sample != 0.0 {
            let angle = sample.abs() * LIMIT;
            let recessed = if angle > LIMIT {
                1.0
            } else {
                1.0 - angle.cos()
            };
            let amount = recessed * self.zoom * LIMIT;
            if sample > 0.0 {
                sample * (1.0 + self.zoom) - amount
            } else {
                sample * (1.0 + self.zoom) + amount
            }
        } else {
            sample
        };
        shaped * self.gain
    }
}
