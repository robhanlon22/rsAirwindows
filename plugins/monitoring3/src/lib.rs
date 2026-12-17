//! Monitoring3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{monitor::Monitor, quantize::ShapedDark};

airwindows_dsp::plugin!(stereo, Monitor<ShapedDark>, metadata::METADATA);

#[test]
fn switching_to_out16_cannot_rescale_the_old_shaper() {
    use airwindows_dsp::{Kernel, Precision};
    let mut effect = Monitor::<ShapedDark>::default();
    for _ in 0..256 {
        let mut l: [f64; 96] =
            std::array::from_fn(|i| [1., 0.5, -0.5, -1., -0.5, 0.5][i % 6] / 32.);
        effect.render(Precision::Double, 44100., &[0.], &mut l, &mut [0.; 96]);
    }
    let mut l = [0.; 128];
    effect.render(Precision::Double, 44100., &[0.09], &mut l, &mut [0.; 128]);
    assert_eq!(l, [0.; 128]);
}
