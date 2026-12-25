//! Property validation, control changes and Core Foundation ownership at the AU boundary.
use crate::render::{Callback, Source};
use crate::{BUSY, Plugin, Status, guard, state};
use objc2_audio_toolbox::{
    self as au, AUChannelInfo, AUPreset, AudioUnit, AudioUnitConnection, AudioUnitParameterInfo,
    AudioUnitParameterOptions, AudioUnitParameterStringFromValue, AudioUnitParameterUnit,
    AudioUnitParameterValueFromString,
};
use objc2_core_audio_types::{
    AudioStreamBasicDescription, kAudioFormatFlagIsNonInterleaved,
    kAudioFormatFlagsNativeFloatPacked, kAudioFormatLinearPCM,
};
use objc2_core_foundation::{CFArray, CFRetained, CFString, CFType};
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::ptr::{NonNull, null};
use std::sync::atomic::Ordering::Relaxed;

const GLOBAL: u32 = au::kAudioUnitScope_Global;
const INPUT: u32 = au::kAudioUnitScope_Input;
const OUTPUT: u32 = au::kAudioUnitScope_Output;
const INVALID: i32 = au::kAudioUnitErr_InvalidPropertyValue;

type ListenerProc = unsafe extern "C" fn(*mut c_void, AudioUnit, u32, u32, u32);

#[derive(Clone, Copy)]
pub(super) struct Listener {
    id: u32,
    function: ListenerProc,
    context: *mut c_void,
}

/// # Safety
/// The host must keep the callback and context valid through removal or close.
pub(super) unsafe extern "C" fn listen(
    unit: &Plugin,
    id: u32,
    function: Option<ListenerProc>,
    context: *mut c_void,
) -> i32 {
    guard(|| {
        let function = function.ok_or(INVALID)?;
        unit.listeners
            .try_borrow_mut()
            .map_err(|_| BUSY)?
            .push(Listener {
                id,
                function,
                context,
            });
        Ok(())
    })
}

fn unregister(
    unit: &Plugin,
    id: u32,
    function: Option<ListenerProc>,
    context: Option<*mut c_void>,
) -> i32 {
    guard(|| {
        let function = function.ok_or(INVALID)?;
        unit.listeners
            .try_borrow_mut()
            .map_err(|_| BUSY)?
            .retain(|listener| {
                listener.id != id
                    || !std::ptr::fn_addr_eq(listener.function, function)
                    || context.is_some_and(|ctx| ctx != listener.context)
            });
        Ok(())
    })
}

pub(super) extern "C" fn remove(unit: &Plugin, id: u32, function: Option<ListenerProc>) -> i32 {
    unregister(unit, id, function, None)
}

pub(super) extern "C" fn remove_exact(
    unit: &Plugin,
    id: u32,
    function: Option<ListenerProc>,
    context: *mut c_void,
) -> i32 {
    unregister(unit, id, function, Some(context))
}

pub(super) fn changed(unit: &Plugin, id: u32, scope: u32, elem: u32) {
    if let Ok(listeners) = unit.listeners.try_borrow() {
        for listener in listeners.iter().filter(|l| l.id == id) {
            // SAFETY: registration keeps this host callback and its opaque
            // context live until removal. Never hold processing state here.
            unsafe {
                (listener.function)(listener.context, unit.instance, id, scope, elem);
            }
        }
    }
}

fn stream(rate: f64, channels: u32) -> AudioStreamBasicDescription {
    AudioStreamBasicDescription {
        mSampleRate: rate,
        mFormatID: kAudioFormatLinearPCM,
        mFormatFlags: kAudioFormatFlagsNativeFloatPacked | kAudioFormatFlagIsNonInterleaved,
        mBytesPerPacket: 4,
        mFramesPerPacket: 1,
        mBytesPerFrame: 4,
        mChannelsPerFrame: channels,
        mBitsPerChannel: 32,
        mReserved: 0,
    }
}

fn param_info(unit: &Plugin, index: usize) -> AudioUnitParameterInfo {
    use AudioUnitParameterOptions as Options;
    let param = &unit.desc.params[index];
    let mut flags = Options::Flag_IsReadable
        | Options::Flag_IsWritable
        | Options::Flag_CFNameRelease
        | Options::Flag_HasCFNameString
        | Options::Flag_ValuesHaveStrings;
    if unit.desc.setup_parameter() == Some(index) {
        flags |= Options::Flag_NonRealTime;
    }
    let mut name = [0; 52];
    for (ch, byte) in name[..51].iter_mut().zip(param.name.bytes()) {
        *ch = byte.cast_signed();
    }
    let steps = unit.desc.menu_steps(index);
    AudioUnitParameterInfo {
        name,
        unitName: null(),
        clumpID: 0,
        cfNameString: CFRetained::into_raw(CFString::from_str(param.name)).as_ptr(),
        unit: if steps == 0 {
            AudioUnitParameterUnit::Generic
        } else {
            AudioUnitParameterUnit::Indexed
        },
        minValue: 0.0,
        maxValue: steps.max(1) as f32,
        defaultValue: unit.host_parameter(index, param.default),
        flags,
    }
}

fn requires_uninitialized(id: u32) -> bool {
    matches!(
        id,
        au::kAudioUnitProperty_SampleRate
            | au::kAudioUnitProperty_StreamFormat
            | au::kAudioUnitProperty_MaximumFramesPerSlice
            | au::kAudioUnitProperty_ShouldAllocateBuffer
    )
}

// Share the exact property contract between all three selectors. In particular
// an element for ParameterInfo is a parameter ID, not a bus number.
fn spec(unit: &Plugin, id: u32, scope: u32, elem: u32) -> Result<(u32, bool), i32> {
    if elem != 0
        && !matches!(
            id,
            au::kAudioUnitProperty_ParameterInfo
                | au::kAudioUnitProperty_ParameterValueStrings
                | au::kAudioUnitProperty_ParameterStringFromValue
                | au::kAudioUnitProperty_ParameterValueFromString
        )
    {
        return Err(au::kAudioUnitErr_InvalidElement);
    }
    if scope > OUTPUT {
        return Err(au::kAudioUnitErr_InvalidScope);
    }
    let (size, write) = match (id, scope) {
        (au::kAudioUnitProperty_CocoaUI, GLOBAL) if unit.editor.is_some() => {
            (size_of::<au::AudioUnitCocoaViewInfo>(), false)
        }
        (au::kAudioUnitProperty_PresentPreset, GLOBAL) => (size_of::<AUPreset>(), true),
        (au::kAudioUnitProperty_ClassInfo, GLOBAL) => (size_of::<*const CFType>(), true),
        (au::kAudioUnitProperty_MakeConnection, INPUT) => (size_of::<AudioUnitConnection>(), true),
        (au::kAudioUnitProperty_SampleRate, INPUT | OUTPUT) => (size_of::<f64>(), true),
        (au::kAudioUnitProperty_ParameterList, GLOBAL) => {
            (unit.desc.params.len() * size_of::<u32>(), false)
        }
        (au::kAudioUnitProperty_ParameterList, _) => (0, false),
        (au::kAudioUnitProperty_ParameterInfo, GLOBAL) => {
            if elem as usize >= unit.desc.params.len() {
                return Err(au::kAudioUnitErr_InvalidParameter);
            }
            (size_of::<AudioUnitParameterInfo>(), false)
        }
        (au::kAudioUnitProperty_ParameterValueStrings, GLOBAL) => {
            if elem as usize >= unit.desc.params.len() {
                return Err(au::kAudioUnitErr_InvalidParameter);
            }
            if unit.desc.menu(elem as usize).is_none() {
                return Err(au::kAudioUnitErr_InvalidProperty);
            }
            (size_of::<*const CFArray<CFString>>(), false)
        }
        (au::kAudioUnitProperty_ParameterStringFromValue, GLOBAL) => {
            (size_of::<AudioUnitParameterStringFromValue>(), false)
        }
        (au::kAudioUnitProperty_ParameterValueFromString, GLOBAL) => {
            (size_of::<AudioUnitParameterValueFromString>(), false)
        }
        (au::kAudioUnitProperty_StreamFormat, INPUT | OUTPUT) => {
            (size_of::<AudioStreamBasicDescription>(), true)
        }
        (au::kAudioUnitProperty_ElementCount, _)
        | (au::kAudioUnitProperty_InPlaceProcessing, GLOBAL) => (size_of::<u32>(), false),
        (au::kAudioUnitProperty_Latency, GLOBAL) => (size_of::<f64>(), false),
        (au::kAudioUnitProperty_TailTime, GLOBAL) if unit.desc.tail_at(44_100.).is_some() => {
            (size_of::<f64>(), false)
        }
        (au::kAudioUnitProperty_SupportedNumChannels, GLOBAL) => {
            (size_of::<AUChannelInfo>(), false)
        }
        (
            au::kAudioUnitProperty_MaximumFramesPerSlice | au::kAudioUnitProperty_BypassEffect,
            GLOBAL,
        )
        | (au::kAudioUnitProperty_ShouldAllocateBuffer, INPUT | OUTPUT) => (size_of::<u32>(), true),
        (au::kAudioUnitProperty_LastRenderError, GLOBAL) => (size_of::<i32>(), false),
        (au::kAudioUnitProperty_SetRenderCallback, INPUT) => (size_of::<Callback>(), true),
        _ => return Err(au::kAudioUnitErr_InvalidProperty),
    };
    Ok((u32::try_from(size).map_err(|_| INVALID)?, write))
}

pub(super) extern "C" fn info(
    unit: &Plugin,
    id: u32,
    scope: u32,
    elem: u32,
    size: Option<&mut MaybeUninit<u32>>,
    writable: Option<&mut MaybeUninit<u8>>,
) -> i32 {
    guard(|| {
        let (len, write) = spec(unit, id, scope, elem)?;
        if let Some(size) = size {
            size.write(len);
        }
        if let Some(writable) = writable {
            let active = requires_uninitialized(id)
                && !unit
                    .kernel
                    .try_borrow()
                    .is_ok_and(|kernel| kernel.is_none());
            writable.write(u8::from(write && !active));
        }
        Ok(())
    })
}

// Output storage comes from C and may have arbitrary alignment. Check the
// selected SDK type against the advertised size before touching host memory.
fn write<T: Copy>(output: &mut [MaybeUninit<u8>], value: T) -> Status {
    if output.len() != size_of::<T>() {
        return Err(INVALID);
    }
    // SAFETY: The exclusive slice covers exactly one T, including any padding.
    unsafe { output.as_mut_ptr().cast::<T>().write_unaligned(value) };
    Ok(())
}

/// # Safety
/// The host supplies a writable `AudioUnitParameterStringFromValue` with
/// initialized inputs. A non-null `inValue` points to a readable float.
unsafe fn format_parameter(unit: &Plugin, query: *mut AudioUnitParameterStringFromValue) -> Status {
    // SAFETY: Read only the two initialized input fields. The SDK permits
    // null for the current value even though the binding models it as NonNull.
    let (index, ptr) = unsafe {
        (
            (&raw const (*query).inParamID).read_unaligned() as usize,
            (&raw const (*query).inValue)
                .cast::<*const f32>()
                .read_unaligned(),
        )
    };
    let current = unit
        .controls
        .current()
        .params
        .get(index)
        .ok_or(au::kAudioUnitErr_InvalidParameter)?;
    let value = if ptr.is_null() {
        f32::from_bits(current.load(Relaxed))
    } else {
        // SAFETY: Non-null inValue is live for the duration of the query.
        let supplied = unsafe { ptr.read_unaligned() };
        unit.normalized_parameter(index, supplied).ok_or(INVALID)?
    };
    let mut text = unit.desc.display(index, f64::from(value));
    text.push_str(unit.desc.unit_separator(index));
    text.push_str(unit.desc.unit(index));
    let string = CFRetained::into_raw(CFString::from_str(&text));
    // SAFETY: outString is writable. The host takes the +1 reference.
    unsafe { (&raw mut (*query).outString).write_unaligned(string.as_ptr()) };
    Ok(())
}

/// # Safety
/// The host supplies a writable `AudioUnitParameterValueFromString` with
/// initialized inputs. Any non-null `inString` is a live Core Foundation object.
unsafe fn parse_parameter(unit: &Plugin, query: *mut AudioUnitParameterValueFromString) -> Status {
    // SAFETY: Read only initialized input fields. Check null and dynamic type
    // before using the object as a CFString.
    let (index, object) = unsafe {
        (
            (&raw const (*query).inParamID).read_unaligned() as usize,
            (&raw const (*query).inString)
                .cast::<*const CFType>()
                .read_unaligned()
                .as_ref(),
        )
    };
    if index >= unit.desc.params.len() {
        return Err(au::kAudioUnitErr_InvalidParameter);
    }
    let text = object
        .and_then(CFType::downcast_ref::<CFString>)
        .ok_or(INVALID)?;
    let value = unit
        .desc
        .parse_display(index, &text.to_string())
        .filter(|v| (0.0..=1.0).contains(v))
        .ok_or(INVALID)?;
    let host_value = unit.host_parameter(index, value as f32);
    // SAFETY: outValue is writable. Leave it untouched on parse failure.
    unsafe { (&raw mut (*query).outValue).write_unaligned(host_value) };
    Ok(())
}

/// # Safety
/// Non-null data must be writable for the supplied byte count. String
/// conversion properties additionally require the SDK input fields and
/// any non-null pointers they contain to remain valid through the call.
pub(super) unsafe extern "C" fn get(
    unit: &Plugin,
    id: u32,
    scope: u32,
    elem: u32,
    data: *mut c_void,
    size: &mut u32,
) -> i32 {
    guard(|| {
        let (len, _) = spec(unit, id, scope, elem)?;
        if *size < len || (len > 0 && data.is_null()) {
            return Err(INVALID);
        }
        *size = len;
        if len == 0 {
            return Ok(());
        }
        let bus = scope.saturating_sub(1) as usize;
        // SAFETY: The host supplies the checked number of writable bytes.
        // MaybeUninit permits an uninitialized result and C struct padding.
        let output =
            unsafe { std::slice::from_raw_parts_mut(data.cast::<MaybeUninit<u8>>(), len as usize) };
        // A setup edit can itself prevent rendering. The error listener
        // must still be able to read and consume that failure.
        if id == au::kAudioUnitProperty_LastRenderError {
            return write(output, unit.last_error.swap(0, Relaxed));
        }
        let setup = unit.setup.try_borrow().map_err(|_| BUSY)?;
        match id {
            au::kAudioUnitProperty_CocoaUI => {
                write(output, crate::cocoa::info(unit).ok_or(INVALID)?)
            }
            au::kAudioUnitProperty_ClassInfo => write(output, state::save(unit)?),
            au::kAudioUnitProperty_PresentPreset => {
                let name = unit.preset_name.try_borrow().map_err(|_| BUSY)?;
                // PresentPreset transfers a +1 string reference to the host.
                write(
                    output,
                    AUPreset {
                        presetNumber: -1,
                        presetName: CFRetained::into_raw(CFString::from_str(&name)).as_ptr(),
                    },
                )
            }
            au::kAudioUnitProperty_SampleRate => write(output, setup.rates[bus]),
            au::kAudioUnitProperty_ParameterList => {
                for (id, slot) in (0u32..).zip(output.as_chunks_mut::<{ size_of::<u32>() }>().0) {
                    write(slot, id)?;
                }
                Ok(())
            }
            au::kAudioUnitProperty_ParameterInfo => write(output, param_info(unit, elem as usize)),
            au::kAudioUnitProperty_ParameterValueStrings => {
                let menu = unit
                    .desc
                    .menu(elem as usize)
                    .ok_or(au::kAudioUnitErr_InvalidProperty)?;
                let labels: Vec<_> = menu.labels.iter().map(|s| CFString::from_str(s)).collect();
                // The array retains the strings. Transfer its +1 reference to the host.
                let array = CFArray::from_retained_objects(&labels);
                write(output, CFRetained::into_raw(array).as_ptr())
            }
            au::kAudioUnitProperty_ParameterStringFromValue => {
                // SAFETY: spec checked the query size and the host provides its inputs.
                unsafe { format_parameter(unit, output.as_mut_ptr().cast()) }
            }
            au::kAudioUnitProperty_ParameterValueFromString => {
                // SAFETY: spec checked the query size and the host provides its inputs.
                unsafe { parse_parameter(unit, output.as_mut_ptr().cast()) }
            }
            au::kAudioUnitProperty_StreamFormat => {
                write(output, stream(setup.rates[bus], unit.channels()))
            }
            au::kAudioUnitProperty_ElementCount => write(output, 1u32),
            au::kAudioUnitProperty_Latency => write(output, unit.latency_seconds(setup.rates[1])),
            au::kAudioUnitProperty_TailTime => {
                let rate = setup.rates[1];
                let samples = unit
                    .desc
                    .tail_at(rate)
                    .ok_or(au::kAudioUnitErr_InvalidProperty)?;
                write(output, f64::from(samples) / rate)
            }
            au::kAudioUnitProperty_SupportedNumChannels => {
                let n = unit.channels() as i16;
                write(
                    output,
                    AUChannelInfo {
                        inChannels: n,
                        outChannels: n,
                    },
                )
            }
            au::kAudioUnitProperty_MaximumFramesPerSlice => write(output, setup.max_frames),
            au::kAudioUnitProperty_BypassEffect => write(
                output,
                u32::from(unit.controls.current().bypass.load(Relaxed)),
            ),
            au::kAudioUnitProperty_InPlaceProcessing => write(output, 0u32),
            au::kAudioUnitProperty_ShouldAllocateBuffer => {
                write(output, u32::from(setup.allocate[bus]))
            }
            _ => Err(au::kAudioUnitErr_InvalidProperty),
        }
    })
}

fn supported_rate(rate: f64) -> Result<f64, i32> {
    if !(44_100.0..=192_000.0).contains(&rate) {
        return Err(au::kAudioUnitErr_FormatNotSupported);
    }
    Ok(rate)
}

fn stream_rate(unit: &Plugin, mut format: AudioStreamBasicDescription) -> Result<f64, i32> {
    // Mono has identical memory layout either way.
    if unit.desc.mono {
        format.mFormatFlags |= kAudioFormatFlagIsNonInterleaved;
    }
    if format != stream(format.mSampleRate, unit.channels()) {
        return Err(au::kAudioUnitErr_FormatNotSupported);
    }
    supported_rate(format.mSampleRate)
}

fn read_source(
    source: AudioUnitConnection,
    format: &mut AudioStreamBasicDescription,
    size: &mut u32,
) -> i32 {
    // SAFETY: MakeConnection requires a live source through disconnection.
    // The destination and size slots match the SDK StreamFormat property.
    unsafe {
        au::AudioUnitGetProperty(
            source.sourceAudioUnit,
            au::kAudioUnitProperty_StreamFormat,
            OUTPUT,
            source.sourceOutputNumber,
            NonNull::from(format).cast(),
            NonNull::from(size),
        )
    }
}

pub(super) fn source_rate(unit: &Plugin, source: AudioUnitConnection) -> Result<f64, i32> {
    connection_rate(unit, |format, size| read_source(source, format, size))
}

fn connection_rate(
    unit: &Plugin,
    read_format: impl FnOnce(&mut AudioStreamBasicDescription, &mut u32) -> i32,
) -> Result<f64, i32> {
    let mut format = stream(0.0, 0);
    let expected = size_of_val(&format) as u32;
    let mut size = expected;
    let status = read_format(&mut format, &mut size);
    if status != 0 {
        return Err(status);
    }
    if size != expected {
        return Err(INVALID);
    }
    stream_rate(unit, format)
}

fn connect(
    unit: &Plugin,
    source: AudioUnitConnection,
    read_format: impl FnOnce(&mut AudioStreamBasicDescription, &mut u32) -> i32,
) -> Status {
    if source.destInputNumber != 0 {
        return Err(au::kAudioUnitErr_InvalidElement);
    }
    if source.sourceAudioUnit.is_null() {
        unit.setup
            .try_borrow_mut()
            .map_err(|_| BUSY)?
            .set_source(Source::None);
        return Ok(());
    }

    // Validate the upstream format before borrowing setup for publication.
    let rate = connection_rate(unit, read_format)?;
    let mut setup = unit.setup.try_borrow_mut().map_err(|_| BUSY)?;
    let rate_changed = setup.rates[0] != rate;
    if rate_changed && unit.kernel.try_borrow().map_err(|_| BUSY)?.is_some() {
        return Err(au::kAudioUnitErr_Initialized);
    }
    setup.rates[0] = rate;
    setup.set_source(Source::Connection(source));
    drop(setup);
    if rate_changed {
        changed(unit, au::kAudioUnitProperty_StreamFormat, INPUT, 0);
        changed(unit, au::kAudioUnitProperty_SampleRate, INPUT, 0);
    }
    Ok(())
}

/// # Safety
/// Non-null data must describe the SDK property type for the advertised
/// size. `ClassInfo` must be a valid Core Foundation property list and a
/// non-null `PresentPreset` name must be a live CF object. The host keeps
/// connections and callback contexts live until replacement or close.
pub(super) unsafe extern "C" fn set(
    unit: &Plugin,
    id: u32,
    scope: u32,
    elem: u32,
    data: *const c_void,
    size: u32,
) -> i32 {
    guard(|| {
        let (len, writable) = spec(unit, id, scope, elem)?;
        if !writable {
            return Err(au::kAudioUnitErr_PropertyNotWritable);
        }
        if size != len || data.is_null() {
            return Err(INVALID);
        }
        let bus = scope.saturating_sub(1) as usize;
        match id {
            au::kAudioUnitProperty_ClassInfo => {
                let bypass = unit.controls.current().bypass.load(Relaxed);
                unit.update_setup(|| {
                    // SAFETY: ClassInfo contains one pointer to a live host property list.
                    unsafe {
                        let object = data.cast::<*const CFType>().read_unaligned();
                        state::load(unit, object.as_ref().ok_or(INVALID)?)
                    }
                })?;
                if bypass != unit.controls.current().bypass.load(Relaxed) {
                    changed(unit, au::kAudioUnitProperty_BypassEffect, GLOBAL, 0);
                }
                changed(unit, au::kAudioUnitProperty_PresentPreset, GLOBAL, 0);
            }
            au::kAudioUnitProperty_PresentPreset => {
                // SAFETY: spec validated the SDK layout. The host keeps a
                // non-null name alive during this call. Copy it before returning.
                let preset = unsafe { data.cast::<AUPreset>().read_unaligned() };
                if preset.presetNumber >= 0 {
                    // No factory presets. A negative number names a user preset.
                    return Err(INVALID);
                }
                // SAFETY: Check the borrowed object's type before reading its text.
                let name = unsafe { preset.presetName.cast::<CFType>().as_ref() }
                    .and_then(CFType::downcast_ref::<CFString>)
                    .ok_or(INVALID)?;
                *unit.preset_name.try_borrow_mut().map_err(|_| BUSY)? = name.to_string();
            }
            au::kAudioUnitProperty_BypassEffect => {
                // SAFETY: spec validated the UInt32 input size.
                let bypass = unsafe { data.cast::<u32>().read_unaligned() };
                if !unit.controls.set_bypass(bypass != 0)? {
                    return Ok(());
                }
            }
            au::kAudioUnitProperty_SetRenderCallback => {
                // SAFETY: spec validated the callback layout. The registration
                // contract keeps the callback and context alive during render.
                let cb = unsafe { data.cast::<Callback>().read_unaligned() };
                unit.setup
                    .try_borrow_mut()
                    .map_err(|_| BUSY)?
                    .set_source(Source::from(cb));
            }
            au::kAudioUnitProperty_MakeConnection => {
                // SAFETY: spec validated the SDK connection size. The host
                // retains the source until disconnection.
                let source = unsafe { data.cast::<AudioUnitConnection>().read_unaligned() };
                connect(unit, source, |format, size| {
                    read_source(source, format, size)
                })?;
            }
            _ if requires_uninitialized(id) => {
                let mut setup = unit.setup.try_borrow_mut().map_err(|_| BUSY)?;
                if unit.kernel.try_borrow().map_err(|_| BUSY)?.is_some() {
                    return Err(au::kAudioUnitErr_Initialized);
                }
                match id {
                    au::kAudioUnitProperty_SampleRate | au::kAudioUnitProperty_StreamFormat => {
                        let rate = if id == au::kAudioUnitProperty_StreamFormat {
                            // SAFETY: spec validated the full stream description size.
                            stream_rate(unit, unsafe {
                                data.cast::<AudioStreamBasicDescription>().read_unaligned()
                            })?
                        } else {
                            // SAFETY: spec validated the Float64 input size.
                            supported_rate(unsafe { data.cast::<f64>().read_unaligned() })?
                        };
                        let old = setup.rates[bus];
                        if rate == old {
                            return Ok(());
                        }
                        if scope == INPUT && matches!(setup.source(), Source::Connection(_)) {
                            return Err(au::kAudioUnitErr_FormatNotSupported);
                        }
                        let tail_changed = scope == OUTPUT
                            && unit.desc.tail_at(old).map(|n| f64::from(n) / old)
                                != unit.desc.tail_at(rate).map(|n| f64::from(n) / rate);
                        let latency_changed = scope == OUTPUT
                            && unit.latency_seconds(setup.rates[bus]) != unit.latency_seconds(rate);
                        setup.rates[bus] = rate;
                        drop(setup);
                        let related = if id == au::kAudioUnitProperty_StreamFormat {
                            au::kAudioUnitProperty_SampleRate
                        } else {
                            au::kAudioUnitProperty_StreamFormat
                        };
                        changed(unit, related, scope, elem);
                        if tail_changed {
                            changed(unit, au::kAudioUnitProperty_TailTime, GLOBAL, 0);
                        }
                        if latency_changed {
                            changed(unit, au::kAudioUnitProperty_Latency, GLOBAL, 0);
                        }
                    }
                    au::kAudioUnitProperty_MaximumFramesPerSlice => {
                        // SAFETY: spec validated the UInt32 input size.
                        let max = unsafe { data.cast::<u32>().read_unaligned() };
                        if !(1..=1_048_576).contains(&max) {
                            return Err(INVALID);
                        }
                        setup.max_frames = max;
                    }
                    au::kAudioUnitProperty_ShouldAllocateBuffer => {
                        // SAFETY: spec validated the UInt32 input size.
                        setup.allocate[bus] = unsafe { data.cast::<u32>().read_unaligned() } != 0;
                    }
                    _ => return Err(au::kAudioUnitErr_InvalidProperty),
                }
            }
            _ => return Err(au::kAudioUnitErr_InvalidProperty),
        }
        changed(unit, id, scope, elem);
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::stereo;

    #[test]
    fn named_values_are_available_only_for_indexed_controls() {
        let unit = crate::fixtures::setup_delay();
        let strings = au::kAudioUnitProperty_ParameterValueStrings;
        assert_eq!(
            spec(&unit, strings, GLOBAL, 0),
            Err(au::kAudioUnitErr_InvalidProperty)
        );
        assert_eq!(
            spec(&unit, strings, GLOBAL, 2),
            Ok((size_of::<*const CFArray<CFString>>() as u32, false))
        );
        assert_eq!(
            spec(&unit, strings, GLOBAL, 3),
            Err(au::kAudioUnitErr_InvalidParameter)
        );
        let activity = allocation_counter::measure(|| {
            for step in 0..4 {
                let x = unit.normalized_parameter(2, step as f32).unwrap();
                assert_eq!(unit.host_parameter(2, x), step as f32);
            }
        });
        assert_eq!(activity, allocation_counter::AllocationInfo::default());
    }

    fn present_name(unit: &Plugin) -> CFRetained<CFString> {
        let mut preset = AUPreset {
            presetNumber: 0,
            presetName: null(),
        };
        let mut size = size_of::<AUPreset>() as u32;
        // SAFETY: The destination is one writable SDK preset.
        let result = unsafe {
            get(
                unit,
                au::kAudioUnitProperty_PresentPreset,
                GLOBAL,
                0,
                (&raw mut preset).cast(),
                &mut size,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(preset.presetNumber, -1);
        let name = NonNull::new(preset.presetName.cast_mut()).expect("preset name");
        // SAFETY: PresentPreset transfers a +1 string reference to the host.
        unsafe { CFRetained::from_raw(name) }
    }

    fn rename(unit: &Plugin, number: i32, text: Option<&str>) -> i32 {
        let name = text.map(CFString::from_str);
        let preset = AUPreset {
            presetNumber: number,
            presetName: name.as_deref().map_or(null(), std::ptr::from_ref),
        };
        // SAFETY: The SDK preset and its optional string live through set.
        unsafe {
            set(
                unit,
                au::kAudioUnitProperty_PresentPreset,
                GLOBAL,
                0,
                (&raw const preset).cast(),
                size_of::<AUPreset>() as u32,
            )
        }
    }

    #[test]
    fn present_preset_and_class_info_share_the_user_name() -> Status {
        let unit = stereo();
        assert_eq!(
            spec(&unit, au::kAudioUnitProperty_PresentPreset, GLOBAL, 0)?,
            (size_of::<AUPreset>() as u32, true)
        );
        let original = present_name(&unit);
        let custom = "Café – Drums";
        assert_eq!(rename(&unit, -1, Some(custom)), 0);
        assert_eq!(original.to_string(), "rsDelay");
        assert_eq!(present_name(&unit).to_string(), custom);

        let saved = NonNull::new(state::save(&unit)?).expect("ClassInfo");
        // SAFETY: ClassInfo returns a retained property-list dictionary.
        let saved = unsafe { CFRetained::from_raw(saved) };
        let other = stereo();
        // SAFETY: The property list above has CFString keys and live CF values.
        unsafe { state::load(&other, &saved)? };
        assert_eq!(present_name(&other).to_string(), custom);
        Ok(())
    }

    #[test]
    fn rejected_preset_names_leave_the_current_name_intact() {
        let unit = stereo();
        assert_eq!(rename(&unit, 0, Some("Factory")), INVALID);
        assert_eq!(rename(&unit, -1, None), INVALID);
        let busy = unit.preset_name.borrow_mut();
        assert_eq!(rename(&unit, -1, Some("Busy")), BUSY);
        assert_eq!(state::save(&unit), Err(BUSY));
        drop(busy);
        assert_eq!(present_name(&unit).to_string(), "rsDelay");
    }

    fn source(output: u32) -> AudioUnitConnection {
        AudioUnitConnection {
            // Only the injected format query runs. No native render uses this handle.
            sourceAudioUnit: std::ptr::dangling_mut(),
            sourceOutputNumber: output,
            destInputNumber: 0,
        }
    }

    #[test]
    fn graph_connection_negotiates_before_initialization_and_preserves_live_rate() {
        let unit = stereo();
        unit.setup.borrow_mut().rates[1] = 48_000.0;
        let patch = |bus, rate| {
            connect(&unit, source(bus), |format, size| {
                assert!(unit.setup.try_borrow().is_ok());
                assert_eq!(*size as usize, size_of_val(format));
                *format = stream(rate, 2);
                0
            })
        };
        assert_eq!(patch(1, 48_000.0), Ok(()));
        assert_eq!(unit.setup.borrow().rates, [48_000.0; 2]);
        assert_eq!(
            unit.initialize_with(|_, c| {
                assert_eq!(c, source(1));
                Ok(44_100.)
            }),
            Err(au::kAudioUnitErr_FormatNotSupported)
        );
        assert!(unit.kernel.borrow().is_none());
        assert_eq!(unit.initialize_with(|_, _| Ok(48_000.)), Ok(()));

        assert_eq!(patch(2, 48_000.0), Ok(()));
        assert_eq!(patch(3, 96_000.0), Err(au::kAudioUnitErr_Initialized));
        assert!(matches!(unit.setup.borrow().source(), Source::Connection(c) if c == source(2)));
        let disconnect = AudioUnitConnection {
            sourceAudioUnit: std::ptr::null_mut(),
            ..source(2)
        };
        assert_eq!(
            connect(&unit, disconnect, |_, _| panic!("null source queried")),
            Ok(())
        );
        assert!(matches!(unit.setup.borrow().source(), Source::None));
        assert_eq!(unit.setup.borrow().rates, [48_000.0; 2]);
    }

    #[test]
    fn invalid_source_keeps_the_previous_graph_connection_and_input_format() {
        let unit = stereo();
        let connect_bus = |bus, format, status, short| {
            connect(&unit, source(bus), |output, size| {
                *output = format;
                if short {
                    *size -= 1;
                }
                status
            })
        };
        assert_eq!(connect_bus(1, stream(48_000.0, 2), 0, false), Ok(()));
        let valid = stream(96_000.0, 2);
        let unsupported = au::kAudioUnitErr_FormatNotSupported;
        let missing_bus = au::kAudioUnitErr_InvalidElement;
        for (format, status, short, expected) in [
            (valid, missing_bus, false, missing_bus),
            (valid, 0, true, INVALID),
            (stream(96_000.0, 1), 0, false, unsupported),
            (stream(22_050.0, 2), 0, false, unsupported),
        ] {
            assert_eq!(connect_bus(2, format, status, short), Err(expected));
            let setup = unit.setup.borrow();
            assert!(matches!(setup.source(), Source::Connection(c) if c == source(1)));
            assert_eq!(setup.rates, [48_000.0, 44_100.0]);
        }
    }
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;
    use crate::fixtures::stereo;
    use std::cell::Cell;

    #[test]
    fn setup_writability_tracks_initialization() -> Status {
        let unit = stereo();
        for initialized in [false, true, false] {
            if initialized {
                unit.initialize()?;
            } else {
                assert_eq!(crate::uninitialize(&unit), 0);
            }
            for (id, scope) in [
                (au::kAudioUnitProperty_SampleRate, OUTPUT),
                (au::kAudioUnitProperty_StreamFormat, INPUT),
                (au::kAudioUnitProperty_MaximumFramesPerSlice, GLOBAL),
                (au::kAudioUnitProperty_ShouldAllocateBuffer, OUTPUT),
                (au::kAudioUnitProperty_BypassEffect, GLOBAL),
            ] {
                let mut writable = MaybeUninit::uninit();
                assert_eq!(info(&unit, id, scope, 0, None, Some(&mut writable)), 0);
                assert_eq!(
                    // SAFETY: A successful property info call initializes writable.
                    unsafe { writable.assume_init() },
                    u8::from(!initialized || id == au::kAudioUnitProperty_BypassEffect)
                );
            }
        }
        Ok(())
    }

    #[test]
    fn listeners_can_read_indirect_rate_and_bypass_changes() -> Status {
        thread_local! {
            static UNIT: Plugin = stereo();
            static CALLS: Cell<usize> = const { Cell::new(0) };
        }
        extern "C" fn listener(_: *mut c_void, _: AudioUnit, id: u32, scope: u32, elem: u32) {
            UNIT.with(|unit| {
                let mut data = MaybeUninit::<AudioStreamBasicDescription>::uninit();
                let mut size = size_of_val(&data) as u32;
                // SAFETY: All observed properties fit the storage, and get accepts unaligned bytes.
                let code =
                    unsafe { get(unit, id, scope, elem, data.as_mut_ptr().cast(), &mut size) };
                if code == 0 {
                    CALLS.set(CALLS.get() + 1);
                }
            });
        }
        UNIT.with(|unit| {
            let rate = au::kAudioUnitProperty_SampleRate;
            let format = au::kAudioUnitProperty_StreamFormat;
            let bypass = au::kAudioUnitProperty_BypassEffect;
            for id in [rate, format, bypass] {
                assert_eq!(
                    // SAFETY: The callback has static lifetime and ignores its context.
                    unsafe { listen(unit, id, Some(listener), std::ptr::null_mut()) },
                    0
                );
            }
            let hz = 48_000f64;
            let stream = stream(hz, 2);
            let preset = NonNull::new(state::save(unit)?).unwrap();
            // SAFETY: ClassInfo transfers a retained property list to the host.
            let preset = unsafe { CFRetained::from_raw(preset) };
            let ptr = std::ptr::from_ref(&*preset);
            unit.controls.set_bypass(true)?;
            // SAFETY: These are the property-specific SDK values, live until set returns.
            unsafe {
                assert_eq!(set(unit, rate, OUTPUT, 0, (&raw const hz).cast(), 8), 0);
                assert_eq!(CALLS.take(), 2);
                for expected in [2, 0] {
                    assert_eq!(
                        set(
                            unit,
                            format,
                            INPUT,
                            0,
                            (&raw const stream).cast(),
                            size_of_val(&stream) as u32
                        ),
                        0
                    );
                    assert_eq!(CALLS.take(), expected);
                }
                for expected in [1, 0] {
                    assert_eq!(
                        set(
                            unit,
                            au::kAudioUnitProperty_ClassInfo,
                            GLOBAL,
                            0,
                            (&raw const ptr).cast(),
                            size_of_val(&ptr) as u32
                        ),
                        0
                    );
                    assert_eq!(CALLS.take(), expected);
                }
            }
            Ok(())
        })
    }
}
