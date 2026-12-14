//! VerbThic · Airwindows (MIT)
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "VerbThic",
    "rsvthc",
    &[
        Parameter::new("Replace", 0.5),
        Parameter::new("Derez", 1.0),
        Parameter::new("Filter", 1.0),
        Parameter::new("Wider", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const EARLY: [[usize; 4]; 4] = [
    [1439, 3, 259, 578],
    [1562, 1152, 189, 3],
    [9, 101, 34, 638],
    [719, 1154, 38, 530],
];

struct Profile;
type State = crate::reverb::wide::Room<Profile>;

impl crate::reverb::wide::Profile for Profile {
    const LENGTHS: [[usize; 4]; 4] = EARLY;

    fn shape(input: f64) -> f64 {
        let mut sample = input.clamp(-2.032610446872596, 2.032610446872596);
        let square = sample * sample;
        let mut power = sample * square;
        for coefficient in [
            -0.125,
            0.0078125,
            -0.000244140625,
            3.814697265625e-06,
            -2.9802322387695312e-08,
        ] {
            sample += power * coefficient;
            power *= square;
        }
        sample
    }
}
