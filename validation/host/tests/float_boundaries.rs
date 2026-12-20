//! Core Audio keeps a component registered until process exit. Run this
//! targeted check in a separate test executable from the catalog sweep.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
#[cfg(target_os = "macos")]
use airwindows_host::AudioUnit;
use airwindows_host::{ClapStream, Vst3};
use std::error::Error;

#[test]
fn native_float_boundaries_silence_only_invalid_and_subnormal_samples() -> Result<(), Box<dyn Error>>
{
    let desc = CATALOG.iter().find(|d| d.name == "BitShiftGain").unwrap();
    let mut clap = ClapStream::start(desc, 48_000.)?;
    #[cfg(target_os = "macos")]
    let component = AudioUnit::load(desc)?;
    #[cfg(target_os = "macos")]
    let mut au = component.start(48_000.0)?;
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
        if gain == 0. {
            // Exercise the complete 32-bit change on an attenuated input.
            // Compare the entire transition before checking exact endpoints.
            let mut previous = 1.;
            for _ in 0..12 {
                let mut left = [1. / 65536.; 8];
                let mut right = left.map(|x| -x);
                let (mut l, mut r) = (left, right);
                clap.process(&[gain], &mut left, &mut right);
                vst.process_f32(48_000., &[gain], &mut l, &mut r);
                assert_eq!([left, right], [l, r]);
                #[cfg(target_os = "macos")]
                {
                    let mut a = [1. / 65536.; 8];
                    let mut b = a.map(|x| -x);
                    au.process(&[gain], &mut a, &mut b)?;
                    assert_eq!([left, right], [a, b]);
                }
                for x in left {
                    assert!(x > 0. && x <= previous && x > previous * 0.5);
                    previous = x;
                }
            }
            assert_eq!(previous, 1. / 4294967296.);
        }
        let mut left = source;
        let mut right = left.map(|x| -x);
        let (mut l, mut r) = (left, right);
        #[cfg(target_os = "macos")]
        {
            let (mut a, mut b) = (left, right);
            au.process(&[gain], &mut a, &mut b)?;
            assert_eq!(a, expected);
            assert_eq!(b, expected.map(|x| -x));
        }
        clap.process(&[gain], &mut left, &mut right);
        vst.process_f32(48_000.0, &[gain], &mut l, &mut r);
        assert_eq!(left, expected);
        assert_eq!(right, expected.map(|x| -x));
        assert_eq!([left, right], [l, r]);
    }
    clap.close();
    #[cfg(target_os = "macos")]
    au.close()?;
    Ok(())
}

#[test]
fn a_bad_input_cannot_mute_the_other_channel_during_mid_side_encoding() -> Result<(), Box<dyn Error>>
{
    // Output filtering alone would silence both the sum and difference.
    let desc = CATALOG.iter().find(|d| d.name == "MidSide").unwrap();
    let mut clap = ClapStream::start(desc, 48_000.)?;
    #[cfg(target_os = "macos")]
    let component = AudioUnit::load(desc)?;
    #[cfg(target_os = "macos")]
    let mut au = component.start(48_000.0)?;
    let mut vst = Vst3::with_capacity(desc, 3)?;
    let mut left = [f64::NAN, f64::INFINITY, -f64::INFINITY];
    let mut right = [0.25; 3];
    let (mut l32, mut r32) = (left, right);
    let (mut l64, mut r64) = (left, right);
    #[cfg(target_os = "macos")]
    let (mut a, mut b) = (left, right);
    #[cfg(target_os = "macos")]
    au.process(&[0.5], &mut a, &mut b)?;
    clap.process(&[0.5], &mut left, &mut right);
    vst.process_f32(48_000.0, &[0.5], &mut l32, &mut r32);
    vst.process(48_000.0, &[0.5], &mut l64, &mut r64);
    for (mid, side) in [
        (left, right),
        (l32, r32),
        (l64, r64),
        #[cfg(target_os = "macos")]
        (a, b),
    ] {
        for (m, s) in mid.into_iter().zip(side) {
            assert!(
                (m - 0.25).abs() < 1e-6 && (s + 0.25).abs() < 1e-6,
                "mid {m}, side {s}"
            );
        }
    }
    clap.close();
    #[cfg(target_os = "macos")]
    au.close()?;
    Ok(())
}
