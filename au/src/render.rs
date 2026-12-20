//! Audio Unit I/O. Buffer lists can contain one or two planar float buffers,
//! supplied by either the host or the unit, including in-place operation.
use crate::{BUSY, Kernel, Plugin, Status, guard, properties};
use objc2_audio_toolbox::{
    self as au, AURenderCallbackStruct, AudioUnitConnection, AudioUnitRenderActionFlags,
};
use objc2_core_audio_types::{AudioBuffer, AudioBufferList, AudioTimeStamp, AudioTimeStampFlags};
use std::ffi::c_void;
use std::ptr::NonNull;
use std::ptr::null_mut;
use std::sync::atomic::Ordering::Relaxed;

type Flags = AudioUnitRenderActionFlags;
// Unlike a Rust reference, the host's opaque callback context may be null.
type Proc = unsafe extern "C" fn(
    *mut c_void,
    *mut Flags,
    *const AudioTimeStamp,
    u32,
    u32,
    *mut AudioBufferList,
) -> i32;

#[derive(Clone, Copy)]
#[repr(C)]
pub(super) struct Callback {
    function: Option<Proc>,
    context: *mut c_void,
}

const _: () = assert!(
    size_of::<Callback>() == size_of::<AURenderCallbackStruct>(),
    "callback layout must match the SDK"
);

#[derive(Clone, Copy)]
pub(super) struct Handler {
    function: Proc,
    context: *mut c_void,
}

#[derive(Clone, Copy)]
pub(super) enum Source {
    None,
    Callback(Handler),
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

pub(super) struct Setup {
    pub(super) rates: [f64; 2],
    pub(super) max_frames: u32,
    pub(super) allocate: [bool; 2],
    source: Source,
    source_revision: u64,
    notify: Vec<Handler>,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            rates: [44_100.0; 2],
            max_frames: 4096,
            allocate: [true; 2],
            source: Source::None,
            source_revision: 0,
            notify: Vec::new(),
        }
    }
}

impl Setup {
    pub(super) fn source(&self) -> Source {
        self.source
    }

    pub(super) fn set_source(&mut self, source: Source) {
        self.source = source;
        self.source_revision = self.source_revision.wrapping_add(1);
    }
}

/// # Safety
/// The host retains the observer and its context until removal or close.
pub(super) unsafe extern "C" fn add_notify(
    unit: &Plugin,
    function: Option<Proc>,
    context: *mut c_void,
) -> i32 {
    guard(|| {
        let function = function.ok_or(au::kAudioUnitErr_InvalidParameter)?;
        unit.setup
            .try_borrow_mut()
            .map_err(|_| BUSY)?
            .notify
            .push(Handler { function, context });
        Ok(())
    })
}

pub(super) extern "C" fn remove_notify(
    unit: &Plugin,
    function: Option<Proc>,
    context: *mut c_void,
) -> i32 {
    guard(|| {
        let function = function.ok_or(au::kAudioUnitErr_InvalidParameter)?;
        unit.setup
            .try_borrow_mut()
            .map_err(|_| BUSY)?
            .notify
            .retain(|cb| cb.context != context || !std::ptr::fn_addr_eq(cb.function, function));
        Ok(())
    })
}

// CoreAudio's declared AudioBufferList has a variable-length trailing array.
#[repr(C)]
struct List {
    count: u32,
    buffers: [AudioBuffer; 2],
}

const _: () = assert!(
    std::mem::offset_of!(List, buffers) == std::mem::offset_of!(AudioBufferList, mBuffers),
    "trailing audio buffers must start at the SDK offset"
);

#[derive(Clone, Copy)]
enum Operation {
    Render(u32),
    Process,
}

#[derive(Clone, Copy, PartialEq)]
enum RenderTime {
    Sample(f64),
    Host(u64),
}

/// Only bus zero can reach the kernel. A new source can start at the
/// previous source's time without a reset.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct RenderKey {
    time: RenderTime,
    frames: u32,
    source_revision: u64,
}

// Constructed only by execute for the duration of one synchronous host call.
// The timestamp and variable-size list are exclusive of our DSP storage.
struct Request {
    time: NonNull<AudioTimeStamp>,
    data: NonNull<AudioBufferList>,
    frames: u32,
    channels: u32,
}

impl Request {
    fn render_key(&self, operation: Operation, setup: &Setup) -> Option<RenderKey> {
        // Process consumes caller-supplied samples on every call.
        if matches!(operation, Operation::Process) || self.frames == 0 {
            return None;
        }
        let stamp = self.time.as_ptr();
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
            frames: self.frames,
            source_revision: setup.source_revision,
        })
    }

    fn pull(&self, setup: &Setup, flags: &mut Flags, kernel: &mut Kernel) -> Result<List, i32> {
        // A connected unit can lend us its output buffers. A render
        // callback must instead receive storage for every input channel.
        if !setup.allocate[0] && matches!(setup.source, Source::Callback(_)) {
            return Err(au::kAudioUnitErr_InvalidPropertyValue);
        }
        let mut list = List {
            count: self.channels,
            buffers: std::array::from_fn(|ch| {
                let data = if ch < self.channels as usize && setup.allocate[0] {
                    kernel.input[ch][..self.frames as usize].fill(0.0);
                    kernel.input[ch].as_mut_ptr().cast()
                } else {
                    null_mut()
                };
                AudioBuffer {
                    mNumberChannels: 1,
                    mDataByteSize: self.frames * 4,
                    mData: data,
                }
            }),
        };
        let data = NonNull::from(&mut list).cast();
        // A host can reuse its action flags. Only this pull's source knows
        // whether the new input is silent. Process uses the caller's hint.
        flags.remove(Flags::UnitRenderAction_OutputIsSilence);
        // SAFETY: The host installed a live source for this render. The local
        // list has space for both channels and its storage outlives the pull.
        let status = unsafe {
            match setup.source {
                Source::Callback(Handler { function, context }) => function(
                    context,
                    flags,
                    self.time.as_ptr(),
                    0,
                    self.frames,
                    data.as_ptr(),
                ),
                Source::Connection(c) => au::AudioUnitRender(
                    c.sourceAudioUnit,
                    flags,
                    self.time,
                    c.sourceOutputNumber,
                    self.frames,
                    data,
                ),
                Source::None => return Err(au::kAudioUnitErr_NoConnection),
            }
        };
        if status != 0 {
            return Err(status);
        }
        if list.count != self.channels {
            return Err(au::kAudioUnitErr_FormatNotSupported);
        }
        Ok(list)
    }

    fn notify(&self, setup: &Setup, flags: Flags) {
        for callback in &setup.notify {
            let mut copy = flags;
            // SAFETY: The host registered this callback and retains its
            // context until unregistering. No buffer references are live.
            unsafe {
                (callback.function)(
                    callback.context,
                    &raw mut copy,
                    self.time.as_ptr(),
                    0,
                    self.frames,
                    self.data.as_ptr(),
                );
            }
        }
    }

    fn output(&mut self, can_allocate: bool) -> Result<&mut [AudioBuffer], i32> {
        let channels = self.channels as usize;
        let bytes = self.frames * 4;
        // SAFETY: The host lends us a writable list for this request.
        // Check the count before accessing its tail. The exclusive borrow
        // ends before any subsequent call back into the host.
        let output = unsafe {
            if (*self.data.as_ptr()).mNumberBuffers != self.channels {
                return Err(au::kAudioUnitErr_FormatNotSupported);
            }
            let first = (&raw mut (*self.data.as_ptr()).mBuffers).cast::<AudioBuffer>();
            std::slice::from_raw_parts_mut(first, channels)
        };
        for out in output.iter() {
            let writable = if out.mData.is_null() {
                can_allocate
            } else {
                out.mDataByteSize >= bytes
            };
            if out.mNumberChannels != 1 || !writable {
                return Err(au::kAudioUnitErr_FormatNotSupported);
            }
        }
        Ok(output)
    }

    fn run(
        &mut self,
        unit: &Plugin,
        setup: &Setup,
        kernel: &mut Kernel,
        flags: &mut Flags,
        operation: Operation,
    ) -> Status {
        let frames = self.frames as usize;
        let channels = self.channels as usize;
        let bytes = self.frames * 4;
        let key = self.render_key(operation, setup);
        let cached = key.is_some() && key == kernel.last_render;
        let pulled = if !cached && matches!(operation, Operation::Render(_)) {
            if matches!(setup.source, Source::None) {
                return Err(au::kAudioUnitErr_NoConnection);
            }
            // Neither a bad destination nor an out-of-range automation
            // offset should advance the source.
            self.output(setup.allocate[1])?;
            kernel.check_pull(&unit.controls, frames)?;
            Some(self.pull(setup, flags, kernel)?)
        } else {
            None
        };

        // Recheck host-owned headers after the callback. Process and cached
        // renders reach this point directly and need only this check.
        let output = self.output(setup.allocate[1])?;
        if !cached {
            let input = pulled
                .as_ref()
                .map_or(&*output, |list| &list.buffers[..channels]);
            for (ch, src) in input.iter().enumerate() {
                let samples = &mut kernel.audio[ch][..frames];
                if flags.contains(Flags::UnitRenderAction_OutputIsSilence) || frames == 0 {
                    samples.fill(0.0);
                    continue;
                }
                let ptr = src.mData.cast::<f32>();
                if src.mNumberChannels != 1
                    || src.mDataByteSize < bytes
                    || ptr.is_null()
                    || !ptr.is_aligned()
                {
                    return Err(au::kAudioUnitErr_FormatNotSupported);
                }
                // SAFETY: A successful pull (or AudioUnitProcess caller) provides
                // this many initialized samples. Read before writing any outputs
                // so host-supplied in-place and aliased channel buffers work.
                let values = unsafe { std::slice::from_raw_parts(ptr, frames) };
                for (dst, &src) in samples.iter_mut().zip(values) {
                    *dst = if src.is_normal() { f64::from(src) } else { 0.0 };
                }
            }
            kernel.process(&unit.controls, setup.rates[1], frames)?;
            // Preserve the existing output and its key on empty calls.
            if frames != 0 {
                kernel.last_render = key;
            }
        }
        // Reverberation or dither can turn silent input into non-silent output.
        flags.remove(Flags::UnitRenderAction_OutputIsSilence);
        for (ch, out) in output.iter_mut().enumerate() {
            // A downstream unit may process its copy in place. Keep the cached
            // output private and reuse the finished pull buffer for AU storage.
            let samples = &kernel.output[ch][..frames];
            if out.mData.is_null() || out.mData == kernel.input[ch].as_mut_ptr().cast() {
                let scratch = &mut kernel.input[ch][..frames];
                scratch.copy_from_slice(samples);
                out.mData = scratch.as_mut_ptr().cast();
            } else {
                // SAFETY: Checked writable mDataByteSize above, copy bytes to
                // support unaligned or reused memory, including our own.
                unsafe {
                    std::ptr::copy(
                        samples.as_ptr().cast::<u8>(),
                        out.mData.cast(),
                        bytes as usize,
                    );
                }
            }
            out.mDataByteSize = bytes;
        }
        Ok(())
    }
}

/// # Safety
/// Aligned, non-null pointers refer to a live timestamp and a writable variable-size
/// list for this call. Process requires initialized samples unless silent.
/// Installed callbacks uphold these invariants through the final notification.
unsafe fn execute(
    unit: &Plugin,
    action: Option<&mut Flags>,
    time: Option<NonNull<AudioTimeStamp>>,
    frames: u32,
    data: Option<NonNull<AudioBufferList>>,
    operation: Operation,
) -> i32 {
    let mut published = false;
    let result = guard(|| {
        let mut state = unit.kernel.try_borrow_mut().map_err(|_| BUSY)?;
        let kernel = state.as_mut().ok_or(au::kAudioUnitErr_Uninitialized)?;
        // A rejected slice must not leave scheduled changes for a later
        // render. Enter only after acquiring exclusive access to this unit.
        let scope = unit.controls.render_scope(frames)?;
        let setup = unit.setup.try_borrow().map_err(|_| BUSY)?;
        if matches!(operation, Operation::Render(bus) if bus != 0) {
            return Err(au::kAudioUnitErr_InvalidElement);
        }
        if frames > setup.max_frames {
            return Err(au::kAudioUnitErr_TooManyFramesToProcess);
        }
        let mut request = Request {
            time: time
                .filter(|p| p.is_aligned())
                .ok_or(au::kAudioUnitErr_InvalidParameter)?,
            data: data
                .filter(|p| p.is_aligned())
                .ok_or(au::kAudioUnitErr_InvalidParameter)?,
            frames,
            channels: unit.channels(),
        };
        let mut empty = Flags::empty();
        let flags = action.unwrap_or(&mut empty);
        request.notify(&setup, *flags | Flags::UnitRenderAction_PreRender);
        // A failed processor still owes the host a matching PostRenderError.
        let result = crate::catch_failure(|| request.run(unit, &setup, kernel, flags, operation));
        drop(scope);
        let mut post = *flags | Flags::UnitRenderAction_PostRender;
        if let Err(error) = result {
            // A PostRenderError callback can synchronously read and clear
            // LastRenderError. Publish before notifying and only once.
            unit.last_error.store(error, Relaxed);
            published = true;
            post |= Flags::UnitRenderAction_PostRenderError;
        }
        request.notify(&setup, post);
        result
    });
    if result != 0 {
        if !published {
            unit.last_error.store(result, Relaxed);
        }
        properties::changed(unit, au::kAudioUnitProperty_LastRenderError, 0, 0);
    }
    result
}

/// # Safety
/// An aligned, non-null timestamp and output list must remain valid during
/// synchronous callbacks. List storage and declared output bytes are writable.
pub(super) unsafe extern "C" fn render(
    unit: &Plugin,
    action: Option<&mut Flags>,
    time: Option<NonNull<AudioTimeStamp>>,
    bus: u32,
    frames: u32,
    data: Option<NonNull<AudioBufferList>>,
) -> i32 {
    // SAFETY: The render contract supplies the timestamp and writable list.
    unsafe { execute(unit, action, time, frames, data, Operation::Render(bus)) }
}

/// # Safety
/// The same requirements as render apply. Non-silent input buffers must
/// contain initialized planar floats for every requested frame.
pub(super) unsafe extern "C" fn process(
    unit: &Plugin,
    action: Option<&mut Flags>,
    time: Option<NonNull<AudioTimeStamp>>,
    frames: u32,
    data: Option<NonNull<AudioBufferList>>,
) -> i32 {
    // SAFETY: The process contract also guarantees initialized input samples.
    unsafe { execute(unit, action, time, frames, data, Operation::Process) }
}

#[cfg(test)]
mod tests;
