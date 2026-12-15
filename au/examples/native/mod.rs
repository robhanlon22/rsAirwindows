//! The host's native boundary. Load only trusted builds of this crate.
//! A component stays registered for the process lifetime. An instance owns
//! exactly one `AudioUnit` handle and closes it even if a check fails.

use super::{MAX, Result, sample};
use airwindows_catalog::CATALOG;
use airwindows_dsp::{Descriptor, VENDOR};
use libloading::Library;
use objc2_audio_toolbox::{self as au, AudioComponentDescription, AudioUnitRenderActionFlags};
use objc2_core_audio_types::{
    AudioBuffer, AudioBufferList, AudioStreamBasicDescription, AudioTimeStamp, AudioTimeStampFlags,
    kAudioFormatFlagIsNonInterleaved, kAudioFormatFlagsNativeFloatPacked, kAudioFormatLinearPCM,
};
use objc2_core_foundation::{CFDictionary, CFMutableDictionary, CFRetained, CFString, CFType};
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::path::Path;
use std::ptr::{NonNull, null_mut};

fn check(status: i32, operation: &str) -> Result<()> {
    match status {
        0 => Ok(()),
        code => Err(format!("{operation} returned OSStatus {code}")),
    }
}

fn description(desc: &Descriptor) -> Result<AudioComponentDescription> {
    let subtype = desc
        .id
        .strip_prefix("rs")
        .and_then(|id| id.as_bytes().try_into().ok())
        .ok_or_else(|| format!("invalid AU identifier {:?}", desc.id))?;
    Ok(AudioComponentDescription {
        componentType: u32::from_be_bytes(*b"aufx"),
        componentSubType: u32::from_be_bytes(subtype),
        componentManufacturer: u32::from_be_bytes(*b"rsAw"),
        componentFlags: 0,
        componentFlagsMask: 0,
    })
}

type Preset = CFDictionary<CFString, CFType>;

pub(super) fn preset_name(preset: &Preset) -> Option<String> {
    let name = preset.get(&CFString::from_str("name"))?;
    Some(name.downcast_ref::<CFString>()?.to_string())
}

pub(super) struct Component(au::AudioComponent);

impl Component {
    pub(super) fn load(path: &Path, desc: &Descriptor) -> Result<Self> {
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
            let mut probe = description(sibling)?;
            // SAFETY: The factory reads this live description synchronously.
            let plugin = unsafe { factory(NonNull::from(&mut probe)) };
            if let Some(plugin) = NonNull::new(plugin) {
                // SAFETY: This factory returns an owned interface. Our Close
                // releases that allocation even when Open has not run.
                unsafe { ((*plugin.as_ptr()).Close)(plugin.cast()) };
                return Err(format!("factory also creates {}", sibling.plugin_name()));
            }
        }
        let mut description = description(desc)?;
        let name = CFString::from_str(&format!("{VENDOR}: {}", desc.plugin_name()));
        // SAFETY: Core Audio copies the description and retains the factory.
        // Successful process-local registration has no unregister API, so
        // the image must stay mapped even if later validation fails.
        let component = unsafe {
            au::AudioComponentRegister(NonNull::from(&mut description), &name, 256, Some(factory))
        };
        if component.is_null() {
            return Err("could not register the component in this process".into());
        }
        std::mem::forget(library);
        Ok(Self(component))
    }

    pub(super) fn open(&self) -> Result<Unit> {
        let mut unit = null_mut();
        // SAFETY: The component remains registered, and unit is writable.
        let status = unsafe { au::AudioComponentInstanceNew(self.0, NonNull::from(&mut unit)) };
        check(status, "AudioComponentInstanceNew")?;
        if unit.is_null() {
            return Err("AudioComponentInstanceNew returned no instance".into());
        }
        Ok(Unit(unit))
    }

    pub(super) fn check_connection(&self, channels: u32) -> Result<()> {
        const RATE: f64 = 48_000.0;
        let source = self.open()?;
        source.initialize(RATE, channels)?;
        // Open the destination last so it also drops first on every error path.
        let destination = self.open()?;
        let connect = |bus| {
            let connection = au::AudioUnitConnection {
                sourceAudioUnit: source.0,
                sourceOutputNumber: bus,
                destInputNumber: 0,
            };
            // SAFETY: MakeConnection copies the SDK struct. The source stays
            // initialized and live until the destination closes.
            unsafe {
                destination.write(
                    au::kAudioUnitProperty_MakeConnection,
                    au::kAudioUnitScope_Input,
                    &connection,
                )
            }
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
        let status = unsafe { au::AudioUnitInitialize(destination.0) };
        check(status, "AudioUnitInitialize after MakeConnection")?;
        destination.render(channels, 0, 32, false)?;
        destination.close()?;
        source.close()
    }
}

pub(super) struct Unit(au::AudioUnit);

impl Drop for Unit {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: This is the only owner. Rendering is synchronous. Drop
            // is a fallback for errors before the explicit close check.
            unsafe { au::AudioComponentInstanceDispose(self.0) };
        }
    }
}

impl Unit {
    pub(super) fn close(mut self) -> Result<()> {
        // SAFETY: The instance is live and has completed every render.
        let status = unsafe { au::AudioUnitUninitialize(self.0) };
        check(status, "AudioUnitUninitialize")?;
        let handle = std::mem::replace(&mut self.0, null_mut());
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
                self.0,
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
                self.0,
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
                self.0,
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
            unsafe { au::AudioUnitSetParameter(self.0, id, 0, 0, value, offset) },
            "AudioUnitSetParameter",
        )
    }

    pub(super) fn parameter(&self, id: u32) -> Result<f32> {
        let mut value = -1.0;
        // SAFETY: One writable parameter value is available for this call.
        let status =
            unsafe { au::AudioUnitGetParameter(self.0, id, 0, 0, NonNull::from(&mut value)) };
        check(status, "AudioUnitGetParameter")?;
        Ok(value)
    }

    pub(super) fn parameter_info(&self, id: u32) -> Result<(String, f32, bool)> {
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
                    self.0,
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
            check(au::AudioUnitReset(self.0, 0, 0), "AudioUnitReset")?;
            self.write(au::kAudioUnitProperty_BypassEffect, 0, &u32::from(bypass))
        }
    }

    pub(super) fn initialize(&self, rate: f64, channels: u32) -> Result<()> {
        // input uses no per-instance data, but the SDK requires a non-null context.
        static CONTEXT: u8 = 0;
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
            inputProcRefCon: (&raw const CONTEXT).cast_mut().cast(),
        };
        // SAFETY: SDK properties receive their concrete C types. The unit
        // copies each property and both callback and cookie have static lifetime.
        unsafe {
            for scope in [au::kAudioUnitScope_Input, au::kAudioUnitScope_Output] {
                self.write(au::kAudioUnitProperty_StreamFormat, scope, &format)?;
            }
            self.write(
                au::kAudioUnitProperty_MaximumFramesPerSlice,
                0,
                &(MAX as u32),
            )?;
            self.write(
                au::kAudioUnitProperty_SetRenderCallback,
                au::kAudioUnitScope_Input,
                &callback,
            )?;
            check(au::AudioUnitInitialize(self.0), "AudioUnitInitialize")
        }
    }

    pub(super) fn latency(&self) -> Result<f64> {
        let mut seconds = 0.0;
        // SAFETY: Latency writes one Float64 in seconds.
        unsafe { self.read(au::kAudioUnitProperty_Latency, 0, &mut seconds)? };
        Ok(seconds)
    }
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

impl Unit {
    pub(super) fn render(
        &self,
        channels: u32,
        offset: usize,
        frames: usize,
        allocate: bool,
    ) -> Result<[[f32; MAX]; 2]> {
        if !(1..=2).contains(&channels) || !(1..=MAX + 1).contains(&frames) {
            return Err(format!("invalid test dimensions {channels} × {frames}"));
        }
        // SAFETY: Timestamps are numeric fields and bitflags. Only sample
        // time is marked valid and all remaining fields may be zero.
        let mut time: AudioTimeStamp = unsafe { std::mem::zeroed() };
        time.mFlags = AudioTimeStampFlags::SampleTimeValid;
        time.mSampleTime = offset as f64;
        let oversized = frames > MAX;
        let bytes = (frames * size_of::<f32>()) as u32;
        let mut output = [[0f32; MAX]; 2];
        let mut list = List {
            channels,
            buffers: std::array::from_fn(|ch| AudioBuffer {
                mNumberChannels: 1,
                mDataByteSize: if oversized { 0 } else { bytes },
                mData: if allocate || oversized {
                    null_mut()
                } else {
                    output[ch].as_mut_ptr().cast()
                },
            }),
        };
        let mut flags = AudioUnitRenderActionFlags::empty();
        // SAFETY: The synchronous call has live flags, timestamp and storage
        // for both channels. Null sample pointers request AU allocation.
        let status = unsafe {
            au::AudioUnitRender(
                self.0,
                &raw mut flags,
                NonNull::from(&mut time),
                0,
                frames as u32,
                NonNull::from(&mut list).cast(),
            )
        };
        if oversized {
            return if status == au::kAudioUnitErr_TooManyFramesToProcess {
                Ok(output)
            } else {
                Err(format!(
                    "oversized render returned unexpected OSStatus {status}"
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
unsafe extern "C-unwind" fn input(
    _: NonNull<c_void>,
    _: NonNull<AudioUnitRenderActionFlags>,
    time: NonNull<AudioTimeStamp>,
    _: u32,
    frames: u32,
    list: *mut AudioBufferList,
) -> i32 {
    if list.is_null() || !list.is_aligned() || frames as usize > MAX {
        return au::kAudioUnitErr_FormatNotSupported;
    }
    // SAFETY: Both header pointers are live for this callback.
    let (offset, count) = unsafe { (time.as_ref().mSampleTime as usize, (*list).mNumberBuffers) };
    if !(1..=2).contains(&count) || offset.checked_add(frames as usize).is_none() {
        return au::kAudioUnitErr_FormatNotSupported;
    }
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
        for (i, slot) in samples.iter_mut().enumerate() {
            slot.write(sample(ch, i + offset));
        }
    }
    0
}
