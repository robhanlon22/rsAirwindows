use super::*;

#[test]
fn all_processors_activate_and_render_without_allocating() {
    const N: usize = 157;
    for entry in airwindows_catalog::entries() {
        let name = entry.metadata.name;
        let plugin = Plugin::new(name, 48_000.).expect("registered processor");
        let mut left = [0.25f32; N];
        let mut right = [-0.5f32; N];
        let mut latency = -1f32;
        let handle = (&raw const plugin).cast_mut().cast();
        let l = left.as_mut_ptr().cast();
        let r = right.as_mut_ptr().cast();
        // SAFETY: The original plug-in and the in-place planes outlive all
        // callbacks, including initial connection, activation and reset.
        let stats = allocation_counter::measure(|| unsafe {
            connect(handle, 0, l);
            connect(handle, 1, r);
            connect(handle, 2, l);
            connect(handle, 3, r);
            connect(
                handle,
                (FIRST + entry.metadata.params.len() + 1) as u32,
                (&raw mut latency).cast(),
            );
            activate(handle);
            run(handle, 0);
            run(handle, N as u32);
            activate(handle);
            run(handle, 1);
        });
        assert_eq!(stats.count_total, 0, "{name} allocation");
        assert_eq!(stats.count_current, 0, "{name} free");
        assert!(latency >= 0., "{name} latency");
    }
}

#[test]
fn meltdown_uses_one_peak_scan_across_scratch_boundaries() {
    let plugin = Plugin::new("Meltdown", 48_000.).unwrap();
    let handle = (&raw const plugin).cast_mut().cast();
    let mut wet = crate::plain(plugin.desc, 0, 1.);
    let mut kernel = (plugin.desc.activate)(48_000.);
    for n in [Stereo::CAPACITY + 1, 2 * Stereo::CAPACITY + 3, 53] {
        let mut left = vec![0.25_f32; n];
        let mut right = vec![-0.125_f32; n];
        left[n - 1] = 2.;
        right[n / 2] = -0.75;
        let mut l: Vec<_> = left.iter().copied().map(f64::from).collect();
        let mut r: Vec<_> = right.iter().copied().map(f64::from).collect();
        kernel.process_f32(48_000., &[1.], &mut l, &mut r);
        let a = left.as_mut_ptr().cast();
        let b = right.as_mut_ptr().cast();
        // SAFETY: The planes outlive this callback. Swap the outputs in
        // place to catch scans that re-read audio after it was overwritten.
        let stats = allocation_counter::measure(|| unsafe {
            connect(handle, 0, a);
            connect(handle, 1, b);
            connect(handle, 2, b);
            connect(handle, 3, a);
            connect(handle, FIRST as u32, (&raw mut wet).cast());
            run(handle, n as u32);
        });
        assert_eq!(stats, allocation_counter::AllocationInfo::default());
        for i in 0..n {
            assert_eq!(
                [right[i], left[i]],
                [l[i] as f32, r[i] as f32],
                "frame {i} of {n}"
            );
        }
    }
}

#[test]
fn bypass_crossfades_in_both_directions_even_with_one_frame_calls() {
    for rate in [44_100., 48_000., 96_000., 192_000.] {
        let plugin = Plugin::new("BitShiftGain", rate).expect("shift");
        let mut buffers = plugin.buffers.borrow_mut();
        let e = &mut buffers.engine;
        let render = |e: &mut Engine, enabled| {
            let mut left = [0.25];
            let mut right = [-0.25];
            e.process(&mut left, &mut right, 0, &[17. / 32.], enabled);
            assert_eq!(left[0], -right[0]);
            left[0]
        };
        assert_eq!(render(e, true), 0.5);
        let frames = (rate * 0.002) as usize;
        for enabled in [false, true] {
            let goal = if enabled { 0.5 } else { 0.25 };
            let mut previous = 0.75 - goal;
            for i in 1..=frames {
                let actual = render(e, enabled);
                assert!((actual - previous).abs() < 0.003);
                assert_eq!(actual == goal, i == frames);
                previous = actual;
            }
        }
    }
}

#[test]
fn malformed_calls_do_not_advance_audio_or_alias_other_effects() {
    let row = lv2_descriptor(0);
    let other = Registration::new(c"https://example.org/#ADClip7");
    let alias = Registration::new(c"https://github.com/robhanlon22/rsAirwindows#rsADClip7");
    assert!(lv2_descriptor(PLUGINS.len() as u32).is_null());
    // SAFETY: Null or out-of-range inputs exercise checked boundary cases.
    // Valid registrations refer to immutable strings throughout the call.
    unsafe {
        for rate in [0., 44_099., 192_001., f64::NAN, f64::INFINITY] {
            assert!(instantiate(row, rate, null(), null()).is_null());
        }
        for invalid in [null(), &raw const other.0, &raw const alias.0] {
            assert!(instantiate(invalid, 48_000., null(), null()).is_null());
        }
        let handle = instantiate(row, 48_000., null(), null());
        assert!(!handle.is_null());
        activate(handle);
        connect(handle, u32::MAX, null_mut());
        run(handle, 1);
        cleanup(handle);
        activate(null_mut());
        run(null_mut(), 0);
        cleanup(null_mut());
    }
}
