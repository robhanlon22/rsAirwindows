//! Compare the next phrase with and without an earlier loud burst.
use airwindows_dsp::Descriptor;

/// The first phrase may drive a different setting. Return to the loaded
/// controls during a one-second pause before measuring the second phrase.
///
/// # Panics
/// Panics if the second phrase is muted, clipped or substantially altered.
pub fn assert_return(desc: &Descriptor, peak: f64, drive: Option<(usize, f32)>) {
    let mut effect = (desc.create)();
    let defaults: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    let mut excited = defaults.clone();
    if let Some((id, value)) = drive {
        excited[id] = value;
    }
    for rate in [48_000., 192_000.] {
        let mut render = |level: f64| {
            effect.reset();
            let tone = |gain| {
                std::array::from_fn::<_, 1024, _>(|i| {
                    gain * (std::f64::consts::TAU * i as f64 / 128.).sin()
                })
            };
            let mut l = tone(level);
            let mut r = l.map(|x| -x);
            effect.process(rate, &excited, &mut l, &mut r);
            for _ in 0..(rate as usize).div_ceil(1024) {
                effect.process(rate, &defaults, &mut [0.; 1024], &mut [0.; 1024]);
            }
            l = tone(0.125);
            r = l.map(|x| -x);
            effect.process(rate, &defaults, &mut l, &mut r);
            [l, r].map(|channel| {
                channel[512..]
                    .iter()
                    .copied()
                    .map(f64::abs)
                    .fold(0., f64::max)
            })
        };
        let reference = render(0.);
        let actual = render(peak);
        for (before, after) in reference.into_iter().zip(actual) {
            assert!(
                before > 0.05 && (0.95..=1.05).contains(&(after / before)),
                "{} at {rate} Hz returned {after}, expected {before}",
                desc.name
            );
        }
    }
}

/// At maximum regeneration the feedback target is independent of input
/// level. Cancel opposite quiet tones to isolate the room's own excitation.
///
/// # Panics
/// Panics if the background disappears, follows the signal or grows too loud.
pub fn assert_room_tone(desc: &Descriptor, rate: usize) {
    let mut effect = (desc.create)();
    let mut controls: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    controls[0] = 1.;
    *controls.last_mut().expect("room mix") = 1.;
    let mut render = |level: f64| {
        effect.reset();
        let mut left = vec![0.; 3 * rate];
        for (i, x) in left[rate..2 * rate].iter_mut().enumerate() {
            *x = level * (std::f64::consts::TAU * 997. * i as f64 / rate as f64).sin();
        }
        let mut right: Vec<_> = left.iter().map(|x| -x).collect();
        for (l, r) in left.chunks_mut(1024).zip(right.chunks_mut(1024)) {
            effect.process(rate as f64, &controls, l, r);
        }
        [left, right]
    };
    let idle = render(0.);
    let positive = render(0.01);
    let negative = render(-0.01);
    for ch in 0..2 {
        for second in 0..3 {
            let mut energy = 0.;
            let mut error = 0.;
            for i in second * rate..(second + 1) * rate {
                let tone = idle[ch][i];
                let isolated = (positive[ch][i] + negative[ch][i]) * 0.5;
                energy += tone * tone;
                error += (isolated - tone).powi(2);
            }
            let rms = (energy / rate as f64).sqrt();
            assert!((1e-5..0.003).contains(&rms), "second {second}: {rms}");
            // Allow the slight asymmetry of the final slew-dependent darkening.
            assert!(
                error < energy * 0.0001,
                "second {second}: {error} / {energy}"
            );
        }
    }
}
