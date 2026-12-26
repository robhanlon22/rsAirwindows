use super::*;
use std::ptr;

const OUTPUT: usize = 40;
const COUNT: usize = 41;

fn event(time: i64, duration: u32, value: f32) -> Parameter {
    Parameter {
        next: ptr::null(),
        time,
        kind: if duration == 0 {
            Kind::Parameter
        } else {
            Kind::ParameterRamp
        },
        reserved: [0; 3],
        duration,
        address: OUTPUT as u64,
        value,
    }
}

fn load(
    automation: &mut Automation<COUNT>,
    head: Option<&Parameter>,
    time: f64,
    frames: usize,
    generation: u64,
) -> Result<(), i32> {
    let p = head.map_or(ptr::null(), |h| ptr::from_ref(h).cast());
    // SAFETY: Tests keep all linked events live through this call.
    let events = unsafe { Events::borrowed(p, time, frames) };
    automation.load(events, generation, |i, v| (i != 1).then_some((v, i != 0)))
}

#[test]
fn later_step_supersedes_a_continuing_ramp_and_an_earlier_step() -> Result<(), i32> {
    let mut a = Automation::new();
    load(&mut a, Some(&event(11, 4, 1.)), 10., 3, 0)?;
    assert_eq!(
        a.changes([0.; COUNT], 3).collect::<Vec<_>>(),
        [(2, OUTPUT, 0.25)]
    );
    let last = event(14, 0, 0.2);
    let mut first = event(14, 0, 0.3);
    first.next = ptr::from_ref(&last).cast();
    load(&mut a, Some(&first), 13., 5, 0)?;
    assert_eq!(
        a.changes([0.25; COUNT], 5).collect::<Vec<_>>(),
        [(0, OUTPUT, 0.5), (1, OUTPUT, 0.2)]
    );
    assert_eq!(a.ramps.active, 0);
    Ok(())
}

#[test]
fn flush_does_not_advance_a_ramp() -> Result<(), i32> {
    let mut a = Automation::new();
    load(&mut a, Some(&event(0, 2, 1.)), 0., 0, 0)?;
    assert!(a.changes([0.; COUNT], 0).next().is_none());
    load(&mut a, None, 0., 2, 0)?;
    assert_eq!(
        a.changes([0.; COUNT], 2).collect::<Vec<_>>(),
        [(0, OUTPUT, 0.), (1, OUTPUT, 0.5)]
    );
    load(&mut a, None, 2., 0, 0)?;
    assert!(a.changes([0.5; COUNT], 0).next().is_none());
    load(&mut a, None, 2., 1, 0)?;
    assert_eq!(a.changes([0.5; COUNT], 1).next(), Some((0, OUTPUT, 1.)));
    Ok(())
}

#[test]
fn address_filter_and_discrete_policy_are_product_specific() -> Result<(), i32> {
    let mut a = Automation::new();
    let mut events = [event(3, 0, 0.1), event(4, 0, 0.2), event(5, 4, 0.3)];
    for (e, address) in events.iter_mut().zip([1, COUNT as u64, 0]) {
        e.address = address;
    }
    events[1].next = ptr::from_ref(&events[2]).cast();
    events[0].next = ptr::from_ref(&events[1]).cast();
    load(&mut a, Some(&events[0]), 3., 5, 0)?;
    assert_eq!(a.changes([0.; COUNT], 5).collect::<Vec<_>>(), [(2, 0, 0.3)]);
    Ok(())
}

#[test]
fn immediate_offset_and_generation_are_bound_to_this_processor() -> Result<(), i32> {
    let mut a = Automation::new();
    let p = event(au::AUEventSampleTimeImmediate + 4095, 8, 1.);
    let counts = allocation_counter::measure(|| {
        let _ = load(&mut a, Some(&p), 27., 4097, 1);
        assert_eq!(
            a.changes([0.; COUNT], 4097).next(),
            Some((4096, OUTPUT, 0.125))
        );
    });
    assert_eq!(counts.count_total, 0);
    load(&mut a, None, 4124., 4, 2)?;
    assert!(a.changes([0.; COUNT], 4).next().is_none());
    Ok(())
}

#[test]
fn four_byte_aligned_list_including_non_native_pointer_alignment() -> Result<(), i32> {
    // The SDK allows every node to start at 4 mod 8. Enforce that even
    // when the allocator or the current stack provides more alignment.
    #[repr(C, align(8))]
    struct Node(u32, Parameter);
    let mut a = Automation::new();
    let last = Node(0, event(15, 2, 1.));
    let mut first = Node(0, event(14, 0, 0.25));
    first.1.next = ptr::from_ref(&last.1).cast();
    for node in [&first.1, &last.1] {
        assert_eq!(ptr::from_ref(node).addr() % 8, 4);
    }
    load(&mut a, Some(&first.1), 13., 5, 0)?;
    assert_eq!(
        a.changes([0.; COUNT], 5).collect::<Vec<_>>(),
        [(1, OUTPUT, 0.25), (3, OUTPUT, 0.625), (4, OUTPUT, 1.)]
    );
    first.1.next = ptr::from_ref(&last.1).wrapping_byte_add(2).cast();
    assert_eq!(
        load(&mut a, Some(&first.1), 13., 5, 0),
        Err(au::kAudioUnitErr_InvalidParameterValue)
    );
    Ok(())
}

#[test]
fn bounded_cycle_and_skipped_midi() -> Result<(), i32> {
    let mut a = Automation::new();
    let mut p = event(35, 0, 0.7);
    p.kind = Kind::MIDI;
    load(&mut a, Some(&p), 34., 3, 0)?;
    assert!(a.changes([0.; COUNT], 3).next().is_none());
    p.kind = Kind::Parameter;
    p.next = ptr::from_ref(&p).cast();
    let counts = allocation_counter::measure(|| {
        assert_eq!(
            load(&mut a, Some(&p), 34., 3, 0),
            Err(au::kAudioUnitErr_InvalidParameterValue)
        );
    });
    assert_eq!(counts.count_total, 0);
    assert_eq!(a.queue.len(), LIMIT);
    Ok(())
}
