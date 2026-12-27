//! The host's native boundary. Load only trusted builds of this crate.
//! A component stays registered for the process lifetime. An instance owns
//! exactly one `AudioUnit` handle and closes it even if a check fails.

#[cfg(all(target_os = "macos", feature = "editor-checks"))]
pub(crate) mod editor;

use super::{MAX, Result, sample};
use airwindows_catalog::CATALOG;
use airwindows_dsp::{Metadata, VENDOR};
use libloading::Library;
use objc2_audio_toolbox::{self as au, AudioComponentDescription, AudioUnitRenderActionFlags};
use objc2_core_audio_types::{
    AudioBuffer, AudioBufferList, AudioStreamBasicDescription, AudioTimeStamp, AudioTimeStampFlags,
    kAudioFormatFlagIsNonInterleaved, kAudioFormatFlagsNativeFloatPacked, kAudioFormatLinearPCM,
};
use objc2_core_foundation::{
    CFArray, CFDictionary, CFMutableDictionary, CFRetained, CFString, CFType,
};
use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::path::Path;
use std::ptr::{NonNull, null_mut};
use std::rc::Rc;

fn check(status: i32, operation: &str) -> Result<()> {
    match status {
        0 => Ok(()),
        code => Err(format!("{operation} returned OSStatus {code}")),
    }
}

fn description(desc: &Metadata) -> AudioComponentDescription {
    AudioComponentDescription {
        componentType: u32::from_be_bytes(*b"aufx"),
        componentSubType: u32::from_be_bytes(desc.au_subtype()),
        componentManufacturer: u32::from_be_bytes(*b"rsAw"),
        componentFlags: 0,
        componentFlagsMask: 0,
    }
}

type Preset = CFDictionary<CFString, CFType>;

pub(super) fn preset_name(preset: &Preset) -> Option<String> {
    let name = preset.get(&CFString::from_str("name"))?;
    Some(name.downcast_ref::<CFString>()?.to_string())
}

pub(super) struct Component(au::AudioComponent);

impl Component {
    pub(super) fn load(path: &Path, desc: &Metadata) -> Result<Self> {
        // SAFETY: This test executable only loads our trusted, locally built
        // bundles. rsAirwindowsFactory has the SDK AudioComponentFactoryFunction ABI.
        let library = unsafe { Library::new(path) }.map_err(|e| e.to_string())?;
        // SAFETY: The library remains loaded while the typed symbol is used.
        let symbol =
            unsafe { library.get::<au::AudioComponentFactoryFunction>(b"rsAirwindowsFactory\0") }
                .map_err(|e| e.to_string())?;
        let factory = symbol.ok_or("null rsAirwindowsFactory symbol")?;

        // Probe every sibling even when testing only one bundle.
        for sibling in CATALOG.iter().filter(|other| other.name != desc.name) {
            let mut probe = description(sibling);
            // SAFETY: The factory reads this live description synchronously.
            let plugin = unsafe { factory(NonNull::from(&mut probe)) };
            if let Some(plugin) = NonNull::new(plugin) {
                // SAFETY: This factory returns an owned interface. Our Close
                // releases that allocation even when Open has not run.
                unsafe { ((*plugin.as_ptr()).Close)(plugin.cast()) };
                return Err(format!("factory also creates {}", sibling.plugin_name()));
            }
        }
        let mut description = description(desc);
        let name = CFString::from_str(&format!("{VENDOR}: {}", desc.plugin_name()));
        // SAFETY: Core Audio copies the description and retains the factory.
        // Successful process-local registration has no unregister API, so
        // the image must stay mapped even if later validation fails.
        let component = unsafe {
            au::AudioComponentRegister(
                NonNull::from(&mut description),
                &name,
                Metadata::AU_VERSION,
                Some(factory),
            )
        };
        if component.is_null() {
            return Err("could not register the component in this process".into());
        }
        std::mem::forget(library);
        Ok(Self(component))
    }

    pub(super) fn open<const N: usize>(&self) -> Result<Unit<N>> {
        let mut unit = null_mut();
        // SAFETY: The component remains registered, and unit is writable.
        let status = unsafe { au::AudioComponentInstanceNew(self.0, NonNull::from(&mut unit)) };
        check(status, "AudioComponentInstanceNew")?;
        if unit.is_null() {
            return Err("AudioComponentInstanceNew returned no instance".into());
        }
        Ok(Unit {
            handle: unit,
            input: Rc::default(),
        })
    }

    pub(super) fn check_connection(&self, channels: u32) -> Result<()> {
        for scope in [au::kAudioUnitScope_Input, au::kAudioUnitScope_Global] {
            self.check_connection_scope(channels, scope)
                .map_err(|error| format!("input source scope {scope}: {error}"))?;
        }
        Ok(())
    }

    fn check_connection_scope(&self, channels: u32, scope: u32) -> Result<()> {
        const RATE: f64 = 48_000.0;
        let source = self.open::<MAX>()?;
        source.initialize_with_scope(RATE, channels, scope)?;
        // Open the destination last so it also drops first on every error path.
        let destination = self.open::<MAX>()?;
        let connect = |bus| {
            let connection = au::AudioUnitConnection {
                sourceAudioUnit: source.handle,
                sourceOutputNumber: bus,
                destInputNumber: 0,
            };
            // SAFETY: MakeConnection copies the SDK struct. The source stays
            // initialized and live until the destination closes.
            unsafe { destination.write(au::kAudioUnitProperty_MakeConnection, scope, &connection) }
        };

        // Leave the input at 44.1 kHz. Only the connection can bring it to 48 kHz.
        // SAFETY: The output SampleRate property takes one Float64.
        unsafe {
            destination.write(
                au::kAudioUnitProperty_SampleRate,
                au::kAudioUnitScope_Output,
                &RATE,
            )?;
        }
        connect(0)?;
        if connect(1).is_ok() {
            return Err("accepted a nonexistent source output bus".into());
        }
        // SAFETY: Both units are live and idle. Initialization requires equal
        // rates, and a successful pull still requires the original connection.
        let status = unsafe { au::AudioUnitInitialize(destination.handle) };
        check(status, "AudioUnitInitialize after MakeConnection")?;
        destination.render(channels, 0, 32, Output::Host)?;
        destination.close()?;
        source.close()
    }
}

struct Input {
    start: usize,
    samples: [Vec<f32>; 2],
}

pub(super) struct Unit<const N: usize = MAX> {
    handle: au::AudioUnit,
    // Moving the unit must never move or invalidate the callback context.
    // No other thread can access this synchronous test instance.
    input: Rc<RefCell<Option<Input>>>,
}

impl<const N: usize> Drop for Unit<N> {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: This is the only owner. Rendering is synchronous. Drop
            // is a fallback for errors before the explicit close check.
            unsafe { au::AudioComponentInstanceDispose(self.handle) };
        }
    }
}

impl<const N: usize> Unit<N> {
    pub(super) fn close(mut self) -> Result<()> {
        // SAFETY: The instance is live and has completed every render.
        let status = unsafe { au::AudioUnitUninitialize(self.handle) };
        check(status, "AudioUnitUninitialize")?;
        let handle = std::mem::replace(&mut self.handle, null_mut());
        // SAFETY: Dispose consumes the handle once. Drop now sees null.
        let status = unsafe { au::AudioComponentInstanceDispose(handle) };
        check(status, "AudioComponentInstanceDispose")
    }

    /// # Safety
    /// The storage must match this global property's SDK layout. Initialize
    /// any input fields and keep all referenced data live through the query.
    unsafe fn read<T>(&self, property: u32, element: u32, data: &mut T) -> Result<()> {
        let expected = size_of::<T>() as u32;
        let mut size = expected;
        // SAFETY: The property-specific caller supplies the SDK layout and
        // initialized input fields. The output and length pointers are exclusive.
        let status = unsafe {
            au::AudioUnitGetProperty(
                self.handle,
                property,
                au::kAudioUnitScope_Global,
                element,
                NonNull::from(data).cast(),
                NonNull::from(&mut size),
            )
        };
        check(status, "AudioUnitGetProperty").map_err(|e| format!("property {property}: {e}"))?;
        if size != expected {
            return Err(format!(
                "property {property} returned {size} bytes, expected {expected}"
            ));
        }
        Ok(())
    }

    /// # Safety
    /// The value must match the selected property. If the unit retains a
    /// callback or source, its context or instance must remain live until close.
    unsafe fn write<T>(&self, property: u32, scope: u32, value: &T) -> Result<()> {
        // SAFETY: The caller matches the SDK type. The pointer and byte count
        // refer to the same value and remain valid through this synchronous call.
        let status = unsafe {
            au::AudioUnitSetProperty(
                self.handle,
                property,
                scope,
                0,
                std::ptr::from_ref(value).cast(),
                size_of::<T>() as u32,
            )
        };
        check(status, "AudioUnitSetProperty").map_err(|e| format!("property {property}: {e}"))
    }

    pub(super) fn parameter_bytes(&self) -> Result<usize> {
        let mut bytes = 0;
        // SAFETY: The live unit writes the property size. Writability is optional.
        let status = unsafe {
            au::AudioUnitGetPropertyInfo(
                self.handle,
                au::kAudioUnitProperty_ParameterList,
                0,
                0,
                &raw mut bytes,
                null_mut(),
            )
        };
        check(status, "AudioUnitGetPropertyInfo")?;
        Ok(bytes as usize)
    }

    pub(super) fn set_parameter(&self, id: u32, value: f32, offset: u32) -> Result<()> {
        // SAFETY: The unit is live. Invalid parameter IDs/values return OSStatus.
        check(
            unsafe { au::AudioUnitSetParameter(self.handle, id, 0, 0, value, offset) },
            "AudioUnitSetParameter",
        )
    }

    pub(super) fn parameter(&self, id: u32) -> Result<f32> {
        let mut value = -1.0;
        // SAFETY: One writable parameter value is available for this call.
        let status =
            unsafe { au::AudioUnitGetParameter(self.handle, id, 0, 0, NonNull::from(&mut value)) };
        check(status, "AudioUnitGetParameter")?;
        Ok(value)
    }

    fn menu_labels(&self, id: u32) -> Result<Vec<String>> {
        let mut array = null_mut::<CFArray<CFString>>();
        // SAFETY: The AU returns an owned array of CFStrings for this
        // indexed parameter. The pointer slot is writable for the call.
        let labels = unsafe {
            self.read(au::kAudioUnitProperty_ParameterValueStrings, id, &mut array)?;
            CFRetained::from_raw(NonNull::new(array).ok_or("null parameter menu")?)
        };
        Ok(labels.iter().map(|s| s.to_string()).collect())
    }

    pub(super) fn parameter_info(&self, id: u32, labels: &[&str]) -> Result<(String, f32, bool)> {
        let mut info = MaybeUninit::<au::AudioUnitParameterInfo>::uninit();
        // SAFETY: ParameterInfo is output-only. read checks success and the
        // complete SDK byte count before assuming initialization.
        let info = unsafe {
            self.read(au::kAudioUnitProperty_ParameterInfo, id, &mut info)?;
            info.assume_init()
        };
        if !info
            .flags
            .contains(au::AudioUnitParameterOptions::Flag_CFNameRelease)
        {
            return Err(format!("parameter {id} did not transfer its name"));
        }
        let name = NonNull::new(info.cfNameString.cast_mut()).ok_or("null parameter name")?;
        // SAFETY: Flag_CFNameRelease transfers a +1 reference to this host.
        let name = unsafe { CFRetained::from_raw(name) };
        let expected = if labels.is_empty() {
            au::AudioUnitParameterUnit::Generic
        } else {
            if self.menu_labels(id)? != labels {
                return Err(format!("wrong menu choices for parameter {id}"));
            }
            au::AudioUnitParameterUnit::Indexed
        };
        if info.unit != expected
            || info.minValue != 0.0
            || info.maxValue != labels.len().max(2) as f32 - 1.0
        {
            return Err(format!("unexpected range or unit for parameter {id}"));
        }
        let setup = info
            .flags
            .contains(au::AudioUnitParameterOptions::Flag_NonRealTime);
        Ok((name.to_string(), info.defaultValue, setup))
    }

    pub(super) fn display(&self, id: u32, value: f32) -> Result<(String, f32)> {
        let mut display = au::AudioUnitParameterStringFromValue {
            inParamID: id,
            inValue: NonNull::from(&value),
            outString: std::ptr::null(),
        };
        // SAFETY: The SDK query points to a live value for this call.
        unsafe {
            self.read(
                au::kAudioUnitProperty_ParameterStringFromValue,
                0,
                &mut display,
            )?;
        }
        let text = NonNull::new(display.outString.cast_mut()).ok_or("null parameter display")?;
        // SAFETY: The successful query transfers a +1 CFString reference.
        let text = unsafe { CFRetained::from_raw(text) };
        let mut parse = au::AudioUnitParameterValueFromString {
            inParamID: id,
            inString: NonNull::from(&*text),
            outValue: -1.0,
        };
        // SAFETY: The input CFString stays retained until the parse completes.
        unsafe {
            self.read(
                au::kAudioUnitProperty_ParameterValueFromString,
                0,
                &mut parse,
            )?;
        }
        Ok((text.to_string(), parse.outValue))
    }

    pub(super) fn check_invalid_state(&self) -> Result<()> {
        let invalid = CFString::from_str("invalid");
        let wrong_type = std::ptr::from_ref(&*invalid);
        for size in [4, 8] {
            // SAFETY: Both sizes fit the pointer storage on macOS. The pointer
            // names a live CF object. Neither case represents a valid preset.
            let status = unsafe {
                au::AudioUnitSetProperty(
                    self.handle,
                    au::kAudioUnitProperty_ClassInfo,
                    0,
                    0,
                    (&raw const wrong_type).cast(),
                    size,
                )
            };
            if status == 0 {
                return Err(format!("accepted invalid {size}-byte ClassInfo"));
            }
        }
        Ok(())
    }

    pub(super) fn preset(&self) -> Result<CFRetained<Preset>> {
        let mut state = null_mut::<Preset>();
        // SAFETY: Our AU's ClassInfo writes a retained CFDictionary with
        // string keys and CFType values, the exact type of this slot.
        unsafe { self.read(au::kAudioUnitProperty_ClassInfo, 0, &mut state)? };
        let state = NonNull::new(state).ok_or("null ClassInfo")?;
        // SAFETY: The host takes ownership of that +1 reference exactly once.
        Ok(unsafe { CFRetained::from_raw(state) })
    }

    pub(super) fn restore(&self, preset: &CFType) -> Result<()> {
        let state = std::ptr::from_ref(preset);
        // SAFETY: ClassInfo reads one pointer to the retained preset.
        unsafe { self.write(au::kAudioUnitProperty_ClassInfo, 0, &state) }
    }

    pub(super) fn restore_with_name(&self, preset: &Preset, name: &str) -> Result<()> {
        let copy = CFMutableDictionary::<CFString, CFType>::empty();
        let (keys, values) = preset.to_vecs();
        for (key, value) in keys.iter().zip(values) {
            copy.add(key, &value);
        }
        copy.set(&CFString::from_str("name"), &CFString::from_str(name));
        self.restore(&copy)
    }

    pub(super) fn reset(&self, bypass: bool) -> Result<()> {
        // SAFETY: The live unit is idle. BypassEffect takes one UInt32.
        unsafe {
            check(au::AudioUnitReset(self.handle, 0, 0), "AudioUnitReset")?;
            self.write(au::kAudioUnitProperty_BypassEffect, 0, &u32::from(bypass))
        }
    }

    pub(super) fn initialize(&self, rate: f64, channels: u32) -> Result<()> {
        self.initialize_with_scope(rate, channels, au::kAudioUnitScope_Input)
    }

    fn initialize_with_scope(&self, rate: f64, channels: u32, scope: u32) -> Result<()> {
        let format = AudioStreamBasicDescription {
            mSampleRate: rate,
            mFormatID: kAudioFormatLinearPCM,
            mFormatFlags: kAudioFormatFlagsNativeFloatPacked | kAudioFormatFlagIsNonInterleaved,
            mBytesPerPacket: 4,
            mFramesPerPacket: 1,
            mBytesPerFrame: 4,
            mChannelsPerFrame: channels,
            mBitsPerChannel: 32,
            mReserved: 0,
        };
        let callback = au::AURenderCallbackStruct {
            inputProc: Some(input),
            inputProcRefCon: Rc::as_ptr(&self.input).cast_mut().cast(),
        };
        // SAFETY: SDK properties receive their concrete C types. The unit
        // copies each property. The callback context outlives disposal and
        // every synchronous render, even if the owning Unit moves.
        unsafe {
            for scope in [au::kAudioUnitScope_Input, au::kAudioUnitScope_Output] {
                self.write(au::kAudioUnitProperty_StreamFormat, scope, &format)?;
            }
            self.write(au::kAudioUnitProperty_MaximumFramesPerSlice, 0, &(N as u32))?;
            self.write(au::kAudioUnitProperty_SetRenderCallback, scope, &callback)?;
            check(au::AudioUnitInitialize(self.handle), "AudioUnitInitialize")
        }
    }

    pub(super) fn latency(&self) -> Result<f64> {
        let mut seconds = 0.0;
        // SAFETY: Latency writes one Float64 in seconds.
        unsafe { self.read(au::kAudioUnitProperty_Latency, 0, &mut seconds)? };
        Ok(seconds)
    }

    pub(super) fn tail(&self) -> Result<Option<f64>> {
        // An unspecified tail omits the property. A zero tail advertises it.
        let (mut bytes, mut writable) = (0, 1);
        // SAFETY: The unit is live and both outputs are exclusive for this call.
        let status = unsafe {
            au::AudioUnitGetPropertyInfo(
                self.handle,
                au::kAudioUnitProperty_TailTime,
                au::kAudioUnitScope_Global,
                0,
                &raw mut bytes,
                &raw mut writable,
            )
        };
        if status == au::kAudioUnitErr_InvalidProperty {
            return Ok(None);
        }
        check(status, "AudioUnitGetPropertyInfo(TailTime)")?;
        if bytes as usize != size_of::<f64>() || writable != 0 {
            return Err(format!("TailTime has {bytes} bytes, writable={writable}"));
        }
        let mut seconds = f64::NAN;
        // SAFETY: TailTime writes one Float64 in seconds.
        unsafe { self.read(au::kAudioUnitProperty_TailTime, 0, &mut seconds)? };
        Ok(Some(seconds))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Output {
    Host,
    Unit,
    ShortLastChannel,
}

// AudioBufferList has a trailing variable-length array. Reserve both channels.
#[repr(C)]
struct List {
    channels: u32,
    buffers: [AudioBuffer; 2],
}

const _: () = assert!(
    std::mem::offset_of!(List, buffers) == std::mem::offset_of!(AudioBufferList, mBuffers),
    "the test host must supply an SDK-compatible audio list"
);

impl<const N: usize> Unit<N> {
    pub(super) fn supply(&self, start: usize, input: [&[f64]; 2]) {
        let mut slot = self.input.borrow_mut();
        let source = slot.get_or_insert_with(|| Input {
            start,
            samples: std::array::from_fn(|_| Vec::with_capacity(N)),
        });
        source.start = start;
        for (samples, channel) in source.samples.iter_mut().zip(input) {
            samples.clear();
            samples.extend(channel.iter().map(|&x| x as f32));
        }
    }

    pub(super) fn render(
        &self,
        channels: u32,
        offset: usize,
        frames: usize,
        destination: Output,
    ) -> Result<[[f32; N]; 2]> {
        if !(1..=2).contains(&channels) || !(1..=N + 1).contains(&frames) {
            return Err(format!("invalid test dimensions {channels} × {frames}"));
        }
        // SAFETY: Timestamps are numeric fields and bitflags. Only sample
        // time is marked valid and all remaining fields may be zero.
        let mut time: AudioTimeStamp = unsafe { std::mem::zeroed() };
        time.mFlags = AudioTimeStampFlags::SampleTimeValid;
        time.mSampleTime = offset as f64;
        let oversized = frames > N;
        let bytes = (frames * size_of::<f32>()) as u32;
        let mut output = [[0f32; N]; 2];
        let mut list = List {
            channels,
            buffers: std::array::from_fn(|ch| AudioBuffer {
                mNumberChannels: u32::from(destination != Output::Unit),
                mDataByteSize: if oversized || destination == Output::Unit {
                    0
                } else {
                    bytes
                },
                mData: if destination == Output::Unit || oversized {
                    null_mut()
                } else {
                    output[ch].as_mut_ptr().cast()
                },
            }),
        };
        let expected_error = if oversized {
            Some(au::kAudioUnitErr_TooManyFramesToProcess)
        } else if destination == Output::ShortLastChannel {
            // The storage stays live and large enough even if the AU ignores
            // the advertised size. Only the final channel is short.
            list.buffers[channels as usize - 1].mDataByteSize -= 1;
            Some(au::kAudioUnitErr_FormatNotSupported)
        } else {
            None
        };
        // A premature pull would make input's try_borrow fail with a
        // distinct OSStatus, exposing a source read on a rejected request.
        let _blocked_input = expected_error.map(|_| self.input.borrow_mut());
        let mut flags = AudioUnitRenderActionFlags::empty();
        // SAFETY: The synchronous call has live flags, timestamp and storage
        // for both channels. Null sample pointers request AU allocation.
        let status = unsafe {
            au::AudioUnitRender(
                self.handle,
                &raw mut flags,
                NonNull::from(&mut time),
                0,
                frames as u32,
                NonNull::from(&mut list).cast(),
            )
        };
        if let Some(expected) = expected_error {
            return if status == expected {
                Ok(output)
            } else {
                Err(format!(
                    "invalid render returned OSStatus {status}, expected {expected}"
                ))
            };
        }
        check(status, "AudioUnitRender")?;
        if list.channels != channels {
            return Err(format!(
                "render changed the channel count to {}",
                list.channels
            ));
        }
        for (buffer, samples) in list.buffers.iter().zip(&mut output).take(channels as usize) {
            let ptr = buffer.mData.cast::<f32>();
            if buffer.mNumberChannels != 1
                || buffer.mDataByteSize != bytes
                || ptr.is_null()
                || !ptr.is_aligned()
            {
                return Err("render returned an invalid planar buffer".into());
            }
            if ptr != samples.as_mut_ptr() {
                // SAFETY: A successful render supplies the checked number of
                // initialized samples until the next call. Copy AU-owned output
                // before returning so no native buffer escapes this method.
                unsafe { std::ptr::copy(ptr, samples.as_mut_ptr(), frames) };
            }
        }
        Ok(output)
    }
}

/// # Safety
/// The AU supplies a live timestamp and a writable list containing its
/// declared buffers. Each non-null sample pointer covers mDataByteSize bytes.
/// The context is the live input slot installed by Unit::initialize.
unsafe extern "C-unwind" fn input(
    context: NonNull<c_void>,
    _: NonNull<AudioUnitRenderActionFlags>,
    time: NonNull<AudioTimeStamp>,
    _: u32,
    frames: u32,
    list: *mut AudioBufferList,
) -> i32 {
    if list.is_null() || !list.is_aligned() || frames > u32::MAX / 4 {
        return au::kAudioUnitErr_FormatNotSupported;
    }
    // SAFETY: Both header pointers are live for this callback.
    let (offset, count) = unsafe { (time.as_ref().mSampleTime as usize, (*list).mNumberBuffers) };
    if !(1..=2).contains(&count) || offset.checked_add(frames as usize).is_none() {
        return au::kAudioUnitErr_FormatNotSupported;
    }
    // SAFETY: Only Unit::initialize installs this callback. Its owner keeps
    // the slot alive and unmodified until this synchronous call returns.
    let slot = unsafe { context.cast::<RefCell<Option<Input>>>().as_ref() };
    let Ok(source) = slot.try_borrow() else {
        return au::kAudioUnitErr_CannotDoInCurrentContext;
    };
    // SAFETY: The variable-size array contains count writable AudioBuffers.
    let buffers = unsafe {
        let first = (&raw mut (*list).mBuffers).cast::<AudioBuffer>();
        std::slice::from_raw_parts_mut(first, count as usize)
    };
    for (ch, buffer) in buffers.iter_mut().enumerate() {
        let data = buffer.mData.cast::<MaybeUninit<f32>>();
        if buffer.mNumberChannels != 1
            || data.is_null()
            || !data.is_aligned()
            || buffer.mDataByteSize < frames * 4
        {
            return au::kAudioUnitErr_FormatNotSupported;
        }
        // SAFETY: The AU allocated the checked number of aligned floats.
        // The input callback initializes them before the render reads them.
        let samples = unsafe { std::slice::from_raw_parts_mut(data, frames as usize) };
        if let Some(source) = source.as_ref() {
            let Some(start) = offset.checked_sub(source.start) else {
                return au::kAudioUnitErr_InvalidParameter;
            };
            let Some(block) = source.samples[ch].get(start..start + frames as usize) else {
                return au::kAudioUnitErr_InvalidParameter;
            };
            for (dst, &x) in samples.iter_mut().zip(block) {
                dst.write(x);
            }
        } else {
            for (i, dst) in samples.iter_mut().enumerate() {
                dst.write(sample(ch, i + offset));
            }
        }
    }
    0
}
