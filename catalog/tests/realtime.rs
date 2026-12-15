//! Keep the counting allocator confined to this integration test binary.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use allocation_counter::{AllocationInfo, measure};

#[test]
fn render_and_reset_reuse_their_storage() {
    for desc in CATALOG {
        let mut effect = (desc.create)();
        let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
        // Include the first callback, control changes, and resetting populated
        // histories. A free without an allocation is also a realtime violation.
        let activity = measure(|| {
            for value in [1.0, 0.0, 0.5] {
                effect.process(48_000.0, &params, &mut [0.25; 257], &mut [-0.5; 257]);
                params.fill(value);
                effect.process_f32(48_000.0, &params, &mut [0.5; 17], &mut [-0.25; 17]);
            }
            effect.reset();
        });
        assert_eq!(activity, AllocationInfo::default(), "{}", desc.name);
    }
}
