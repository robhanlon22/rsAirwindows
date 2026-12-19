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

/// The late network may color existing signal but should not excite itself.
///
/// # Panics
/// Panics if a fresh tank emits a signal above the idle noise floor.
pub fn assert_quiet_room(desc: &Descriptor) {
    let mut effect = (desc.create)();
    let controls = vec![1.; desc.params.len()];
    for _ in 0..128 {
        let mut l = [0.; 1024];
        let mut r = l;
        effect.process(48000., &controls, &mut l, &mut r);
        assert!(
            l.into_iter().chain(r).all(|x| x.abs() < 1e-5),
            "{}",
            desc.name
        );
    }
}
