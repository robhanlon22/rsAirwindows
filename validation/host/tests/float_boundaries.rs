//! Core Audio keeps a component registered until process exit. Run this
//! targeted check in a separate test executable from the catalog sweep.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use airwindows_host::{AudioUnit, Vst3};
use std::io;

#[test]
fn native_float_boundaries_silence_only_invalid_and_subnormal_samples() -> io::Result<()> {
    let desc = CATALOG.iter().find(|d| d.name == "BitShiftGain").unwrap();
    let component = AudioUnit::load(desc).map_err(io::Error::other)?;
    let mut au = component.start(48_000.0).map_err(io::Error::other)?;
    let mut vst = Vst3::with_capacity(desc, 8)?;
    let normal = f64::from(f32::MIN_POSITIVE);
    let source = [
        f64::NAN,
        f64::INFINITY,
        -f64::INFINITY,
        // Gain would lift this into the normal range if the input filter missed it.
        f64::from(f32::MIN_POSITIVE.next_down()),
        normal,
        0.25,
        f64::from(f32::MAX),
        -0.125,
    ];
    for (gain, expected) in [
        (
            1.0,
            [0., 0., 0., 0., normal * 65_536., 16_384., 0., -8_192.],
        ),
        (
            0.0,
            [
                0.,
                0.,
                0.,
                0.,
                0.,
                0.25 / 65_536.,
                f64::from(f32::MAX) / 65_536.,
                -0.125 / 65_536.,
            ],
        ),
    ] {
        let mut left = source;
        let mut right = left.map(|x| -x);
        let (mut l, mut r) = (left, right);
        au.process(&[gain], &mut left, &mut right)
            .map_err(io::Error::other)?;
        vst.process_f32(48_000.0, &[gain], &mut l, &mut r);
        assert_eq!(left, expected);
        assert_eq!(right, expected.map(|x| -x));
        assert_eq!([left, right], [l, r]);
    }
    au.close().map_err(io::Error::other)
}

#[test]
fn a_bad_input_cannot_mute_the_other_channel_during_mid_side_encoding() -> io::Result<()> {
    // Output filtering alone would silence both the sum and difference.
    let desc = CATALOG.iter().find(|d| d.name == "MidSide").unwrap();
    let component = AudioUnit::load(desc).map_err(io::Error::other)?;
    let mut au = component.start(48_000.0).map_err(io::Error::other)?;
    let mut vst = Vst3::with_capacity(desc, 3)?;
    let mut left = [f64::NAN, f64::INFINITY, -f64::INFINITY];
    let mut right = [0.25; 3];
    let (mut l32, mut r32) = (left, right);
    let (mut l64, mut r64) = (left, right);
    au.process(&[0.5], &mut left, &mut right)
        .map_err(io::Error::other)?;
    vst.process_f32(48_000.0, &[0.5], &mut l32, &mut r32);
    vst.process(48_000.0, &[0.5], &mut l64, &mut r64);
    for (mid, side) in [(left, right), (l32, r32), (l64, r64)] {
        for (m, s) in mid.into_iter().zip(side) {
            assert!(
                (m - 0.25).abs() < 1e-6 && (s + 0.25).abs() < 1e-6,
                "mid {m}, side {s}"
            );
        }
    }
    au.close().map_err(io::Error::other)
}
