//! Signal chain common to Mastering, Mastering2 and MasteringMono.
//! Mastering2 inserts a side filter after input drive. The mono AU runs
//! independent channels and always uses its single-precision dither path.

mod dither;

use crate::{Menu, Precision, clip::ClipOnly2, noise, resample::Parallel};
use dither::{Dither, Mode};

#[derive(Debug)]
pub struct Settings {
    rate: f64,
    controls: [f32; 6],
    dither: Mode,
}

impl Settings {
    pub fn new(
        rate: f64,
        [glue, scope, skronk, girth, drive, dither]: [f32; 6],
        menu: Menu,
        precision: Precision,
    ) -> Self {
        Self {
            rate,
            controls: [0., glue, scope, skronk, girth, drive],
            dither: Mode::new(menu.index(dither), crate::quantize::depth(rate), precision),
        }
    }

    #[must_use]
    pub fn with_sidepass(mut self, amount: f32) -> Self {
        self.controls[0] = amount;
        self
    }
}

// Air's fourth difference, the two Kalman forecasts, ClipOnly2's
// lookahead and Sinew form one nonlinear chain. Run just that chain
// on its design grid. Dither remains the last operation, once per
// host sample, including when the analog stage produces no tick.
#[derive(Debug, Default)]
struct Analog {
    clock: Parallel<[f32; 6]>,
    tone: Option<([f32; 6], Tone)>,
}

impl Analog {
    fn reset(&mut self) {
        self.clock.reset();
        self.tone = None;
    }

    #[inline]
    fn process(
        &mut self,
        input: [f64; 2],
        settings: &Settings,
        render: impl FnOnce([f64; 2], &Tone) -> [f64; 2],
    ) -> [f64; 2] {
        if let Some((frame, controls)) = self.clock.capture(input, [0.; 2], settings.controls) {
            if self
                .tone
                .as_ref()
                .is_some_and(|(current, _)| *current != controls)
            {
                self.tone = None;
            }
            let (_, tone) = self
                .tone
                .get_or_insert_with(|| (controls, Tone::new(controls)));
            self.clock
                .push(render(frame.map(|x| x * tone.drive_in), tone));
        }
        let frame = self.clock.frame_with_lookahead::<1>().0;
        if settings.rate == 44_100. {
            frame
        } else {
            frame.map(ClipOnly2::guard_return)
        }
    }
}

#[derive(Debug)]
struct Tone {
    side: f64,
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
}

impl Tone {
    fn new([side, glue, scope, skronk, girth, drive]: [f32; 6]) -> Self {
        let glue = f64::from(glue);
        let skronk = f64::from(skronk);
        let girth = f64::from(girth);
        let drive = f64::from(drive) - 0.5;

        let mut treble = Band::new(f64::from(scope) - 0.5);
        if treble.gain > 1.0 {
            treble.gain = treble.gain.powf(4.);
        }
        let bass_zoom = girth * 0.5 - 0.25;
        Self {
            side: f64::from(side).powf(3.) * 0.1,
            drive_in: drive + 1.0,
            drive_out: -drive * drive.abs() + 1.0,
            air_limit: 0.3,
            air_mix: 0.457 - 0.017,
            bass_cutoff: 0.35 - skronk * 0.25,
            sub_cutoff: 0.45 + skronk * 0.25,
            treble,
            mid: Band::new(skronk - 0.5),
            bass: Band {
                zoom: bass_zoom,
                gain: -bass_zoom * bass_zoom.abs() + 1.0,
            },
            sub_gain: (girth * 0.25 - 0.125 + 1.0).max(1.0),
            slew_threshold: 0.25 + (1.0 - glue) * 0.333,
            slew_depth: 1.0 - (1.0 - glue).powf(2.0),
        }
    }
}

#[derive(Debug, Default)]
pub struct Stereo {
    analog: Analog,
    left: Channel,
    right: Channel,
    noise: noise::Stereo,
}

impl Stereo {
    pub fn prepared(c: crate::Preparation) -> Self {
        Self {
            analog: Analog {
                clock: Parallel::prepared(c),
                tone: Default::default(),
            },
            left: Default::default(),
            right: Default::default(),
            noise: Default::default(),
        }
    }
    pub fn reset(&mut self) {
        self.analog.reset();
        self.left = Default::default();
        self.right = Default::default();
        self.noise = Default::default();
    }

    pub fn process_block(
        &mut self,
        left: &mut [f64],
        right: &mut [f64],
        settings: &Settings,
        mut filter: impl FnMut([f64; 2], f64) -> [f64; 2],
    ) {
        if left.is_empty() {
            return;
        }
        self.analog.clock.start_full_window(settings.rate);
        self.left.dither.begin(settings.dither, settings.rate);
        self.right.dither.begin(settings.dither, settings.rate);
        for (l, r) in left.iter_mut().zip(right) {
            // Drive can raise the guard above Dark's quiet threshold.
            // NJAD can give even a small positive input a leading digit.
            let input = if matches!(settings.dither, Mode::Njad | Mode::Dark(_)) {
                self.noise.high_gain_input(*l, *r)
            } else {
                self.noise.input(*l, *r)
            };
            let frame = self.analog.process(input, settings, |frame, tone| {
                let [a, b] = filter(frame, tone.side);
                [self.left.process(a, tone), self.right.process(b, tone)]
            });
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
struct Channel {
    air: Air,
    bass: Kalman,
    sub: Kalman,
    clip: ClipOnly2,
    last_sinew: f64,
    dither: Dither,
}

#[derive(Debug, Default)]
pub struct Mono {
    analog: Analog,
    channel: Channel,
}

impl Mono {
    pub fn prepared(c: crate::Preparation) -> Self {
        Self {
            analog: Analog {
                clock: Parallel::prepared(c),
                tone: Default::default(),
            },
            channel: Default::default(),
        }
    }
    pub fn reset(&mut self) {
        self.analog.reset();
        self.channel = Default::default();
    }

    pub fn mono_block(&mut self, samples: &mut [f64], settings: &Settings, seed: &mut u32) {
        if samples.is_empty() {
            return;
        }
        self.analog.clock.start_full_window(settings.rate);
        self.channel.dither.begin(settings.dither, settings.rate);
        for sample in samples {
            let input = if matches!(settings.dither, Mode::Njad | Mode::Dark(_)) {
                noise::high_gain_denormal(*sample, *seed)
            } else {
                noise::denormal(*sample, *seed)
            };
            let [output, _] = self.analog.process([input, 0.], settings, |[x, _], tone| {
                [self.channel.process(x, tone), 0.]
            });
            *sample = self.channel.dither.mono(output, settings.dither, seed);
        }
    }
}

impl Channel {
    fn process(&mut self, input: f64, settings: &Tone) -> f64 {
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

    fn limit_slew(&mut self, sample: f64, settings: &Tone) -> f64 {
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
    fn low_pass(&mut self, input: f64, settings: &Tone) -> f64 {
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

#[test]
fn drive_does_not_keep_dark_above_its_quiet_threshold() {
    let menu = Menu::new(&["Dark", "TenNines", "TPDF", "Paul", "NJAD", "Bypass"]);
    let settings = |mode| {
        Settings::new(
            44100.,
            [0., 0.5, 0.5, 0.5, 1., mode],
            menu,
            Precision::Double,
        )
    };
    let mut channel = Mono::default();
    let mut seed = noise::Stereo::default().left;
    // Nine bypass frames select a large positive draw. Dark keeps that seed.
    channel.mono_block(&mut [0.; 9], &settings(1.), &mut seed);
    let mut l = vec![0.; 8192];
    l[0] = -0.125;
    channel.mono_block(&mut l, &settings(0.), &mut seed);
    assert!(l[1] < -0.1);
    assert!(l[4096..].iter().all(|x| *x == 0.));
}
