//! DeEss · Airwindows (MIT)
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
        let delta = slope * (slope / 1.3) - (self.previous - self.older) * (slope / 1.3);
        self.older = self.previous;
        self.previous = x;
        (delta * (delta / 1.3)).abs()
    }
    fn reduce(
        &mut self,
        input: f64,
        lane: usize,
        intensity: f64,
        maximum: f64,
        filter: f64,
    ) -> f64 {
        let x = noise::residue(input, &mut self.source);
        let motion = self.acceleration(x);
        let attack = 7.0 + motion * 1024.0;
        let sense = (1.0 + intensity * intensity * motion).min(intensity);
        let low = update_filter(self.low[lane], x, (1.0 - x.abs()) * filter);
        self.low[lane] = low;
        let ratio = &mut self.ratio[lane];
        *ratio = if *ratio < sense {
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
        let &[control_intense, control_max_ds, control_freq] = params;
        let overallscale = math::scale(sample_rate);
        let intensity = f64::powf(f64::from(control_intense), 5.0) * (8192.0 / overallscale);
        let maxdess: f64 = 1.0 / f64::powf(10.0, (f64::from(control_max_ds) - 1.0) * 48.0 / 20.0);
        let iir_amount = f64::powf(f64::from(control_freq), 2.0) / overallscale;

        for (l, r) in left.iter_mut().zip(right) {
            let a = self.channels[0].reduce(*l, self.lane, intensity, maxdess, iir_amount);
            let b = self.channels[1].reduce(*r, self.lane, intensity, maxdess, iir_amount);
            self.lane ^= 1;
            [*l, *r] = self.noise.output([a, b], precision);
        }
    }
}
