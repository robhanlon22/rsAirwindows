//! Ultralight2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    distance::{Depth, Distance},
    noise,
    reverb::ultralight::{Predelay, Room, RoomClock, delay_lengths},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const LENGTHS: [[usize; 4]; 4] = [
    [1317, 40, 71, 74],
    [2139, 65, 350, 2025],
    [654, 686, 384, 257],
    [1743, 1764, 217, 1751],
];

struct State {
    clock: RoomClock,
    monitor: airwindows_dsp::ramp::Switch,
    predelay: Predelay<2>,
    room: Room,
    distance: Distance,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            clock: RoomClock::default(),
            monitor: Default::default(),
            predelay: Predelay::default(),
            room: Room::new(LENGTHS),
            distance: Distance::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.clock = RoomClock::default();
        self.monitor = Default::default();
        self.predelay.reset();
        self.room.reset();
        self.distance = Distance::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [damping, solid, reflect, predelay, wet, distance] = *params;
        let step = RoomClock::step(sample_rate);
        let bypass_predelay = if precision.is_single() {
            predelay * 998.0 < 1.0
        } else {
            f64::from(predelay) * 998.0 < 1.0
        };
        let lengths = delay_lengths(predelay);
        let damping = (damping * 9.99) as usize;
        let decay = 0.0625 - damping.max(1) as f32 * 0.003_125;
        let solid = (solid * 4.99) as usize;
        let reflect = (reflect * 4.99) as usize;
        let depth = Depth::new(distance);
        let amount = Distance::coefficient(48000., sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let admitted = [*l, *r].map(noise::float_history_sample);
            let input = self.noise.input(admitted[0], admitted[1]);
            if let Some(dry) = self.clock.accumulate(input, step) {
                // Keep predelay running even when listening to the direct tap.
                let predelayed = self.predelay.process(dry, lengths);
                let source = if bypass_predelay { dry } else { predelayed };
                // Damping zero auditions the predelay alone. Let the room
                // ring out at its longest finite decay without new input.
                let send = if damping == 0 { [0.; 2] } else { source };
                let sum = self.room.process(send, decay, 0);
                self.room.damp_lows(4 - solid..4, 0.25, 0.125, 1.);
                self.room.damp_highs(0..reflect);
                let blend = self.monitor.advance(damping == 0, sample_rate.min(48000.)) as f32;
                self.clock.push(std::array::from_fn(|i| {
                    source[i] * blend + sum[i] * 0.0625 * (1. - blend)
                }));
            }
            // Both paths advance the seeds without dither.
            self.noise.advance_decorrelated();
            let mixed = self.clock.mix(admitted, wet);
            [*l, *r] = self.distance.process(mixed, &depth, amount, sample_rate);
        }
    }
}

#[test]
fn zero_distance_keeps_the_dry_signal_at_host_rate() {
    airwindows_validation::checks::assert_direct_path(&DESCRIPTOR);
}
