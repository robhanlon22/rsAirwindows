//! Native `AUv2` dispatch. The host owns an opaque, stable pointer from Factory
//! to Close and serializes those lifecycle calls against every selector.
//! During use, selectors take only shared references. Concurrent parameter
//! changes are atomic. Processing state has one non-blocking mutable borrower.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]
#![cfg(target_os = "macos")]

mod cocoa;
mod kernel;
mod properties;
mod render;
mod schedule;
mod state;

use airwindows_dsp::Descriptor;
use atomic_refcell::AtomicRefCell;
use kernel::{Controls, Kernel};
use objc2_audio_toolbox::{self as au, AudioUnit};
#[doc(hidden)]
pub use objc2_audio_toolbox::{AudioComponentDescription, AudioComponentPlugInInterface};
use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

const TYPE: u32 = u32::from_be_bytes(*b"aufx");
const MANUFACTURER: u32 = u32::from_be_bytes(*b"rsAw");
const BUSY: i32 = au::kAudioUnitErr_CannotDoInCurrentContext;
type Status = Result<(), i32>;

// C's AudioComponentMethod is an erased function pointer. On macOS function
// and data pointers have the same representation. Return the address without
// ever invoking a typed callback via a variadic signature.
#[repr(C)]
struct Interface {
    open: extern "C" fn(&mut Plugin, AudioUnit) -> i32,
    close: extern "C" fn(Box<Plugin>) -> i32,
    lookup: extern "C" fn(i16) -> *const c_void,
    reserved: *mut c_void,
}

const _: () = assert!(
    size_of::<Interface>() == size_of::<AudioComponentPlugInInterface>(),
    "AU dispatch table must fit the SDK plug-in interface"
);

#[repr(C)]
struct Plugin {
    interface: Interface,
    instance: AudioUnit,
    subtype: u32,
    desc: &'static Descriptor,
    editor: Option<airwindows_panel::Factory>,
    controls: Arc<Controls>,
    feed: Option<Arc<airwindows_panel::Feed>>,
    preset_name: AtomicRefCell<String>,
    setup: AtomicRefCell<render::Setup>,
    kernel: AtomicRefCell<Option<Kernel>>,
    listeners: airwindows_au_core::Listeners,
    last_error: AtomicI32,
}

/// Export the Audio Unit factory for one effect in a standalone bundle.
#[macro_export]
macro_rules! export {
    ($descriptor:path $(, $editor:path)?) => {
        // SAFETY: This is the sole factory symbol named by the bundle manifest.
        // Core Audio supplies a live description for the duration of the call.
        #[unsafe(export_name = "rsAirwindowsFactory")]
        extern "C" fn rs_airwindows_factory(
            request: ::core::option::Option<&$crate::AudioComponentDescription>,
        ) -> *mut $crate::AudioComponentPlugInInterface {
            $crate::factory_with_editor(&$descriptor, request, None$(.or(Some($editor)))?)
        }
    };
}

#[doc(hidden)]
#[must_use = "the host must close the returned Audio Unit"]
pub fn factory(
    desc: &'static Descriptor,
    request: Option<&AudioComponentDescription>,
) -> *mut AudioComponentPlugInInterface {
    factory_with_editor(desc, request, None)
}

#[doc(hidden)]
pub fn factory_with_editor(
    desc: &'static Descriptor,
    request: Option<&AudioComponentDescription>,
    editor: Option<airwindows_panel::Factory>,
) -> *mut AudioComponentPlugInInterface {
    let Some(request) = request else {
        return null_mut();
    };
    let subtype = request.componentSubType;
    if request.componentType != TYPE
        || request.componentManufacturer != MANUFACTURER
        || desc.au_subtype() != subtype.to_be_bytes()
    {
        return null_mut();
    }
    // The interface is the first field of the repr(C) allocation. Core Audio
    // owns the returned instance until Close consumes it as a Box.
    let mut plugin = Plugin::new(desc, subtype);
    plugin.editor = editor;
    plugin.feed = airwindows_panel::Factory::stream(editor, desc);
    Box::into_raw(Box::new(plugin)).cast()
}

impl Plugin {
    fn new(desc: &'static Descriptor, subtype: u32) -> Self {
        Self {
            interface: Interface {
                open,
                close,
                lookup,
                reserved: null_mut(),
            },
            instance: null_mut(),
            subtype,
            desc,
            editor: None,
            controls: Arc::new(Controls::new(desc)),
            feed: None,
            preset_name: AtomicRefCell::new(desc.plugin_name()),
            setup: AtomicRefCell::new(render::Setup::default()),
            kernel: AtomicRefCell::new(None),
            listeners: airwindows_au_core::Listeners::default(),
            last_error: AtomicI32::new(0),
        }
    }
}

extern "C" fn open(unit: &mut Plugin, instance: AudioUnit) -> i32 {
    unit.instance = instance;
    0
}

extern "C" fn close(unit: Box<Plugin>) -> i32 {
    if unit.editor.is_some() {
        cocoa::detach(unit.instance);
    }
    0
}

extern "C" fn lookup(selector: i16) -> *const c_void {
    let Ok(selector) = u32::try_from(selector) else {
        return null();
    };
    match selector {
        au::kAudioUnitInitializeSelect => initialize as _,
        au::kAudioUnitUninitializeSelect => uninitialize as _,
        au::kAudioUnitResetSelect => reset as _,
        au::kAudioUnitGetParameterSelect => get_parameter as _,
        au::kAudioUnitSetParameterSelect => set_parameter as _,
        au::kAudioUnitScheduleParametersSelect => schedule::parameters as _,
        au::kAudioUnitGetPropertyInfoSelect => properties::info as _,
        au::kAudioUnitGetPropertySelect => properties::get as _,
        au::kAudioUnitSetPropertySelect => properties::set as _,
        au::kAudioUnitAddPropertyListenerSelect => properties::listen as _,
        au::kAudioUnitRemovePropertyListenerSelect => properties::remove as _,
        au::kAudioUnitRemovePropertyListenerWithUserDataSelect => properties::remove_exact as _,
        au::kAudioUnitAddRenderNotifySelect => render::add_notify as _,
        au::kAudioUnitRemoveRenderNotifySelect => render::remove_notify as _,
        au::kAudioUnitRenderSelect => render::render as _,
        au::kAudioUnitProcessSelect => render::process as _,
        _ => null(),
    }
}

fn catch_failure(task: impl FnOnce() -> Status) -> Status {
    catch_unwind(AssertUnwindSafe(task)).unwrap_or(Err(au::kAudioUnitErr_FailedInitialization))
}

fn guard(task: impl FnOnce() -> Status) -> i32 {
    catch_failure(task).err().unwrap_or(0)
}

impl Plugin {
    fn channels(&self) -> u32 {
        if self.desc.mono { 1 } else { 2 }
    }

    fn latency_seconds(&self, rate: f64) -> f64 {
        let samples = self.desc.configured_latency(rate, |i| {
            f32::from_bits(self.controls.current().params[i].load(Relaxed))
        });
        f64::from(samples) / rate
    }

    /// A preset can change the setup just like a direct parameter write.
    /// Release the setup and control borrows before calling host listeners.
    fn update_setup(&self, update: impl FnOnce() -> Status) -> Status {
        if self.desc.setup_parameter().is_none() {
            return update();
        }
        let rate = self.setup.try_borrow().map_err(|_| BUSY)?.rates[1];
        let previous = self.latency_seconds(rate);
        update()?;
        if previous != self.latency_seconds(rate) {
            properties::changed(
                self,
                au::kAudioUnitProperty_Latency,
                au::kAudioUnitScope_Global,
                0,
            );
        }
        Ok(())
    }

    fn initialize(&self) -> Status {
        self.initialize_with(properties::source_rate)
    }

    fn initialize_with(
        &self,
        source_rate: impl FnOnce(&Self, au::AudioUnitConnection) -> Result<f64, i32>,
    ) -> Status {
        let setup = self.setup.try_borrow().map_err(|_| BUSY)?;
        // The source can change format between MakeConnection and Initialize.
        // Hold only a shared borrow while querying it, so reentrant reads work
        // and the host cannot replace the connection during the query.
        if let airwindows_au_core::Source::Connection(source) = setup.source()
            && source_rate(self, source)? != setup.rates[0]
        {
            return Err(au::kAudioUnitErr_FormatNotSupported);
        }
        let mut kernel = self.kernel.try_borrow_mut().map_err(|_| BUSY)?;
        if setup.rates[0] != setup.rates[1] {
            return Err(au::kAudioUnitErr_FormatNotSupported);
        }
        if kernel.is_none() {
            self.controls.reset()?;
            *kernel = Some(Kernel::with_feed(
                self.feed.as_ref(),
                self.desc,
                setup.max_frames as usize,
                setup.rates[1],
                setup.allocate,
            ));
        }
        self.last_error.store(0, Relaxed);
        Ok(())
    }
}

extern "C" fn initialize(unit: &Plugin) -> i32 {
    guard(|| unit.initialize())
}

extern "C" fn uninitialize(unit: &Plugin) -> i32 {
    guard(|| {
        *unit.kernel.try_borrow_mut().map_err(|_| BUSY)? = None;
        Ok(())
    })
}

extern "C" fn reset(unit: &Plugin, scope: u32, elem: u32) -> i32 {
    guard(|| {
        if elem != 0 {
            return Err(au::kAudioUnitErr_InvalidElement);
        }
        if scope > au::kAudioUnitScope_Output {
            return Err(au::kAudioUnitErr_InvalidScope);
        }
        let mut state = unit.kernel.try_borrow_mut().map_err(|_| BUSY)?;
        unit.controls.reset()?;
        if let Some(kernel) = state.as_mut() {
            kernel.reset();
        }
        unit.last_error.store(0, Relaxed);
        Ok(())
    })
}

impl Plugin {
    // AU menus use whole-number indices. Continuous values stay normalized
    // so Float32 automation reaches the kernel without a second rounding.
    fn host_parameter(&self, index: usize, value: f32) -> f32 {
        self.desc
            .menu(index)
            .map_or(value, |menu| menu.index(value) as f32)
    }

    fn normalized_parameter(&self, index: usize, value: f32) -> Option<f32> {
        if !value.is_finite() {
            return None;
        }
        if self.desc.menu(index).is_some() {
            return self.desc.params[index]
                .normalize_host_value(f64::from(value.round()))
                .map(|x| x as f32);
        }
        Some(value.clamp(0.0, 1.0))
    }
}

extern "C" fn get_parameter(
    unit: &Plugin,
    id: u32,
    scope: u32,
    elem: u32,
    out: Option<&mut std::mem::MaybeUninit<f32>>,
) -> i32 {
    let Some(value) = unit.controls.current().params.get(id as usize) else {
        return au::kAudioUnitErr_InvalidParameter;
    };
    let Some(out) = out else {
        return au::kAudioUnitErr_InvalidParameter;
    };
    if scope != 0 || elem != 0 {
        return au::kAudioUnitErr_InvalidParameter;
    }
    out.write(unit.host_parameter(id as usize, f32::from_bits(value.load(Relaxed))));
    0
}

extern "C" fn set_parameter(
    unit: &Plugin,
    id: u32,
    scope: u32,
    elem: u32,
    value: f32,
    offset: u32,
) -> i32 {
    if id as usize >= unit.desc.params.len() {
        return au::kAudioUnitErr_InvalidParameter;
    };
    if scope != 0 || elem != 0 {
        return au::kAudioUnitErr_InvalidParameter;
    }
    let Some(value) = unit.normalized_parameter(id as usize, value) else {
        return au::kAudioUnitErr_InvalidParameterValue;
    };
    if unit.desc.setup_parameter() == Some(id as usize) {
        if offset > 0 {
            return au::kAudioUnitErr_InvalidParameterValue;
        }
        return guard(|| unit.update_setup(|| unit.controls.queue(id, 0, value)));
    }
    if offset > 0 {
        return guard(|| {
            let setup = unit.setup.try_borrow().map_err(|_| BUSY)?;
            if offset >= unit.controls.schedule_limit(setup.max_frames) {
                return Err(au::kAudioUnitErr_InvalidParameterValue);
            }
            unit.controls.queue(id, offset, value)
        });
    }
    guard(|| unit.controls.queue(id, 0, value))
}

#[cfg(test)]
mod fixtures;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{setup_delay, stereo};
    use objc2_audio_toolbox::{AudioUnitParameterValueFromString, AudioUnitRenderActionFlags};
    use objc2_core_audio_types::{AudioBufferList, AudioTimeStamp};
    use objc2_core_foundation::{CFNumber, CFRetained};
    use std::cell::Cell;
    use std::mem::MaybeUninit;
    use std::ptr::NonNull;

    #[test]
    fn setup_and_preset_changes_notify_after_publishing_new_latency() {
        thread_local! {
            static UNIT: Plugin = setup_delay();
            static OBSERVED: Cell<Option<f64>> = const { Cell::new(None) };
        }
        extern "C" fn observe(_: *mut c_void, _: AudioUnit, id: u32, scope: u32, elem: u32) {
            UNIT.with(|unit| {
                let mut latency = 0.0f64;
                // SAFETY: This listener only receives Latency, a single Float64.
                let status = unsafe {
                    properties::get(unit, id, scope, elem, (&raw mut latency).cast(), &mut 8)
                };
                OBSERVED.set((status == 0).then_some(latency));
            });
        }
        UNIT.with(|unit| {
            let preset = NonNull::new(state::save(unit).expect("save ClassInfo"))
                .expect("ClassInfo dictionary");
            // SAFETY: ClassInfo transfers a +1 reference to the host.
            let preset = unsafe { CFRetained::from_raw(preset) };
            // SAFETY: The callback has static lifetime and ignores its context.
            let status = unsafe {
                properties::listen(
                    unit,
                    au::kAudioUnitProperty_Latency,
                    Some(observe),
                    null_mut(),
                )
            };
            assert_eq!(status, 0);
            assert_eq!(
                set_parameter(unit, 2, 0, 0, 3.0, 1),
                au::kAudioUnitErr_InvalidParameterValue
            );
            assert_eq!(OBSERVED.take(), None);
            assert_eq!(set_parameter(unit, 2, 0, 0, 3.0, 0), 0);
            assert_eq!(OBSERVED.take(), Some(84.0 / 44_100.0));
            // A fractional index rounds to the same choice without notifying twice.
            assert_eq!(set_parameter(unit, 2, 0, 0, 2.999, 0), 0);
            assert_eq!(OBSERVED.take(), None);

            let ptr = std::ptr::from_ref(&*preset);
            // SAFETY: ClassInfo reads one pointer to the retained property list.
            let status = unsafe {
                properties::set(
                    unit,
                    au::kAudioUnitProperty_ClassInfo,
                    0,
                    0,
                    (&raw const ptr).cast(),
                    size_of_val(&ptr) as u32,
                )
            };
            assert_eq!(status, 0);
            assert_eq!(OBSERVED.take(), Some(80.0 / 44_100.0));
        });
    }

    #[test]
    fn live_setup_changes_realign_bypass_without_a_host_reset() -> Status {
        let unit = setup_delay();
        unit.initialize()?;
        unit.controls.current().bypass.store(true, Relaxed);
        let mut state = unit.kernel.borrow_mut();
        let kernel = state.as_mut().expect("initialized kernel");
        for (step, delay) in [(2, 80), (3, 84), (1, 64), (0, 0), (2, 80)] {
            assert_eq!(set_parameter(&unit, 2, 0, 0, step as f32, 0), 0);
            kernel.audio[0][..85].fill(0.5);
            kernel.process(&unit.controls, 44_100.0, 85)?;
            assert!(kernel.output[0][..delay].iter().all(|&x| x == 0.0));
            assert!(kernel.output[0][delay..85].iter().all(|&x| x == 0.5));
        }
        Ok(())
    }

    #[test]
    fn factory_rejects_missing_or_foreign_descriptions() {
        let effect = stereo().desc;
        assert!(factory(effect, None).is_null());
        let mut desc = AudioComponentDescription {
            componentType: TYPE,
            componentSubType: 0,
            componentManufacturer: MANUFACTURER,
            componentFlags: 0,
            componentFlagsMask: 0,
        };
        assert!(factory(effect, Some(&desc)).is_null());
        desc.componentSubType = setup_delay().subtype;
        assert!(factory(effect, Some(&desc)).is_null());
        desc.componentSubType = stereo().subtype;
        desc.componentManufacturer = 0;
        assert!(factory(effect, Some(&desc)).is_null());
        assert!(lookup(-1).is_null());
    }

    #[test]
    fn short_property_read_preserves_the_destination_and_last_error() {
        let unit = stereo();
        unit.last_error.store(BUSY, Relaxed);
        let read = |bytes: &mut [u8]| {
            let mut size = bytes.len() as u32;
            // SAFETY: This output-only property receives exactly the
            // writable capacity of the destination slice.
            unsafe {
                properties::get(
                    &unit,
                    au::kAudioUnitProperty_LastRenderError,
                    0,
                    0,
                    bytes.as_mut_ptr().cast(),
                    &mut size,
                )
            }
        };
        let mut bytes = [0xa5; 3];
        assert_eq!(read(&mut bytes), au::kAudioUnitErr_InvalidPropertyValue);
        assert_eq!(bytes, [0xa5; 3]);
        assert_eq!(unit.last_error.load(Relaxed), BUSY);
        // The listener can read the error even during the conflicting edit.
        let _edit = unit.setup.borrow_mut();
        let mut bytes = [0; 4];
        for expected in [BUSY, 0] {
            assert_eq!(read(&mut bytes), 0);
            assert_eq!(i32::from_ne_bytes(bytes), expected);
        }
    }

    #[test]
    fn impossible_offsets_do_not_poison_the_next_render() {
        let unit = stereo();
        unit.setup.borrow_mut().max_frames = 8;
        unit.initialize()
            .expect("the test unit supports the initial format");
        assert_eq!(set_parameter(&unit, 0, 0, 0, 0.25, 7), 0);
        assert_eq!(
            set_parameter(&unit, 0, 0, 0, 0.75, 8),
            au::kAudioUnitErr_InvalidParameterValue
        );
        unit.kernel
            .borrow_mut()
            .as_mut()
            .expect("initialize installs a kernel")
            .process(&unit.controls, 44_100.0, 8)
            .expect("valid automation should survive a rejected offset");
        assert_eq!(
            f32::from_bits(unit.controls.current().params[0].load(Relaxed)),
            0.25
        );
    }

    #[test]
    fn frame_zero_honors_the_last_write_across_both_parameter_apis() -> Status {
        let unit = stereo();
        unit.initialize()?;
        let mut state = unit.kernel.borrow_mut();
        let kernel = state.as_mut().expect("initialized");
        let value = || f32::from_bits(unit.controls.current().params[0].load(Relaxed));
        {
            let _scope = unit.controls.render_scope(8)?;
            unit.controls.schedule(std::iter::once((0, 0, 0.25)))?;
            assert_eq!(set_parameter(&unit, 0, 0, 0, 0.75, 0), 0);
            assert_eq!(value(), 0.75);
            kernel.process(&unit.controls, 44_100.0, 8)?;
            assert_eq!(value(), 0.75);
        }
        {
            let _scope = unit.controls.render_scope(8)?;
            assert_eq!(set_parameter(&unit, 0, 0, 0, 0.5, 0), 0);
            unit.controls.schedule(std::iter::once((0, 0, 0.25)))?;
            kernel.process(&unit.controls, 44_100.0, 8)?;
            assert_eq!(value(), 0.25);
        }
        Ok(())
    }

    #[test]
    fn direct_offsets_must_fit_the_current_short_block() -> Status {
        let unit = stereo();
        unit.initialize()?;
        let _scope = unit.controls.render_scope(4)?;
        assert_eq!(set_parameter(&unit, 0, 0, 0, 0.25, 3), 0);
        assert_eq!(
            set_parameter(&unit, 0, 0, 0, 0.75, 4),
            au::kAudioUnitErr_InvalidParameterValue
        );
        unit.kernel
            .borrow_mut()
            .as_mut()
            .expect("initialized")
            .process(&unit.controls, 44_100.0, 4)?;
        assert_eq!(
            f32::from_bits(unit.controls.current().params[0].load(Relaxed)),
            0.25
        );
        Ok(())
    }

    #[test]
    fn parameter_text_rejects_non_string_cf_objects() {
        let unit = stereo();
        let number = CFNumber::new_i32(123);
        let mut query = AudioUnitParameterValueFromString {
            inParamID: 0,
            inString: NonNull::from(&*number).cast(),
            outValue: -1.0,
        };
        let mut size = size_of_val(&query) as u32;
        // SAFETY: The initialized query references a live CFNumber whose
        // dynamic type the selector must check before interpreting it.
        let status = unsafe {
            properties::get(
                &unit,
                au::kAudioUnitProperty_ParameterValueFromString,
                0,
                0,
                (&raw mut query).cast(),
                &mut size,
            )
        };
        assert_eq!(status, au::kAudioUnitErr_InvalidPropertyValue);
        assert_eq!(query.outValue, -1.0);
    }

    #[test]
    fn post_render_observer_can_consume_the_current_error_once() {
        thread_local! {
            static UNIT: Plugin = stereo();
            static OBSERVED: Cell<i32> = const { Cell::new(0) };
        }
        extern "C" fn observe(
            _: *mut c_void,
            _: *mut AudioUnitRenderActionFlags,
            _: *const AudioTimeStamp,
            _: u32,
            _: u32,
            _: *mut AudioBufferList,
        ) -> i32 {
            UNIT.with(|unit| {
                let mut error = 0i32;
                // SAFETY: LastRenderError writes one OSStatus into error.
                let status = unsafe {
                    properties::get(
                        unit,
                        au::kAudioUnitProperty_LastRenderError,
                        0,
                        0,
                        (&raw mut error).cast(),
                        &mut 4,
                    )
                };
                OBSERVED.set(error);
                status
            })
        }
        UNIT.with(|unit| {
            unit.initialize()
                .expect("the test unit supports the initial format");
            // SAFETY: The observer has static lifetime and ignores its context.
            let status = unsafe { render::add_notify(unit, Some(observe), null_mut()) };
            assert_eq!(status, 0);
            // No input source. Rendering fails before reading the buffer list.
            let mut time = MaybeUninit::<AudioTimeStamp>::zeroed();
            let mut data = MaybeUninit::<AudioBufferList>::zeroed();
            // SAFETY: Both structs are zero initialized, with no buffers
            // declared. The observer only reads the error property.
            let error = unsafe {
                render::render(
                    unit,
                    None,
                    Some(NonNull::from(&mut time).cast()),
                    0,
                    1,
                    Some(NonNull::from(&mut data).cast()),
                )
            };
            assert_eq!(error, au::kAudioUnitErr_NoConnection);
            assert_eq!(OBSERVED.get(), error);
            assert_eq!(unit.last_error.load(Relaxed), 0);
            // SAFETY: No pointers are supplied. An invalid bus fails first.
            let status = unsafe { render::render(unit, None, None, 1, 1, None) };
            assert_eq!(status, au::kAudioUnitErr_InvalidElement);
            assert_eq!(
                unit.last_error.load(Relaxed),
                au::kAudioUnitErr_InvalidElement
            );
        });
    }
}
