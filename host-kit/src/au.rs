//! AUv2 pull test for a zero-latency, unity-gain stereo path.
use anyhow::{Result, ensure};
use objc2_audio_toolbox::{self as au, AudioUnit, AudioUnitRenderActionFlags as Flags};
use objc2_core_audio_types::{
    AudioBuffer, AudioBufferList, AudioStreamBasicDescription, AudioTimeStamp, AudioTimeStampFlags,
    kAudioFormatFlagIsNonInterleaved, kAudioFormatFlagsNativeFloatPacked, kAudioFormatLinearPCM,
};
use std::{ffi::c_void, ptr::NonNull};

// Deliberately distinct immutable contexts prove replacement took effect.
static INPUT: u8 = 0;
static GLOBAL: u8 = 1;
const N: usize = 128;
const BYTES: u32 = (N * size_of::<f32>()) as u32;

#[repr(C)]
struct Stereo {
    count: u32,
    buffers: [AudioBuffer; 2],
}

// Silence, then distinct left/right ramps, then reverse polarity. Any
// channel swap, stale block or failure to clear the silence bit is visible.
fn samples(offset: usize, channel: usize) -> [f32; N] {
    let gain = match offset {
        0 => 0.,
        N => 1.,
        _ => -1.,
    };
    let scale = if channel == 0 {
        gain / 512.
    } else {
        -gain / 1024.
    };
    std::array::from_fn(|i| (i + 1) as f32 * scale)
}

unsafe extern "C-unwind" fn supply(
    context: NonNull<c_void>,
    mut flags: NonNull<Flags>,
    time: NonNull<AudioTimeStamp>,
    bus: u32,
    frames: u32,
    data: *mut AudioBufferList,
) -> i32 {
    if bus != 0 || frames != N as u32 || data.is_null() || !data.is_aligned() {
        return au::kAudioUnitErr_InvalidParameter;
    }
    // SAFETY: Our render supplies a live timestamp with valid sample time.
    // The trusted AU passes a writable list with its declared buffer count.
    let offset = unsafe { time.as_ref().mSampleTime } as usize;
    // SAFETY: The list header exists even if the tail is too short.
    if unsafe { (*data).mNumberBuffers } != 2 {
        return au::kAudioUnitErr_FormatNotSupported;
    }
    // SAFETY: Both buffers are now known to exist in the variable-size list.
    let list = unsafe { &mut *data.cast::<Stereo>() };
    let swap = usize::from(context.as_ptr() == std::ptr::from_ref(&GLOBAL).cast_mut().cast());
    for (ch, buffer) in list.buffers.iter_mut().enumerate() {
        let dst = buffer.mData.cast::<[f32; N]>();
        if dst.is_null()
            || !dst.is_aligned()
            || buffer.mNumberChannels != 1
            || buffer.mDataByteSize < BYTES
        {
            return au::kAudioUnitErr_FormatNotSupported;
        }
        // SAFETY: Each plane has space for one block and is writable during the pull.
        unsafe { dst.write(samples(offset, ch ^ swap)) };
        buffer.mDataByteSize = BYTES;
    }
    // SAFETY: This render supplied an exclusive action flag word.
    let flags = unsafe { flags.as_mut() };
    if offset == 0 {
        flags.insert(Flags::UnitRenderAction_OutputIsSilence);
    }
    0
}

fn ok(action: &str, status: i32) -> Result<()> {
    ensure!(status == 0, "{action} returned OSStatus {status}");
    Ok(())
}

/// Test a stereo AUv2 with the same callback on input and global scope.
/// Exercise a silent block followed by two different non-silent blocks.
/// The caller owns and disposes the test instance, including on failure.
///
/// # Safety
/// Supply an idle, uninitialized instance of a trusted local AU. It must
/// accept planar stereo Float32 at 48 kHz, follow the Audio Unit buffer
/// contract and be configured for exact passthrough. Dispose it after use.
///
/// # Errors
/// Reports failed setup, wrong samples, missing output or stale silence flags.
pub unsafe fn check_au_passthrough(unit: AudioUnit) -> Result<()> {
    let format = AudioStreamBasicDescription {
        mSampleRate: 48_000.,
        mFormatID: kAudioFormatLinearPCM,
        mFormatFlags: kAudioFormatFlagsNativeFloatPacked | kAudioFormatFlagIsNonInterleaved,
        mBytesPerPacket: 4,
        mFramesPerPacket: 1,
        mBytesPerFrame: 4,
        mChannelsPerFrame: 2,
        mBitsPerChannel: 32,
        mReserved: 0,
    };
    for scope in [au::kAudioUnitScope_Input, au::kAudioUnitScope_Output] {
        // SAFETY: The live, idle AU copies the supplied SDK structure.
        ok("StreamFormat", unsafe {
            au::AudioUnitSetProperty(
                unit,
                au::kAudioUnitProperty_StreamFormat,
                scope,
                0,
                std::ptr::from_ref(&format).cast(),
                size_of_val(&format) as u32,
            )
        })?;
    }
    for (scope, tag) in [
        (au::kAudioUnitScope_Input, &INPUT),
        (au::kAudioUnitScope_Global, &GLOBAL),
    ] {
        let callback = au::AURenderCallbackStruct {
            inputProc: Some(supply),
            inputProcRefCon: std::ptr::from_ref(tag).cast_mut().cast(),
        };
        // SAFETY: Both the callback and context live until the host exits.
        ok("SetRenderCallback", unsafe {
            au::AudioUnitSetProperty(
                unit,
                au::kAudioUnitProperty_SetRenderCallback,
                scope,
                0,
                std::ptr::from_ref(&callback).cast(),
                size_of_val(&callback) as u32,
            )
        })?;
        // SAFETY: The unit is live, configured and idle.
        ok("AudioUnitInitialize", unsafe {
            au::AudioUnitInitialize(unit)
        })?;
        let mut flags = Flags::empty();
        for offset in [0, N, N * 2] {
            // SAFETY: All fields are numeric values and bit flags.
            let mut time: AudioTimeStamp = unsafe { std::mem::zeroed() };
            time.mFlags = AudioTimeStampFlags::SampleTimeValid;
            time.mSampleTime = offset as f64;
            let mut output = [[f32::NAN; N]; 2];
            let mut list = Stereo {
                count: 2,
                buffers: output.each_mut().map(|plane| AudioBuffer {
                    mNumberChannels: 1,
                    mDataByteSize: BYTES,
                    mData: plane.as_mut_ptr().cast(),
                }),
            };
            // SAFETY: Two writable planes, headers, time and flags live
            // throughout this synchronous render and its input callback.
            ok("AudioUnitRender", unsafe {
                au::AudioUnitRender(
                    unit,
                    &raw mut flags,
                    NonNull::from(&mut time),
                    0,
                    N as u32,
                    NonNull::from(&mut list).cast(),
                )
            })?;
            ensure!(
                flags.contains(Flags::UnitRenderAction_OutputIsSilence) == (offset == 0),
                "AU silence at frame {offset}, scope {scope}"
            );
            for (ch, plane) in output.iter().enumerate() {
                ensure!(
                    *plane == samples(offset, ch ^ usize::from(*tag)),
                    "AU pull at frame {offset}, channel {ch}, scope {scope}"
                );
            }
        }
        // SAFETY: No render or callback remains in progress.
        ok("AudioUnitUninitialize", unsafe {
            au::AudioUnitUninitialize(unit)
        })?;
    }
    Ok(())
}
