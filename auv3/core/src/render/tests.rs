//! Exercise the real AUInternalRenderBlock ABI with in-process host callbacks.
use super::*;
use std::{
    cell::{Cell, RefCell},
    ptr,
    rc::Rc,
};

const N: usize = 8;
const BYTES: u32 = (N * size_of::<f32>()) as u32;

fn loan() -> List {
    List {
        count: 2,
        buffers: [AudioBuffer {
            mNumberChannels: 1,
            mDataByteSize: 0,
            mData: ptr::null_mut(),
        }; 2],
    }
}

fn block(
    buffers: Buffers,
    process: impl Fn([&mut [f32]; 2], Events<'_>) -> Result<(), i32> + 'static,
) -> RenderBlock {
    let storage = RefCell::new(buffers);
    RenderBlock::new(move |r| r.process(&mut storage.borrow_mut(), &process))
}

fn render(
    block: &RenderBlock,
    output: &mut List,
    pull: &RcBlock<Pull>,
    frames: u32,
    flags: &mut Flags,
) -> i32 {
    // SAFETY: AudioTimeStamp is numeric fields and flags, all valid when zero.
    let mut time: AudioTimeStamp = unsafe { std::mem::zeroed() };
    block.0.call((
        NonNull::from(flags),
        NonNull::from(&mut time),
        frames,
        0,
        NonNull::from(output).cast(),
        ptr::null(),
        RcBlock::as_ptr(pull),
    ))
}

fn samples(channel: AudioBuffer) -> [u32; N] {
    assert_eq!(channel.mDataByteSize, BYTES);
    assert!(!channel.mData.is_null());
    // SAFETY: Tests read the returned loan or host buffer before the next pull.
    unsafe { channel.mData.cast::<[u32; N]>().read_unaligned() }
}

#[test]
fn crossed_loans_preserve_bits_and_do_not_allocate() {
    let bits = [
        0,
        (-0.0_f32).to_bits(),
        1,
        0xffcc_3210,
        0x7f80_0000,
        7,
        4,
        0x3f80_0000,
    ];
    let right = [(-1_f32).to_bits(); N];
    let mut buffers = Buffers::new(N as u32, 2, 2).expect("stereo");
    buffers.loans[0].copy_from_slice(&bits.map(f32::from_bits));
    buffers.loans[1].copy_from_slice(&right.map(f32::from_bits));
    let block = block(buffers, move |[l, r], _| {
        assert_eq!(l[0], -1.);
        assert_eq!(r[3].to_bits(), bits[3]);
        Ok(())
    });
    let pull = RcBlock::new(|_, _, _, _, data: NonNull<AudioBufferList>| {
        // SAFETY: The test supplies a two-plane list.
        unsafe { data.cast::<List>().as_mut() }.buffers.swap(0, 1);
        0
    });
    let mut out = loan();
    let mut flags = Flags::empty();
    let counts = allocation_counter::measure(|| {
        assert_eq!(render(&block, &mut out, &pull, N as u32, &mut flags), 0);
    });
    assert_eq!(counts.count_total, 0);
    assert_eq!(samples(out.buffers[0]), right);
    assert_eq!(samples(out.buffers[1]), bits);
    assert!(!flags.contains(Flags::UnitRenderAction_OutputIsSilence));
}

#[test]
fn reuse_opposite_loan_and_retain_both_channels() {
    let mut buffers = Buffers::new(N as u32, 2, 2).expect("stereo");
    let mut out = loan();
    out.buffers[0].mData = buffers.loans[1].as_mut_ptr().cast();
    out.buffers[0].mDataByteSize = BYTES;
    buffers.loans[0].fill(0.25);
    buffers.loans[1].fill(-1.);
    let block = block(buffers, |_, _| Ok(()));
    let pull = RcBlock::new(|_, _, _, _, _| 0);
    assert_eq!(
        render(&block, &mut out, &pull, N as u32, &mut Flags::empty()),
        0
    );
    assert_ne!(out.buffers[0].mData, out.buffers[1].mData);
    assert_eq!(samples(out.buffers[0]), [0.25f32.to_bits(); N]);
    assert_eq!(samples(out.buffers[1]), [(-1_f32).to_bits(); N]);
}

#[test]
fn silent_pull_drains_tail_then_marks_output_silent() {
    let buffers = Buffers::new(N as u32, 2, 2).expect("stereo");
    let tail = Cell::new(0.5);
    let block = block(buffers, move |[l, r], _| {
        assert!(l.iter().chain(r.iter()).all(|x| x.to_bits() == 0));
        l.fill(tail.replace(0.));
        Ok(())
    });
    let pull = RcBlock::new(
        |mut flags: NonNull<Flags>, _, _, _, data: NonNull<AudioBufferList>| {
            // SAFETY: This pull owns the flags and two descriptors until return.
            unsafe {
                flags
                    .as_mut()
                    .insert(Flags::UnitRenderAction_OutputIsSilence);
                *data.cast::<List>().as_mut() = loan();
            }
            0
        },
    );
    let mut out = loan();
    let mut flags = Flags::empty();
    for value in [0.5_f32, 0.] {
        assert_eq!(render(&block, &mut out, &pull, N as u32, &mut flags), 0);
        assert_eq!(
            flags.contains(Flags::UnitRenderAction_OutputIsSilence),
            value == 0.
        );
        assert_eq!(samples(out.buffers[0]), [value.to_bits(); N]);
        assert_eq!(samples(out.buffers[1]), [0; N]);
    }
}

#[test]
fn bad_plane_or_failed_pull_never_advances_state() {
    let buffers = Buffers::new(N as u32, 2, 2).expect("stereo");
    let ran = Rc::new(Cell::new(false));
    let seen = Rc::clone(&ran);
    let block = block(buffers, move |_, _| {
        seen.set(true);
        Ok(())
    });
    let bad = RcBlock::new(|_, _, _, _, data: NonNull<AudioBufferList>| {
        // SAFETY: The input list has two initialized descriptors.
        unsafe { data.cast::<List>().as_mut() }.buffers[1].mDataByteSize = BYTES - 1;
        0
    });
    let mut flags = Flags::empty();
    let mut out = loan();
    assert_eq!(
        render(&block, &mut out, &bad, N as u32, &mut flags),
        au::kAudioUnitErr_FormatNotSupported
    );
    let failed = RcBlock::new(|_, _, _, _, _| -317);
    assert_eq!(render(&block, &mut out, &failed, 1, &mut flags), -317);
    assert_eq!(
        render(&block, &mut out, &failed, N as u32 + 1, &mut flags),
        au::kAudioUnitErr_TooManyFramesToProcess
    );
    assert!(out.buffers.iter().all(|b| b.mData.is_null()));
    out.buffers[1].mNumberChannels = 2;
    let ok = RcBlock::new(|_, _, _, _, _| 0);
    assert_eq!(
        render(&block, &mut out, &ok, 1, &mut flags),
        au::kAudioUnitErr_FormatNotSupported
    );
    assert!(!ran.get());
}

#[test]
fn mono_to_stereo_and_zero_frames_still_reach_the_processor() {
    assert!(Buffers::new(0, 1, 2).is_none());
    assert!(Buffers::new(1_048_577, 1, 2).is_none());
    assert!(Buffers::new(1, 0, 2).is_none());
    assert!(Buffers::new(1, 2, 3).is_none());
    let mut buffers = Buffers::new(N as u32, 1, 2).expect("mono input");
    buffers.loans[0].fill(0.25);
    let next = Rc::new(Cell::new(0));
    let count = Rc::clone(&next);
    let block = block(buffers, move |[l, r], _| {
        assert!(r.iter().all(|&x| x == 0.));
        r.copy_from_slice(l);
        count.set(count.get() + 1);
        Ok(())
    });
    let pull = RcBlock::new(|_, _, _, _, data: NonNull<AudioBufferList>| {
        // SAFETY: The negotiated bus has one channel.
        assert_eq!(unsafe { data.as_ref() }.mNumberBuffers, 1);
        0
    });
    let mut out = loan();
    assert_eq!(render(&block, &mut out, &pull, 0, &mut Flags::empty()), 0);
    let mut out = loan();
    assert_eq!(
        render(&block, &mut out, &pull, N as u32, &mut Flags::empty()),
        0
    );
    assert_eq!(next.get(), 2);
    for b in out.buffers {
        assert_eq!(samples(b), [0.25f32.to_bits(); N]);
    }
}

#[test]
fn missing_pull_and_invalid_bus_are_rejected_before_processing() {
    let block = RenderBlock::new(|_| panic!("unexpected render"));
    let mut output = loan();
    let mut flags = Flags::empty();
    // SAFETY: AudioTimeStamp has numeric fields with valid zero defaults.
    let mut time: AudioTimeStamp = unsafe { std::mem::zeroed() };
    for (bus, expected) in [
        (0, au::kAudioUnitErr_NoConnection),
        (1, au::kAudioUnitErr_InvalidElement),
    ] {
        let result = block.0.call((
            NonNull::from(&mut flags),
            NonNull::from(&mut time),
            1,
            bus,
            NonNull::from(&mut output).cast(),
            ptr::null(),
            ptr::null_mut(),
        ));
        assert_eq!(result, expected);
    }
    assert!(output.buffers.iter().all(|b| b.mData.is_null()));
}

#[test]
fn host_planes_can_replace_the_pull_and_alias_opposite_outputs() {
    let buffers = Buffers::new(N as u32, 2, 2).expect("stereo");
    let block = block(buffers, |_, _| Ok(()));
    let mut planes = [[0x7f80_0001_u32; N], [(-0.0f32).to_bits(); N]];
    let original = planes;
    let inputs = planes.each_mut().map(|plane| AudioBuffer {
        mNumberChannels: 1,
        mDataByteSize: BYTES,
        mData: plane.as_mut_ptr().cast(),
    });
    let pull = RcBlock::new(move |_, _, _, _, data: NonNull<AudioBufferList>| {
        // SAFETY: The test supplies a stereo list. Both host arrays remain
        // initialized and live until after the synchronous render returns.
        unsafe { data.cast::<List>().as_mut() }.buffers = inputs;
        0
    });
    let mut output = List {
        count: 2,
        buffers: [inputs[1], inputs[0]],
    };
    assert_eq!(
        render(&block, &mut output, &pull, N as u32, &mut Flags::empty()),
        0
    );
    assert_eq!(planes, [original[1], original[0]]);
}
