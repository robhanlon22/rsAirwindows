//! Offline only. Never route these signals to audio hardware.
//! The kernel must stay finite even when a finite result is too large
//! for the host's float output. Compare the two boundaries separately.
use super::{Descriptor, RATES, io};

type Render<'a> = dyn FnMut(&[f32], &mut [f64], &mut [f64]) -> io::Result<()> + 'a;

fn host_bits(x: f64, single: bool) -> u64 {
    if single {
        let x = x as f32;
        if x.is_normal() {
            f64::from(x).to_bits()
        } else {
            0
        }
    } else if x.is_normal() {
        x.to_bits()
    } else {
        0
    }
}

// Every level is exactly representable in both sample formats. A short
// probe after the silent blocks reads any invalid state that survived.
fn stimulus(block: usize, frames: usize) -> (Vec<f64>, Vec<f64>) {
    let peak = f64::from(f32::MAX);
    let mut left = vec![0.; frames];
    let mut right = vec![0.; frames];
    match block {
        0 => left[0] = 1.,
        1..=4 => {
            let level = if block == 4 { peak } else { 256. };
            for i in 0..frames {
                left[i] = if (block + i / 32).is_multiple_of(2) {
                    level
                } else {
                    -level
                };
                right[i] = if i.is_multiple_of(2) { -level } else { level };
            }
        }
        8 => {
            left[0] = 0.125;
            right[0] = -0.125;
        }
        _ => {}
    }

    (left, right)
}

/// Sweep rates without clearing the kernel. Native streams instead
/// repeat this sequence separately at each supported test rate.
///
/// # Panics
/// Panics if the kernel returns a nonfinite sample.
pub fn check_kernel(desc: &Descriptor) {
    for single in [false, true] {
        if let Err(error) = check(desc, single, &RATES, None) {
            panic!("{}: {error}", desc.name);
        }
    }
}

pub(super) fn check(
    desc: &Descriptor,
    single: bool,
    rates: &[u32],
    mut native: Option<&mut Render<'_>>,
) -> io::Result<()> {
    let mut effect = (desc.create)();
    let defaults: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    let mut params = defaults.clone();
    let precision = if single { "f32" } else { "f64" };
    for (block, frames) in [1, 257, 17, 512, 129, 1, 1024, 2048, 127]
        .into_iter()
        .enumerate()
    {
        let rate = rates[block % rates.len()];
        if (1..=4).contains(&block) {
            for (i, value) in params.iter_mut().enumerate() {
                *value = match block {
                    1 => 0.,
                    2 => 1.,
                    _ => ((block + i) % 2) as f32,
                };
            }
        } else if block == 5 {
            params.copy_from_slice(&defaults);
        }
        let (mut l, mut r) = stimulus(block, frames);
        let native_input = native
            .as_deref_mut()
            .map(|render| (render, l.clone(), r.clone()));
        if single {
            effect.process_widened_f32(f64::from(rate), &params, &mut l, &mut r);
        } else {
            effect.process(f64::from(rate), &params, &mut l, &mut r);
        }
        if let Some(frame) = (0..frames).find(|&i| !l[i].is_finite() || !r[i].is_finite()) {
            return Err(io::Error::other(format!(
                "nonfinite kernel output at {rate} Hz {precision}, block {block}, frame {frame}"
            )));
        }
        if let Some((render, mut actual_l, mut actual_r)) = native_input {
            render(&params, &mut actual_l, &mut actual_r)?;
            for i in 0..frames {
                let expected = [host_bits(l[i], single), host_bits(r[i], single)];
                let actual = [actual_l[i], actual_r[i]];
                if actual.map(f64::to_bits) != expected {
                    return Err(io::Error::other(format!(
                        "overload differs at {rate} Hz {precision}, block {block}, frame {i}, expected {:?}, got {actual:?}",
                        expected.map(f64::from_bits)
                    )));
                }
            }
        }
    }
    Ok(())
}
