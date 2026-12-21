//! Ultralight · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    distance::RoomOutput,
    noise,
    reverb::ultralight::{Delay, Room, RoomClock},
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<RoomOutput<State, 7, 5>, 7, 0b100000>,
    metadata::METADATA
);

const LENGTHS: [[usize; 4]; 4] = [
    [92, 350, 926, 93],
    [78, 932, 936, 841],
    [933, 48, 867, 741],
    [119, 128, 217, 70],
];

struct State {
    clock: RoomClock,
    predelay: Delay,
    room: Room,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            clock: RoomClock::default(),
            predelay: Delay::new(4096),
            room: Room::new(LENGTHS),
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<7> for State {
    fn reset(&mut self) {
        self.clock = RoomClock::default();
        self.predelay.reset();
        self.room.reset();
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
        let [rt60, furnish, solid, reflect, predelay, wet, _] = *params;
        let step = RoomClock::step(sample_rate);
        let decay = 0.0625 - ((f64::from(rt60) * 9.99) as i32) as f32 * 0.003_125;
        // The high-pass peaks at Nyquist with gain (1+a)/(1+a-a*b),
        // where a=1/2, b=1/16. At RT60 zero the loop has no other
        // attenuation. Normalize just these lanes after updating history.
        let highpass_gain = if decay == 0.0625 { 47. / 48. } else { 1. };
        let furnished = (f64::from(furnish) * 4.99) as usize;
        let solid = (f64::from(solid) * 4.99) as usize;
        let reflect = (f64::from(reflect) * 4.99) as usize;
        let length = (f64::from(predelay) * 64.0 * (f64::from(predelay) * 64.0)) as usize;

        for (l, r) in left.iter_mut().zip(right) {
            let admitted = [*l, *r].map(noise::float_history_sample);
            let input = self.noise.high_gain_input(admitted[0], admitted[1]);
            if let Some(down) = self.clock.accumulate(input, step) {
                let delayed = self.predelay.push(down, length);
                let sum = self.room.process(delayed, decay, furnished);
                self.room.damp_highs(reflect..4);
                self.room.damp_lows(solid..4, 0.5, 0.0625, highpass_gain);
                self.clock.push(sum.map(|x| x * 0.0625));
            }
            let mixed = self.clock.mix(admitted, wet);
            let frame = mixed;
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}

#[test]
fn zero_distance_keeps_the_dry_signal_at_host_rate() {
    airwindows_validation::checks::assert_direct_path(&DESCRIPTOR);
}

#[test]
fn an_ordinary_tone_keeps_its_level_through_the_infinite_tail() {
    let params = [0., 0., 1., 1., 0., 1., 0.];
    let tail = |amplitude: f64| {
        let mut fx = (DESCRIPTOR.create)();
        let mut left = vec![0.; 3 * 48000];
        for (i, x) in left[..48000].iter_mut().enumerate() {
            *x = amplitude * (std::f64::consts::TAU * 997. * i as f64 / 48000.).sin();
        }
        for l in left.chunks_mut(960) {
            fx.process(48000., &params, l, &mut [0.; 960]);
        }
        left.split_off(2 * 48000)
    };
    let loud = tail(0.25);
    assert!(loud.iter().any(|x| x.abs() > 0.5));
    for (a, b) in loud.into_iter().zip(tail(0.125)) {
        assert!((a - 2. * b).abs() < 1e-6);
    }
}
