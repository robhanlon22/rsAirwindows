//! BrightAmbience · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, delay::History, noise};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect =
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Wet<State, 3, 0, 96000>, 3, 0b101>;

const SPAN: usize = 16_384;
const SCALE: f64 = 8388352.0;

#[derive(Debug, Default)]
struct State {
    // The last bank reaches 12,679 samples back.
    history: History<[i32; 2], SPAN>,
    banks: airwindows_dsp::ramp::Crossfade<usize>,
    noise: noise::Stereo,
}

impl State {
    fn record(&mut self, input: [f64; 2]) {
        self.history.push(input.map(|x| (x * SCALE) as i32));
    }

    // Frames are already recorded. Read adjacent ages together, keeping
    // each tick's bank selection and decay rounding independent. Even the
    // oldest tap has enough room for the preceding three frames.
    fn reflections<const N: usize, const PATHS: usize>(
        &self,
        sustain: [[usize; PATHS]; N],
        decay: f64,
    ) -> [[[f64; 2]; PATHS]; N] {
        const {
            assert!(N <= 4);
        }
        // All 657 taps can add in phase. Only individual taps fit i32.
        let mut sums = [[[0_i64; 2]; PATHS]; N];
        let end = sustain.iter().flatten().copied().max().unwrap_or(0);
        for (i, bank) in BANKS[..=end].iter().enumerate().rev() {
            let mut taps = [[0_i64; 2]; N];
            for &offset in *bank {
                for (age, frame) in taps.iter_mut().rev().enumerate() {
                    let [l, r] = self.history.at((offset + age) % SPAN);
                    frame[0] += i64::from(l);
                    frame[1] += i64::from(r);
                }
            }
            for ((paths, lengths), tap) in sums.iter_mut().zip(&sustain).zip(taps) {
                for (sum, &length) in paths.iter_mut().zip(lengths) {
                    if i <= length {
                        *sum = std::array::from_fn(|j| (sum[j] as f64 / decay) as i64 + tap[j]);
                    }
                }
            }
        }
        sums.map(|paths| paths.map(|sum| sum.map(|s| s as f64 / (SCALE * 4.0))))
    }

    fn block<const N: usize>(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        [left, right]: [&mut [f64]; 2],
        wet: f64,
        banks: usize,
        decay: f64,
    ) {
        let mut noise = self.noise.clone();
        let dry: [_; N] = std::array::from_fn(|i| {
            let input = noise.input(left[i], right[i]);
            noise.advance();
            self.record(input);
            input
        });
        let steps: [_; N] = std::array::from_fn(|_| self.banks.advance(banks, sample_rate));
        let mixed = if wet == 0.0 {
            // Recording continues at zero mix so opening the send keeps its tail.
            dry
        } else {
            // Fade between complete, separately limited returns.
            let limit = |frame: [f64; 2]| frame.map(|x| clip::soft_limit(x * wet, 2.));
            let echoes = if steps.iter().all(|(a, b, _)| a == b) {
                self.reflections(steps.map(|(a, _, _)| [a]), decay)
                    .map(|[a]| limit(a))
            } else {
                let paths = self.reflections(steps.map(|(a, b, _)| [a, b]), decay);
                std::array::from_fn(|i| {
                    let [a, b] = paths[i].map(limit);
                    if steps[i].0 == steps[i].1 {
                        a
                    } else {
                        airwindows_dsp::math::mix(a, b, steps[i].2)
                    }
                })
            };
            std::array::from_fn(|i| {
                std::array::from_fn(|ch| dry[i][ch] * (1. - wet) + echoes[i][ch])
            })
        };
        for (i, frame) in mixed.into_iter().enumerate() {
            [left[i], right[i]] = self.noise.output(frame, precision);
        }
    }
}

impl Kernel<3> for State {
    const GROUP_TICKS: bool = true;

    fn reset(&mut self) {
        self.history.reset();
        self.banks = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[mix, sustain, decay] = params;
        let wet = f64::from(mix);
        let banks = (sustain * 32.0) as usize;
        let decay = 1.0 + f64::from(decay).powf(2.0) / 2.0;
        let mut at = 0;
        while at < left.len() {
            let remaining = left.len() - at;
            let buffers = [&mut left[at..], &mut right[at..]];
            if remaining >= 4 {
                self.block::<4>(precision, sample_rate, buffers, wet, banks, decay);
                at += 4;
            } else if remaining >= 2 {
                self.block::<2>(precision, sample_rate, buffers, wet, banks, decay);
                at += 2;
            } else {
                self.block::<1>(precision, sample_rate, buffers, wet, banks, decay);
                at += 1;
            }
        }
    }
}

const _: () = {
    let mut i = 0;
    while i < BANKS.len() {
        let mut j = 0;
        while j < BANKS[i].len() {
            assert!(BANKS[i][j] + 3 < SPAN);
            j += 1;
        }
        i += 1;
    }
};

const BANKS: [&[usize]; 33] = [
    &[
        313, 289, 271, 239, 223, 209, 191, 181, 151, 143, 121, 109, 73, 47, 41, 19, 11,
    ],
    &[
        643, 619, 613, 601, 593, 577, 557, 529, 521, 503, 491, 463, 457, 421, 407, 389, 379, 361,
        341, 331,
    ],
    &[
        1009, 991, 971, 961, 947, 923, 913, 899, 869, 857, 829, 811, 803, 793, 767, 727, 713, 691,
        671, 653,
    ],
    &[
        1373, 1357, 1343, 1331, 1319, 1291, 1279, 1271, 1249, 1241, 1217, 1187, 1147, 1121, 1109,
        1087, 1067, 1051, 1037, 1019,
    ],
    &[
        1777, 1747, 1711, 1693, 1679, 1657, 1639, 1633, 1609, 1579, 1549, 1523, 1513, 1501, 1483,
        1469, 1451, 1439, 1427, 1403,
    ],
    &[
        2153, 2129, 2117, 2083, 2069, 2047, 2039, 2027, 2011, 1969, 1951, 1919, 1909, 1891, 1871,
        1847, 1837, 1819, 1807, 1787,
    ],
    &[
        2533, 2509, 2497, 2479, 2459, 2441, 2431, 2419, 2377, 2353, 2341, 2329, 2299, 2293, 2267,
        2251, 2239, 2227, 2183, 2167,
    ],
    &[
        2963, 2957, 2911, 2897, 2879, 2861, 2837, 2801, 2777, 2767, 2731, 2707, 2683, 2671, 2663,
        2647, 2623, 2603, 2579, 2563,
    ],
    &[
        3299, 3289, 3281, 3253, 3229, 3221, 3191, 3167, 3151, 3139, 3121, 3113, 3103, 3083, 3067,
        3043, 3013, 3007, 2993, 2981,
    ],
    &[
        3677, 3667, 3653, 3631, 3613, 3593, 3581, 3559, 3553, 3523, 3503, 3469, 3457, 3443, 3431,
        3419, 3391, 3377, 3341, 3329,
    ],
    &[
        4033, 4009, 4001, 3979, 3961, 3937, 3919, 3893, 3877, 3851, 3833, 3821, 3799, 3791, 3769,
        3757, 3733, 3721, 3707, 3691,
    ],
    &[
        4399, 4367, 4357, 4343, 4331, 4307, 4289, 4279, 4243, 4223, 4213, 4187, 4181, 4159, 4147,
        4133, 4103, 4097, 4087, 4073,
    ],
    &[
        4813, 4799, 4777, 4757, 4733, 4703, 4679, 4657, 4643, 4631, 4601, 4591, 4577, 4547, 4517,
        4507, 4489, 4471, 4439, 4421,
    ],
    &[
        5179, 5147, 5113, 5101, 5087, 5081, 5059, 5053, 5021, 5009, 4979, 4961, 4939, 4931, 4903,
        4891, 4877, 4871, 4861, 4849,
    ],
    &[
        5611, 5599, 5587, 5569, 5549, 5521, 5503, 5483, 5461, 5429, 5401, 5377, 5353, 5333, 5323,
        5267, 5261, 5237, 5213, 5191,
    ],
    &[
        5959, 5947, 5933, 5921, 5911, 5897, 5879, 5849, 5833, 5813, 5807, 5773, 5743, 5737, 5729,
        5717, 5699, 5669, 5641, 5627,
    ],
    &[
        6353, 6329, 6317, 6301, 6281, 6263, 6253, 6233, 6197, 6163, 6137, 6127, 6109, 6077, 6067,
        6049, 6031, 6011, 6001, 5977,
    ],
    &[
        6707, 6677, 6653, 6641, 6623, 6607, 6581, 6563, 6553, 6539, 6511, 6499, 6487, 6469, 6457,
        6449, 6439, 6413, 6397, 6373,
    ],
    &[
        7069, 7061, 7039, 6997, 6983, 6971, 6953, 6941, 6919, 6913, 6907, 6859, 6847, 6829, 6823,
        6809, 6787, 6763, 6749, 6731,
    ],
    &[
        7481, 7447, 7429, 7409, 7397, 7369, 7363, 7319, 7291, 7277, 7267, 7249, 7243, 7237, 7187,
        7171, 7151, 7117, 7099, 7087,
    ],
    &[
        7879, 7871, 7841, 7831, 7813, 7799, 7783, 7747, 7733, 7709, 7673, 7661, 7633, 7627, 7607,
        7597, 7561, 7543, 7529, 7513,
    ],
    &[
        8287, 8273, 8233, 8221, 8209, 8201, 8173, 8161, 8143, 8117, 8107, 8083, 8069, 8059, 8023,
        8009, 7991, 7943, 7927, 7909,
    ],
    &[
        8669, 8657, 8647, 8623, 8599, 8581, 8569, 8563, 8539, 8521, 8507, 8497, 8473, 8437, 8411,
        8387, 8371, 8363, 8339, 8303,
    ],
    &[
        9089, 9071, 9043, 9019, 9007, 8971, 8963, 8929, 8917, 8893, 8863, 8849, 8837, 8803, 8779,
        8761, 8753, 8731, 8699, 8677,
    ],
    &[
        9433, 9413, 9403, 9391, 9371, 9349, 9323, 9311, 9301, 9277, 9257, 9239, 9227, 9221, 9169,
        9161, 9151, 9137, 9109, 9101,
    ],
    &[
        9851, 9817, 9773, 9763, 9721, 9703, 9697, 9673, 9641, 9631, 9619, 9607, 9581, 9559, 9547,
        9521, 9493, 9487, 9469, 9449,
    ],
    &[
        10321, 10301, 10261, 10253, 10231, 10211, 10189, 10159, 10139, 10099, 10093, 10079, 10039,
        9983, 9973, 9953, 9929, 9911, 9893, 9871,
    ],
    &[
        10669, 10657, 10649, 10637, 10621, 10609, 10603, 10597, 10571, 10561, 10553, 10499, 10481,
        10453, 10439, 10417, 10399, 10391, 10363, 10343,
    ],
    &[
        11099, 11071, 11047, 11033, 11021, 10993, 10973, 10943, 10933, 10919, 10897, 10879, 10867,
        10841, 10783, 10763, 10751, 10733, 10721, 10687,
    ],
    &[
        11467, 11441, 11413, 11399, 11363, 11353, 11329, 11323, 11303, 11293, 11281, 11251, 11231,
        11209, 11201, 11177, 11171, 11153, 11141, 11117,
    ],
    &[
        11897, 11873, 11843, 11819, 11791, 11773, 11731, 11723, 11701, 11687, 11659, 11623, 11611,
        11587, 11573, 11549, 11537, 11527, 11513, 11503,
    ],
    &[
        12281, 12247, 12239, 12203, 12197, 12191, 12163, 12143, 12127, 12109, 12083, 12077, 12059,
        12037, 11989, 11969, 11951, 11933, 11927, 11911,
    ],
    &[
        12679, 12671, 12661, 12613, 12587, 12577, 12563, 12557, 12521, 12499, 12493, 12457, 12427,
        12401, 12373, 12367, 12349, 12337, 12323, 12301,
    ],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_records_match_single_ticks_at_a_wrap_and_fade_boundary() {
        for precision in [Precision::Single, Precision::Double] {
            let mut grouped = State::default();
            let mut single = State::default();
            for i in 0..SPAN - 2 {
                let frame = [(i as f64 * 0.25).sin(), -(i as f64)];
                grouped.record(frame);
                single.record(frame);
            }
            for (n, sustain, wet) in [(1, 0., 1.), (191, 1., 0.), (7, 1., 1.), (199, 0.1, 0.9)] {
                let params = [wet, sustain, 0.6];
                let mut left = vec![0.; n];
                let mut right = vec![0.33; n];
                grouped.render(precision, 96000., &params, &mut left, &mut right);
                for (l, r) in left.into_iter().zip(right) {
                    let mut a = [0.];
                    let mut b = [0.33];
                    single.render(precision, 96000., &params, &mut a, &mut b);
                    assert_eq!([l, r].map(f64::to_bits), [a[0], b[0]].map(f64::to_bits));
                }
            }
        }
    }

    #[test]
    fn a_sustain_fade_preserves_both_integer_returns() {
        let mut state = State::default();
        for i in 0..16400 {
            state.record([
                if i % 9 == 0 { -800. } else { 800. },
                (f64::from(i) * 0.1).sin(),
            ]);
        }
        let decay = 1.16;
        for from in 0..=32 {
            let to = 32 - from;
            let reference = [from, to].map(|sustain| {
                let mut sum = [0_i64; 2];
                for bank in BANKS[..=sustain].iter().rev() {
                    sum = sum.map(|x| (x as f64 / decay) as i64);
                    for &age in *bank {
                        let [a, b] = state.history.at(age);
                        sum[0] += i64::from(a);
                        sum[1] += i64::from(b);
                    }
                }
                sum.map(|s| s as f64 / (SCALE * 4.))
            });
            assert_eq!(state.reflections([[from, to]], decay)[0], reference);
        }
    }

    #[test]
    fn taps_round_decay_between_banks() {
        let mut state = State::default();
        for delay in (0..=643).rev() {
            let x = match delay {
                643 => 5.,
                11 => 1.,
                _ => 0.,
            };
            state.record([x / SCALE, -x / SCALE]);
        }
        let unit = 1.0 / (SCALE * 4.0);
        assert_eq!(state.reflections([[0]], 1.5)[0][0], [unit, -unit]);
        assert_eq!(
            state.reflections([[1]], 1.5)[0][0],
            [4.0 * unit, -4.0 * unit]
        );
    }
}
