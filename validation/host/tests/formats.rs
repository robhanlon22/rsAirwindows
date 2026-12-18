//! Compare native float interfaces with identical frame boundaries.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use airwindows_dsp::Metadata;
#[cfg(target_os = "macos")]
use airwindows_host::{AuStream, AudioUnit};
use airwindows_host::{ClapStream, Vst3};
use std::error::Error;

fn compare_blocks(
    desc: &Metadata,
    rate: f64,
    clap: &mut ClapStream<'_>,
    #[cfg(target_os = "macos")] au: &mut AuStream<'_>,
    vst: &mut Vst3<'_>,
) -> Result<Vec<[u64; 2]>, Box<dyn Error>> {
    let mut result = Vec::new();
    let mut controls: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    let mut seed = 0x25a4_13ef_u32;
    let mut sample = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(seed) / f64::from(u32::MAX) - 0.5
    };
    for (index, frames) in [53, 1, 257, 17, 64].into_iter().enumerate() {
        let mut left = vec![0.0; frames];
        let mut right = left.clone();
        if index == 0 {
            left[0] = 0.5;
            right[0] = -0.125;
        } else {
            for (i, value) in controls.iter_mut().enumerate() {
                // Latency edits require CLAP reactivation and have a separate test.
                if desc.setup_parameter() != Some(i) {
                    *value = ((index * 7 + i * 3) % 11) as f32 / 10.;
                }
            }
            if index != 4 {
                left.fill_with(&mut sample);
                right.fill_with(&mut sample);
            }
        }
        let (mut l, mut r) = (left.clone(), right.clone());
        #[cfg(target_os = "macos")]
        let (mut a, mut b) = (left.clone(), right.clone());
        #[cfg(target_os = "macos")]
        au.process(&controls, &mut a, &mut b)?;
        clap.process(&controls, &mut left, &mut right);
        vst.process_f32(rate, &controls, &mut l, &mut r);
        for i in 0..frames {
            let bits = [left[i].to_bits(), right[i].to_bits()];
            assert_eq!(
                bits,
                [l[i].to_bits(), r[i].to_bits()],
                "{} at {rate} Hz, block {index}, frame {i}",
                desc.name
            );
            #[cfg(target_os = "macos")]
            assert_eq!(
                bits,
                [a[i].to_bits(), b[i].to_bits()],
                "{} AU at {rate} Hz, block {index}, frame {i}",
                desc.name
            );
            result.push(bits);
        }
    }
    Ok(result)
}

#[test]
fn native_float_automation_and_reset_match_across_formats() -> Result<(), Box<dyn Error>> {
    for desc in CATALOG {
        #[cfg(target_os = "macos")]
        let component = AudioUnit::load(desc)?;
        for rate in [44_100., 48_000., 88_200., 96_000., 132_300., 192_000.] {
            let mut clap = ClapStream::start(desc, rate)?;
            #[cfg(target_os = "macos")]
            let mut au = component.start(rate)?;
            let mut vst = Vst3::with_capacity(desc, 257)?;
            let fresh = compare_blocks(
                desc,
                rate,
                &mut clap,
                #[cfg(target_os = "macos")]
                &mut au,
                &mut vst,
            )?;
            clap.reset();
            #[cfg(target_os = "macos")]
            au.reset()?;
            vst.reset();
            let replay = compare_blocks(
                desc,
                rate,
                &mut clap,
                #[cfg(target_os = "macos")]
                &mut au,
                &mut vst,
            )?;
            if let Some(index) = replay.iter().zip(fresh).position(|(&a, b)| a != b) {
                panic!(
                    "{} at {rate} Hz changed after reset at frame {index}",
                    desc.name
                );
            }
            clap.close();
            #[cfg(target_os = "macos")]
            au.close()?;
        }
    }
    Ok(())
}
