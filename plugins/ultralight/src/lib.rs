//! Ultralight · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    distance::{Depth, Distance},
    noise,
    reverb::ultralight::{Delay, Room},
};
use std::array;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const LENGTHS: [[usize; 4]; 4] = [
    [92, 350, 926, 93],
    [78, 932, 936, 841],
    [933, 48, 867, 741],
    [119, 128, 217, 70],
];

struct State {
    predelay: Delay,
    room: Room,
    distance: Distance,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            predelay: Delay::new(4096),
            room: Room::new(LENGTHS),
            distance: Distance::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    // Single precision rounds the wet contribution before adding the dry
    // signal and uses a float accumulator in the distance filter.
    fn mix(&mut self, dry: [f64; 2], sum: [f32; 2], wet: f32, depth: &Depth, precision: Precision) {
        if precision.is_single() {
            let mixed = array::from_fn(|ch| {
                let reverb = (f64::from(sum[ch]) * 0.0625) as f32;
                (f64::from(reverb * wet) + f64::from(dry[ch] as f32) * (1.0 - f64::from(wet)))
                    as f32
            });
            self.distance.push_f32(mixed, depth);
        } else {
            let wet = f64::from(wet);
            let mixed =
                array::from_fn(|ch| f64::from(sum[ch]) * 0.0625 * wet + dry[ch] * (1.0 - wet));
            self.distance.push(mixed, depth);
        }
    }
}

impl Kernel<7> for State {
    fn reset(&mut self) {
        self.predelay.reset();
        self.room.reset();
        self.distance = Distance::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [rt60, furnish, solid, reflect, predelay, wet, distance] = *params;
        let step = (1.0 / ((1.0 / 48_000.0) * sample_rate)) as f32;
        let decay = 0.0625 - ((f64::from(rt60) * 9.99) as i32) as f32 * 0.003_125;
        // The high-pass peaks at Nyquist with gain (1+a)/(1+a-a*b),
        // where a=1/2, b=1/16. At RT60 zero the loop has no other
        // attenuation. Normalize just these lanes after updating history.
        let highpass_gain = if decay == 0.0625 { 47. / 48. } else { 1. };
        let furnished = (f64::from(furnish) * 4.99) as usize;
        let solid = (f64::from(solid) * 4.99) as usize;
        let reflect = (f64::from(reflect) * 4.99) as usize;
        let length = (f64::from(predelay) * 64.0 * (f64::from(predelay) * 64.0)) as usize;
        let depth = Depth::new(distance);

        for (l, r) in left.iter_mut().zip(right) {
            if self.distance.advance(step) {
                let dry = self.noise.float_history_input(*l, *r);
                let delayed = self.predelay.push(dry.map(|x| x as f32), length);
                let sum = self.room.process(delayed, decay, furnished);
                self.room.damp_highs(reflect..4);
                self.room.damp_lows(solid..4, 0.5, 0.0625, highpass_gain);
                self.mix(dry, sum, wet, &depth, precision);
            }
            [*l, *r] = self
                .noise
                .output_decorrelated(self.distance.frame(), precision);
        }
    }
}
