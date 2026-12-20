//! kChamberAR · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, biquad,
    console::curve::zero_channel,
    linked::curve::Follower,
    noise,
    resample::WetClock,
    reverb::{self, Banks, Diffusion, Early, diffuse_five},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Return<State, 5, 4, true>,
    5,
    0b10000,
>;

type Frame = [f64; 2];
const EARLY: [[usize; 3]; 3] = [[17, 503, 43], [71, 653, 353], [641, 5, 439]];
const DELAYS: [[usize; 5]; 5] = [
    [263, 103, 43, 349, 109],
    [71, 173, 11, 311, 331],
    [5, 353, 359, 7, 23],
    [367, 29, 313, 3, 251],
    [383, 191, 17, 233, 101],
];

// The descending head takes at most one second to complete a lap.
const MAX_PREDELAY: usize = WetClock::BASE as usize;

#[derive(Debug)]
struct Predelay {
    frames: Box<[[f64; 2]]>,
    previous: [f64; 2],
    position: f64,
    lap: usize,
    readable: usize,
}

impl Default for Predelay {
    fn default() -> Self {
        Self {
            frames: vec![[0.0; 2]; MAX_PREDELAY].into_boxed_slice(),
            previous: [0.0; 2],
            position: 0.0,
            lap: 0,
            readable: 0,
        }
    }
}

impl Predelay {
    fn reset(&mut self) {
        // The first trip after reset writes every crossed slot and
        // returns silence. No need to clear the whole tape at once.
        self.lap = 0;
        self.readable = 0;
        self.previous = [0.0; 2];
        self.position = 0.0;
    }

    fn process(&mut self, input: [f64; 2], speed: f64, length: usize) -> [f64; 2] {
        // A shorter rate takes effect only as the descending head
        // crosses zero. The previous lap wrote exactly its own prefix.
        if self.position < speed {
            self.readable = std::mem::replace(&mut self.lap, length);
        }
        let crossed = airwindows_dsp::delay::retreat(&mut self.position, speed, length);
        let increment = [
            (input[0] - self.previous[0]) / speed,
            (input[1] - self.previous[1]) / speed,
        ];
        // Shorter delays move faster. Fill every crossed frame so changing
        // speed never exposes a gap between adjacent input samples.
        for cursor in crossed {
            self.frames[cursor] = self.previous;
            self.previous[0] += increment[0];
            self.previous[1] += increment[1];
        }
        self.previous = input;
        let read = self.position as usize;
        if read < self.readable {
            self.frames[read]
        } else {
            [0.; 2]
        }
    }
}

fn average(input: f64, previous: &mut f64) -> f64 {
    (input + std::mem::replace(previous, input)) * 0.5
}

fn smooth(mut frame: Frame, history: &mut [Frame; 2]) -> Frame {
    for stage in history {
        frame = std::array::from_fn(|ch| average(frame[ch], &mut stage[ch]));
    }
    frame
}

fn highpass(input: Frame, memory: &mut Frame, amount: f64) -> Frame {
    std::array::from_fn(|ch| {
        memory[ch] = memory[ch] * (1.0 - amount) + input[ch] * amount;
        input[ch] - memory[ch]
    })
}

#[derive(Debug, Default)]
struct Input {
    feedback: Frame,
    low_cut: [Frame; 2],
    before_delay: biquad::Stereo,
    after_delay: biquad::Stereo,
    smoothing: [Frame; 2],
}

struct Settings {
    pad: f64,
    speed: f64,
    regen: f64,
    low_cut: f64,
    length: usize,
}

impl Input {
    fn process(&mut self, input: Frame, predelay: &mut Predelay, settings: &Settings) -> Frame {
        let send =
            std::array::from_fn(|ch| input[ch] * settings.pad + self.feedback[ch] * settings.regen);
        let [l, r] = highpass(send, &mut self.low_cut[0], settings.low_cut).map(zero_channel);
        let filtered = [self.before_delay.left(l), self.before_delay.right(r)];
        self.feedback = predelay.process(filtered, settings.speed, settings.length);
        let [l, r] = highpass(self.feedback, &mut self.low_cut[1], settings.low_cut);
        let filtered = [self.after_delay.left(l), self.after_delay.right(r)];
        smooth(filtered, &mut self.smoothing)
    }
}

#[derive(Debug, Default)]
struct Tail {
    feedback: [[f64; 5]; 2],
    bandpass: biquad::Stereo,
    smoothing: [Frame; 2],
}

impl Tail {
    fn process(&mut self, delays: &mut Banks<5>, input: Frame) -> Frame {
        let mut taps: [[f64; 5]; 2] =
            std::array::from_fn(|ch| self.feedback[ch].map(|value| input[ch] + value * 0.0002825));
        for stage in 0..5 {
            if stage != 0 {
                taps = taps.map(diffuse_five);
            }
            for (ch, bank) in delays.iter_mut().enumerate() {
                for (delay, tap) in bank[stage].iter_mut().zip(&mut taps[ch]) {
                    *tap = delay.process(*tap);
                }
            }
            if stage == 0 {
                taps[0][0] = self.bandpass.left(taps[0][0]);
                taps[1][0] = self.bandpass.right(taps[1][0]);
            }
            if stage >= 3 {
                for (ch, row) in taps.iter_mut().enumerate() {
                    row[1] = average(row[1], &mut self.smoothing[stage - 3][ch]);
                }
            }
        }
        self.feedback = taps.map(diffuse_five);
        let [left, right] = &mut self.feedback;
        // The first two returns cross channels, the last three stay local.
        left[..2].swap_with_slice(&mut right[..2]);
        taps.map(|[a, b, c, d, e]| (a + b + c + d + e) * 0.0016)
    }
}

#[derive(Debug, Default)]
struct Output {
    gain: [Follower<1>; 2],
    smoothing: [Frame; 2],
}

impl Output {
    fn process(&mut self, reflections: Frame, tail: Frame, dry: Frame) -> Frame {
        let frame = std::array::from_fn(|ch| {
            self.gain[ch].room_return(tail[ch] + reflections[ch] * 0.25, 1., dry)
        });
        smooth(frame, &mut self.smoothing)
    }
}

fn decode(x: f64) -> f64 {
    let x = x.clamp(-2.8, 2.8);
    x * 2.0 / (2.8274333882308 - x.abs())
}

#[derive(Debug)]
struct State {
    predelay: Predelay,
    early: Early,
    delays: Banks<5>,
    input: Input,
    tail: Tail,
    output: Output,

    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            predelay: Predelay::default(),
            early: Early::fixed(EARLY, Diffusion::Difference),
            delays: reverb::delay_banks(DELAYS),
            input: Input::default(),
            tail: Tail::default(),
            output: Output::default(),

            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.predelay.reset();
        self.early.reset();
        reverb::reset_banks(&mut self.delays);
        self.input = Input::default();
        self.tail = Tail::default();
        self.output = Output::default();

        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [pad, delay, regen, low_cut, _] = params.map(f64::from);
        let rate = WetClock::BASE;
        let settings = Settings {
            pad,
            speed: (1.0 - delay).powf(3.0) * 80.0 + 1.0,
            regen: regen.powf(2.0) * 0.618,
            low_cut: (low_cut + 0.02) * 1000.0 / rate,
            length: rate as usize,
        };
        self.tail.bandpass.tune_bandpass(3059.0 / rate, 0.0166464);
        self.input
            .before_delay
            .tune_bandpass(217.0 / rate, 0.0039204);
        self.input
            .after_delay
            .tune_bandpass(217.0 / rate, 0.0039204);
        for (l, r) in left.iter_mut().zip(right) {
            let sample = self.noise.input(*l, *r);
            let input = self.input.process(sample, &mut self.predelay, &settings);
            let reflections = self.early.sum(input);
            let tail = self.tail.process(&mut self.delays, input);
            let output = self.output.process(reflections, tail, sample);
            let wet = output.map(decode);
            [*l, *r] = self.noise.output(wet, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_starts_at_unity_before_two_averaging_stages() {
        let mut output = Output::default();
        assert_eq!(
            output.process([0.0; 2], [0.5, -0.5], [0.; 2]),
            [0.125, -0.125]
        );
    }

    #[test]
    fn longest_predelay_uses_the_full_tank_rate() {
        let mut chamber = State::default();
        let frames = chamber.predelay.frames.as_ptr();
        for precision in [
            airwindows_dsp::Precision::Single,
            airwindows_dsp::Precision::Double,
        ] {
            chamber.reset();
            assert_eq!(frames, chamber.predelay.frames.as_ptr());
            // The predelay now receives only design-clock samples.
            chamber.render(
                precision,
                44100.,
                &[1., 1., 0., 0., 1.],
                &mut [0.25; 2],
                &mut [-0.25; 2],
            );
            assert_eq!(chamber.predelay.position as usize, MAX_PREDELAY - 2);
            assert_ne!(chamber.predelay.frames[MAX_PREDELAY - 1], [0.; 2]);
        }
    }

    #[test]
    fn the_exported_predelay_keeps_its_length_between_clock_boundaries() {
        for rate in [44100., 57600., 64000., 88199.999, 88200., 192000.] {
            let mut fx = (DESCRIPTOR.create)();
            let delay = DESCRIPTOR.latency_at(rate) as usize;
            let mut l = vec![0.; (1.01 * rate) as usize + delay];
            let mut r = l.clone();
            l[0] = 0.5;
            r[0] = 0.25;
            fx.process(rate, &[1., 1., 0.5, 0., 1.], &mut l, &mut r);
            let i = l[delay..]
                .iter()
                .position(|x| x.abs() > 1e-5)
                .expect("first return");
            assert!(
                (i as f64 / rate - 1.001791).abs() < 0.0001,
                "{rate} returned at {i}"
            );
        }
    }

    #[test]
    fn a_longer_lap_keeps_the_last_echo_but_cannot_replay_an_older_one() {
        let impulse = [0.5, -0.5];
        for shorter_laps in [0, 1, 3] {
            let mut delay = Predelay::default();
            delay.process(impulse, 1., 44_100);
            for _ in 1..44_100 {
                delay.process([0.; 2], 1., 44_100);
            }
            for _ in 0..shorter_laps * 22_050 {
                delay.process([0.; 2], 1., 22_050);
            }
            let expected = if shorter_laps == 0 { impulse } else { [0.; 2] };
            assert_eq!(delay.process([0.; 2], 1., 44_100), expected);
        }
    }

    #[test]
    fn reset_masks_the_old_lap_at_every_speed() {
        let mut delay = Predelay::default();
        delay.frames.fill([0.5, -0.5]);
        delay.process([0.25; 2], 1., 44_100);
        delay.reset();
        let mut fresh = Predelay::default();
        for i in 0..8_192 {
            let speed = [1., 4.25, 81., 1.125][i % 4];
            let length = if i % 700 < 350 { 22_050 } else { 44_100 };
            let input = [i as f64 / 8192.; 2];
            assert_eq!(
                delay.process(input, speed, length),
                fresh.process(input, speed, length)
            );
        }
    }

    #[test]
    fn a_longer_lap_still_reads_the_previous_shorter_lap() {
        let impulse = [0.5, -0.5];
        let mut delay = Predelay::default();
        delay.process(impulse, 1., 22_050);
        for _ in 1..22_050 {
            delay.process([0.; 2], 1., 22_050);
        }
        for _ in 0..22_050 {
            assert_eq!(delay.process([0.; 2], 1., 44_100), [0.; 2]);
        }
        assert_eq!(delay.process([0.; 2], 1., 44_100), impulse);
    }

    #[test]
    fn a_fraction_just_before_wrap_reaches_the_last_slot() {
        let mut delay = Predelay {
            position: 1.0_f64.next_down(),
            lap: 44_100,
            ..Predelay::default()
        };
        delay.frames[44_099] = [0.5, -0.5];
        assert_eq!(delay.process([0.0; 2], 1.0, 44_100), [0.5, -0.5]);
    }
}
