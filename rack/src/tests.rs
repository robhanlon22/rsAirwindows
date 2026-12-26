use super::*;
use airwindows_rack_core::Port;

#[test]
fn native_index_controls_and_render_match_every_processor() {
    let count = rsaw_count();
    assert_eq!(count as usize, airwindows_catalog::CATALOG.len());
    for (index, record) in (0..count).zip(airwindows_catalog::entries()) {
        let desc = at(index).expect("catalog entry");
        assert_eq!(record.metadata.key, desc.key);
        assert_eq!(rsaw_params(index) as usize, desc.params.len());
        let label = |field, slot, value| {
            let mut buffer = [0u8; 256];
            // SAFETY: This initialized stack buffer is writable through its entire length.
            let len =
                unsafe { rsaw_text(index, field, slot, value, buffer.as_mut_ptr(), buffer.len()) };
            assert!(len > 0 && len < buffer.len());
            assert_eq!(buffer[len], 0);
            String::from_utf8(buffer[..len].into()).expect("UTF-8")
        };
        assert_eq!(label(0, 0, 0.), desc.plugin_name());
        let mut f = Sample::default();
        for (i, param) in desc.params.iter().enumerate() {
            let x = rsaw_default(index, i as u32);
            assert_eq!(x, param.default);
            assert_eq!(label(1, i as u32, x), param.name);
            let display = label(2, i as u32, x);
            let c = std::ffi::CString::new(&*display).expect("valid readout");
            // SAFETY: The CString lives through the call.
            let parsed = unsafe { rsaw_parse(index, i as u32, c.as_ptr()) };
            assert_eq!(
                parsed,
                desc.parse_display(i, &display).map_or(-1., |p| p as f32)
            );
            f.knobs[i] = x;
        }
        let raw = rsaw_new(index);
        assert!(!raw.is_null());
        let mut direct = (desc.activate)(48_000.);
        let mut expected = std::collections::VecDeque::from(vec![[0.; 2]; 3]);
        // SAFETY: The new module lives through all steps. No other caller
        // accesses the frame and the pointer is released once at the end.
        unsafe {
            assert!(rsaw_prepare(raw, 0, 4, 48_000.));
            for block in 0..8 {
                let x = if block % 2 == 0 { 0.25 } else { -0.25 };
                let mut l = [x; 4];
                let mut r = [-0.125; 4];
                direct.process_f32(48_000., &f.knobs[..desc.params.len()], &mut l, &mut r);
                expected.extend(
                    l.into_iter()
                        .zip(r)
                        .map(|(l, r)| [l as f32 * 5., r as f32 * 5.]),
                );
                f.inputs = [x as f32 * 5., -0.625].map(|v| Port {
                    channels: 1,
                    voltages: [v; 16],
                });
                for _ in 0..4 {
                    rsaw_step(raw, &raw mut f);
                    let out = f.outputs.map(|p| p.get(0));
                    assert_eq!(
                        out,
                        expected.pop_front().expect("sample pair"),
                        "{}",
                        desc.name
                    );
                }
            }
            assert!(!rsaw_prepare(raw, 6, 4, 48_000.));
            rsaw_step(raw, &raw mut f);
            assert_eq!(f.outputs.map(|p| p.get(0)), [0., 0.]);
            rsaw_free(raw);
        }
    }
}

#[test]
fn invalid_indices_and_utf8_never_reach_the_kernel() {
    assert!(rsaw_new(rsaw_count()).is_null());
    let mut out = [1; 4];
    let mut f = Sample::default();
    // SAFETY: The C API accepts absent handles. Both byte buffers are valid
    // for the entire call and the input includes its terminating NUL.
    unsafe {
        assert_eq!(rsaw_text(0, 0, 0, 0., out.as_mut_ptr(), 1).min(1), 1);
        assert_eq!(out[0], 0);
        assert_eq!(rsaw_parse(0, 0, c"\xff".as_ptr()), -1.);
        assert_eq!(rsaw_parse(0, 0, std::ptr::null()), -1.);
        assert!(!rsaw_prepare(std::ptr::null(), 0, 4, 48_000.));
        rsaw_step(std::ptr::null(), &raw mut f);
        assert_eq!(f.outputs.map(|p| p.channels), [1, 1]);
        rsaw_free(std::ptr::null_mut());
    }
}

#[test]
fn native_step_changes_polyphony_without_allocations() {
    let index = airwindows_processors::entries()
        .position(|e| e.descriptor().name == "PurestGain")
        .expect("PurestGain");
    let raw = rsaw_new(index as u32);
    let mut f = Sample::default();
    // SAFETY: All calls take the valid native handle and a unique live frame.
    unsafe {
        assert!(rsaw_prepare(raw, 1, 8, 47_952.05));
        let measured = allocation_counter::measure(|| {
            for i in 0..1024 {
                f.inputs[0].channels = 1 + (i % 16);
                rsaw_step(raw, &raw mut f);
            }
        });
        assert_eq!((measured.count_total, measured.count_current), (0, 0));
        rsaw_free(raw);
    }
}
