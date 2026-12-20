//! Distance3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, propagation};

// Each smoothed slope drives a discontinuity delay, then the next two stages.
type Clocked = airwindows_dsp::resample::Wet<State, 3, 2>;
type Effect =
    airwindows_dsp::ramp::Continuous<Clocked, 3, 0b101, airwindows_dsp::ramp::Reversible<1>>;
airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);

#[derive(Default)]
struct Stage {
    previous: f64,
    slope: f64,
    filtered: f64,
    delay: propagation::Discontinuity,
}

impl Stage {
    fn process(
        &mut self,
        input: f64,
        slew: f64,
        output: f64,
        gain: propagation::Drive,
        first: bool,
    ) -> f64 {
        let driven = input * slew;
        let slope = driven - self.previous;
        let weight = (slope - self.slope).abs() + slew / 2.0;
        self.slope = slope;
        // Stage A measures level changes. B and C track slope changes.
        if !first {
            self.previous = driven;
        }
        self.filtered = (driven / output + self.filtered * weight) / (weight + 1.0);
        self.delay.limited(self.filtered, gain)
    }
}

#[derive(Default)]
struct Channel([Stage; 3]);
impl Channel {
    fn process(&mut self, x: f64, slew: f64, output: f64, gain: propagation::Drive) -> f64 {
        let x = self.0[0].process(x, slew, output, gain, true);
        let x = self.0[1].process(x, slew, output, gain, false);
        self.0[2].process(x, slew, slew, gain, false)
    }
}

#[derive(Default)]
struct State {
    level: airwindows_dsp::ramp::Control,
    channels: [Channel; 2],
    noise: noise::Stereo,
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
        let &[distance, top, mix] = params;
        let distance = f64::from(distance);
        let wet = f64::from(mix);
        let slew = (distance * 100.0 + 0.5) * math::scale(sample_rate);
        let output = slew * (1.0 - distance * 0.333);
        let gain = propagation::Drive::top(top, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let gain = gain.follow(&mut self.level);
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                let processed = self.channels[ch].process(dry[ch], slew, output, gain);
                if wet < 1.0 {
                    dry[ch] * (1.0 - wet) + processed * wet
                } else {
                    processed
                }
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
