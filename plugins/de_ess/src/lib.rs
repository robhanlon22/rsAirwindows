//! DeEss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

// The alternate ratio lanes and nonlinear filter share the detector clock.
impl airwindows_dsp::resample::Direct<3> for State {
    fn direct(input: [f64; 2], _p: &[f32; 3]) -> [f64; 2] {
        input
    }
}
type Clocked = airwindows_dsp::resample::Calibrated<State, 3>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked, 3>, metadata::METADATA);

struct Channel {
    previous: f64,
    older: f64,
    ratio: [f64; 2],
    low: [f64; 2],
    source: i32,
}

impl Channel {
    fn new(source: i32) -> Self {
        Self {
            previous: 0.0,
            older: 0.0,
            ratio: [1.0; 2],
            low: [0.0; 2],
            source,
        }
    }

    fn acceleration(&mut self, x: f64) -> f64 {
        let slope = x - self.previous;
        let scaled = slope / 1.3;
        let delta = slope * scaled - (self.previous - self.older) * scaled;
        self.older = self.previous;
        self.previous = x;
        (delta * (delta / 1.3)).abs()
    }

    fn reduce<const RELEASE: bool>(&mut self, input: f64, lane: usize, settings: &Settings) -> f64 {
        let &Settings {
            intensity,
            maximum,
            filter,
        } = settings;
        let x = noise::residue(input, &mut self.source);
        let motion = self.acceleration(x);
        let sense = (1.0 + intensity * intensity * motion).min(intensity);
        // The input may temporarily take the signed coefficient to
        // zero or below. Release old audio only near a closed Freq.
        let mut previous = self.low[lane];
        if RELEASE {
            previous = math::release_near_dc(previous, filter);
        }
        let low = update_filter(previous, x, (1.0 - x.abs()) * filter);
        self.low[lane] = low;
        let ratio = &mut self.ratio[lane];
        *ratio = if intensity == 0. {
            1.
        } else if *ratio < sense {
            let attack = 7.0 + motion * 1024.0;
            (*ratio * attack + sense) / (attack + 1.0)
        } else {
            1.0 + (*ratio - 1.0) / (1.0 + 0.01 / sense)
        };
        *ratio = ratio.min(maximum);
        low + (x - low) / *ratio
    }
}

struct State {
    channels: [Channel; 2],
    lane: usize,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            channels: [Channel::new(0), Channel::new(850010)],
            lane: 0,
            noise: Default::default(),
        }
    }
}
// Isolated peaks above unity give the original filter a negative weight.
// Preserve those transients, but bound the filter memory to full scale so
// consecutive peaks cannot amplify it indefinitely. The dry path is untouched.
fn update_filter(previous: f64, input: f64, amount: f64) -> f64 {
    (previous * (1.0 - amount) + input * amount).clamp(-1.0, 1.0)
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[intense, max_ds, freq] = params;
        let scale = math::scale(sample_rate);
        let intensity = f64::from(intense).powf(5.) * (8192. / scale);
        let maximum = 1. / 10_f64.powf((f64::from(max_ds) - 1.) * 48. / 20.);
        let filter = f64::from(freq).powf(2.) / scale;

        let settings = Settings {
            intensity,
            maximum,
            filter,
        };
        // Freq is fixed for the block. Keep damping out of the
        // per-sample path at ordinary cutoffs.
        if filter < math::NEAR_DC {
            self.process::<true>(precision, &settings, left, right);
        } else {
            self.process::<false>(precision, &settings, left, right);
        }
    }
}

struct Settings {
    intensity: f64,
    maximum: f64,
    filter: f64,
}

impl State {
    fn process<const RELEASE: bool>(
        &mut self,
        precision: Precision,
        settings: &Settings,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let a = self.channels[0].reduce::<RELEASE>(*l, self.lane, settings);
            let b = self.channels[1].reduce::<RELEASE>(*r, self.lane, settings);
            self.lane ^= 1;
            [*l, *r] = self.noise.output([a, b], precision);
        }
    }
}
