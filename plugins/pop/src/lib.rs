//! Pop · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

use airwindows_dsp::linked::pressure::Envelope;
struct Channel {
    detectors: [Envelope; 2],
    history: [f64; 5],
    thicken: f64,
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            detectors: Default::default(),
            history: [0.0; 5],
            thicken: 1.0,
        }
    }
}
struct Settings {
    threshold: f64,
    makeup: f64,
    release: f64,
    fastest: f64,
    offset: f64,
    wet: f64,
}
impl Channel {
    fn quietest(&mut self, x: f64) -> f64 {
        let mut lowest = if x.abs() > self.history[0].abs() {
            self.history[0]
        } else {
            x
        };
        for (&sample, divisor) in self.history[1..].iter().zip([1.99, 1.98, 1.97, 1.96]) {
            if lowest.abs() > sample.abs() {
                lowest = (lowest + sample) / divisor;
            }
        }
        self.history.rotate_right(1);
        self.history[0] = x;
        lowest.abs()
    }
    fn process(&mut self, dry: f64, delayed: f64, lane: usize, s: &Settings) -> f64 {
        let x = dry * self.thicken + delayed * (1.0 - self.thicken);
        let quiet = self.quietest(x);
        let gain = self.detectors[lane].track(quiet, s.threshold, s.release, s.fastest);
        let coefficient = s.offset + gain.powf(2.0);
        let driven = x * s.makeup;
        let punch = (0.95 - (driven * 0.08).abs()).max(0.65);
        self.thicken = 1.0 - s.wet + s.wet * (coefficient / 5.0 + punch);
        saturate(driven * coefficient, coefficient)
    }
}
fn saturate(x: f64, gain: f64) -> f64 {
    let magnitude = x.abs().min(1.2533141373155);
    let shaped = (magnitude * magnitude).sin() / if magnitude == 0.0 { 1.0 } else { magnitude };
    if x > 0.0 {
        x * gain + shaped * (1.0 - gain)
    } else {
        x * gain - shaped * (1.0 - gain)
    }
}

struct State {
    noise: noise::Stereo,
    channels: [Channel; 2],
    lane: usize,
    cursor: usize,
    delay: Box<[[f64; 2]]>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            noise: Default::default(),
            channels: Default::default(),
            lane: 0,
            cursor: 0,
            delay: vec![[0.0; 2]; 10001].into_boxed_slice(),
        }
    }
}
impl Kernel<3> for State {
    fn reset(&mut self) {
        self.noise = Default::default();
        self.channels = Default::default();
        self.lane = 0;
        self.cursor = 0;
        self.delay.fill([0.0; 2]);
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_intenst, control_output, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        let high_gain_offset = f64::powf(f64::from(control_intenst), 2.0) * 0.023;
        let threshold: f64 = 1.001 - (1.0 - f64::powf(1.0 - f64::from(control_intenst), 5.0));
        let mu_makeup_gain = f64::sqrt(1.0 / threshold);
        let mut release = f64::from(control_intenst) * 100000.0 + 300000.0;
        let mut maxdelay: i32 = (1450.0 * overallscale) as i32;
        if maxdelay > 9999 {
            maxdelay = 9999;
        }
        release /= overallscale;
        let fastest = f64::sqrt(release);
        let output = f64::from(control_output);
        let wet = f64::from(control_dry_wet);

        let settings = Settings {
            threshold,
            makeup: mu_makeup_gain,
            release,
            fastest,
            offset: high_gain_offset,
            wet,
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            self.delay[self.cursor] = dry;
            self.cursor = self
                .cursor
                .checked_sub(1)
                .filter(|i| *i <= maxdelay as usize)
                .unwrap_or(maxdelay as usize);
            let delayed = self.delay[self.cursor];
            let frame = std::array::from_fn(|i| {
                self.channels[i].process(dry[i], delayed[i], self.lane, &settings) * output
            });
            self.lane ^= 1;
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}
