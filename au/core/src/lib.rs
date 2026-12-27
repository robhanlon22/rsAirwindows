//! AUv2 host callbacks, render caching and planar buffer validation.
//!
//! The product controls allocation policy, precision, scheduling, bus
//! negotiation and kernel storage. Rendering here requires no allocation.
#![cfg(target_os = "macos")]
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

#[cfg(feature = "cocoa")]
mod cocoa;
#[cfg(feature = "cocoa")]
pub use cocoa::opening_size;
mod listeners;
pub use listeners::{ListenerProc, Listeners};
mod stream;
pub use stream::PlanarFloat;

use objc2_audio_toolbox::{
    self as au, AURenderCallbackStruct, AudioUnitConnection, AudioUnitRenderActionFlags,
};
use objc2_core_audio_types::{AudioBuffer, AudioBufferList, AudioTimeStamp, AudioTimeStampFlags};
use std::ffi::c_void;
use std::ptr::NonNull;

type Flags = AudioUnitRenderActionFlags;

/// AU render callback with a nullable opaque host context.
pub type Proc = unsafe extern "C" fn(
    *mut c_void,
    *mut Flags,
    *const AudioTimeStamp,
    u32,
    u32,
    *mut AudioBufferList,
) -> i32;

/// Payload of the SetRenderCallback property.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Callback {
    /// A null function disconnects the source.
    pub function: Option<Proc>,
    /// Host-owned callback data, possibly null.
    pub context: *mut c_void,
}

const _: () = assert!(
    size_of::<Callback>() == size_of::<AURenderCallbackStruct>(),
    "callback layout must match the SDK"
);

/// An installed render callback or notification.
#[derive(Clone, Copy, Debug)]
pub struct Handler {
    /// Registered callback.
    pub function: Proc,
    /// Host-owned callback data, possibly null.
    pub context: *mut c_void,
}

/// Source of input samples for AudioUnitRender.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::exhaustive_enums,
    reason = "The three AUv2 input configurations are fixed"
)]
pub enum Source {
    /// No input has been configured.
    None,
    /// The host supplies a callback for bus zero.
    Callback(Handler),
    /// Another unit supplies the connected output bus.
    Connection(AudioUnitConnection),
}

impl From<Callback> for Source {
    fn from(callback: Callback) -> Self {
        match callback.function {
            Some(function) => Self::Callback(Handler {
                function,
                context: callback.context,
            }),
            None => Self::None,
        }
    }
}

/// Storage for a variable-length AudioBufferList of one or two planes.
#[derive(Debug)]
#[repr(C)]
pub struct List {
    /// Active plane count.
    pub count: u32,
    /// One buffer per channel.
    pub buffers: [AudioBuffer; 2],
}

const _: () = assert!(
    std::mem::offset_of!(List, buffers) == std::mem::offset_of!(AudioBufferList, mBuffers),
    "trailing audio buffers must start at the SDK offset"
);

/// AU entry point for the current block.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::exhaustive_enums,
    reason = "These adapters implement exactly two AU operations"
)]
pub enum Operation {
    /// Pull input to render an output bus.
    Render(u32),
    /// Process caller-provided input on every call.
    Process,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum RenderTime {
    Sample(f64),
    Host(u64),
}

/// Only bus zero can reach the kernel. A new source can start at the
/// previous source's time without a reset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderKey {
    time: RenderTime,
    frames: u32,
    source_revision: u64,
}

impl RenderKey {
    /// Return a key only for a nonempty render at a valid timestamp on bus zero.
    /// Increment `source_revision` whenever the source changes.
    ///
    /// # Safety
    /// `time` must point to a live timestamp with initialized flags and
    /// initialized values for each field marked valid.
    #[must_use]
    pub unsafe fn new(
        operation: Operation,
        time: NonNull<AudioTimeStamp>,
        frames: u32,
        source_revision: u64,
    ) -> Option<Self> {
        // Process consumes caller-supplied samples on every call.
        if !matches!(operation, Operation::Render(0)) || frames == 0 {
            return None;
        }
        let stamp = time.as_ptr();
        // SAFETY: The host supplies a live timestamp. Only the flag word and
        // fields marked valid are initialized, so avoid borrowing the struct.
        let time = unsafe {
            let flags = (*stamp).mFlags;
            if flags.contains(AudioTimeStampFlags::SampleTimeValid)
                && (*stamp).mSampleTime.is_finite()
            {
                RenderTime::Sample((*stamp).mSampleTime)
            } else if flags.contains(AudioTimeStampFlags::HostTimeValid) {
                RenderTime::Host((*stamp).mHostTime)
            } else {
                return None;
            }
        };
        Some(RenderKey {
            time,
            frames,
            source_revision,
        })
    }
}

impl Source {
    /// Pull one block into the supplied planes. The source sets its own
    /// silence flag and may replace buffer pointers.
    ///
    /// # Safety
    /// The source and host context must be live for the call. Provide a valid
    /// timestamp and writable planes for `frames` samples in the negotiated
    /// format, or null pointers when the source supplies storage. The source
    /// must not retain the list. Validate returned planes before reading them.
    ///
    /// # Errors
    /// Reports missing sources, changed plane counts and source render errors.
    pub unsafe fn pull(
        self,
        flags: &mut Flags,
        time: NonNull<AudioTimeStamp>,
        frames: u32,
        mut list: List,
    ) -> Result<List, i32> {
        let channels = list.count;
        if !(1..=2).contains(&channels) {
            return Err(au::kAudioUnitErr_FormatNotSupported);
        }
        let data = NonNull::from(&mut list).cast();
        // A host can reuse its action flags. Only this pull's source knows
        // whether the new input is silent. Process uses the caller's hint.
        flags.remove(Flags::UnitRenderAction_OutputIsSilence);
        // SAFETY: The host installed a live source for this render. The local
        // list has space for both channels and its storage outlives the pull.
        let status = unsafe {
            match self {
                Source::Callback(Handler { function, context }) => {
                    function(context, flags, time.as_ptr(), 0, frames, data.as_ptr())
                }
                Source::Connection(c) => au::AudioUnitRender(
                    c.sourceAudioUnit,
                    flags,
                    time,
                    c.sourceOutputNumber,
                    frames,
                    data,
                ),
                Source::None => return Err(au::kAudioUnitErr_NoConnection),
            }
        };
        if status != 0 {
            return Err(status);
        }
        if list.count != channels {
            return Err(au::kAudioUnitErr_FormatNotSupported);
        }
        Ok(list)
    }
}

/// Notify each render observer with an independent copy of the action flags.
///
/// # Safety
/// Contexts, timestamp and the writable buffer list must remain valid
/// throughout the call. No Rust borrows of host buffers may be live.
pub unsafe fn notify(
    handlers: &[Handler],
    flags: Flags,
    time: NonNull<AudioTimeStamp>,
    frames: u32,
    data: NonNull<AudioBufferList>,
) {
    for callback in handlers {
        let mut copy = flags;
        // SAFETY: The host registered this callback and retains its
        // context until unregistering. No buffer references are live.
        unsafe {
            (callback.function)(
                callback.context,
                &raw mut copy,
                time.as_ptr(),
                0,
                frames,
                data.as_ptr(),
            );
        }
    }
}

/// Check planar output headers, including the unit's allocation policy.
/// Fill in the channel count for a blank header requesting a loan. A
/// non-null buffer must already describe exactly one channel.
/// `bytes` is the required capacity of each non-null plane.
///
/// # Safety
/// The caller exclusively borrows a live host list containing the declared
/// number of initialized buffer headers. Keep it exclusively borrowed and
/// make no host callbacks until the returned slice is released.
///
/// # Errors
/// Rejects invalid plane counts, interleaving and missing or short storage.
pub unsafe fn output(
    data: &mut NonNull<AudioBufferList>,
    channels: u32,
    bytes: u32,
    can_allocate: bool,
) -> Result<&mut [AudioBuffer], i32> {
    if !(1..=2).contains(&channels) {
        return Err(au::kAudioUnitErr_FormatNotSupported);
    }
    // SAFETY: The host lends us a writable list for this request.
    // Check the count before accessing its tail. The exclusive borrow
    // ends before any subsequent call back into the host.
    let output = unsafe {
        if (*data.as_ptr()).mNumberBuffers != channels {
            return Err(au::kAudioUnitErr_FormatNotSupported);
        }
        let first = (&raw mut (*data.as_ptr()).mBuffers).cast::<AudioBuffer>();
        std::slice::from_raw_parts_mut(first, channels as usize)
    };
    for out in output.iter() {
        let valid = if out.mData.is_null() {
            can_allocate && out.mNumberChannels <= 1
        } else {
            out.mNumberChannels == 1 && out.mDataByteSize >= bytes
        };
        if !valid {
            return Err(au::kAudioUnitErr_FormatNotSupported);
        }
    }
    // Leave the caller's headers untouched if any plane failed validation.
    for out in output.iter_mut() {
        if out.mData.is_null() {
            out.mNumberChannels = 1;
        }
    }
    Ok(output)
}
