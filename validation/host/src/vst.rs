//! A tiny VST3 host. Run after `cargo xtask package vst3` from the workspace root.
//! Exercise each packaged binary including class isolation, interop,
//! both sample formats, setup-only latency changes, and sample-offset bypass.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

mod setup;
#[cfg(feature = "editor-checks")]
pub(crate) use setup::editor::check_view;
mod stream;
use std::cell::Cell;
pub use stream::Vst3;

use std::error::Error;
use std::ffi::{CStr, c_char};
use std::mem::MaybeUninit;
use std::path::Path;
use std::ptr::null_mut;

use airwindows_catalog::CATALOG;
use airwindows_dsp::{Descriptor, Metadata};
use airwindows_host_kit::Module;
use vst3::Steinberg::Vst::{
    AudioBusBuffers, AudioBusBuffers__type0, BusDirections_, IAudioProcessor, IAudioProcessorTrait,
    IComponent, IComponentTrait, IEditController, IEditControllerTrait, IParamValueQueue,
    IParamValueQueueTrait, IParameterChanges, IParameterChangesTrait, MediaTypes_,
    ParameterInfo_::ParameterFlags_::{kCanAutomate, kIsList},
    ProcessData, ProcessModes_, ProcessSetup, SymbolicSampleSizes_, kInfiniteTail,
};
use vst3::Steinberg::{
    IPluginBaseTrait, IPluginFactory, IPluginFactory2, IPluginFactory2Trait, IPluginFactoryTrait,
    TUID, int32, kInvalidArgument, kNotImplemented, kResultFalse, kResultOk, tresult,
};
use vst3::{Class, ComPtr, ComWrapper, Interface};

// An odd-sized block with two non-aligned transitions exercises three
// automation segments in both supported host buffer layouts.
const N: usize = 257;
const ON: usize = 53;
const OFF: usize = 221;

use crate::SampleFormat as Format;

impl Format {
    fn sample_size(self) -> i32 {
        match self {
            Self::Single => SymbolicSampleSizes_::kSample32 as int32,
            Self::Double => SymbolicSampleSizes_::kSample64 as int32,
        }
    }
}

struct Queue {
    id: u32,
    points: Vec<(usize, Cell<f64>)>,
}

impl Class for Queue {
    type Interfaces = (IParamValueQueue,);
}
impl IParamValueQueueTrait for Queue {
    unsafe fn getParameterId(&self) -> u32 {
        self.id
    }
    unsafe fn getPointCount(&self) -> i32 {
        self.points.len() as i32
    }
    unsafe fn getPoint(&self, i: i32, offset: *mut i32, value: *mut f64) -> tresult {
        if offset.is_null() || value.is_null() {
            return kInvalidArgument;
        }
        let Some((at, v)) = self.points.get(i as usize) else {
            return kInvalidArgument;
        };
        // SAFETY: The processor supplies writable offset and value slots.
        unsafe {
            offset.write(*at as i32);
            value.write(v.get());
        }
        kResultOk
    }
    unsafe fn addPoint(&self, _: i32, _: f64, _: *mut i32) -> tresult {
        kNotImplemented
    }
}

struct Automation(Vec<ComPtr<IParamValueQueue>>);
impl Class for Automation {
    type Interfaces = (IParameterChanges,);
}
impl IParameterChangesTrait for Automation {
    unsafe fn getParameterCount(&self) -> i32 {
        self.0.len() as i32
    }
    unsafe fn getParameterData(&self, i: i32) -> *mut IParamValueQueue {
        self.0.get(i as usize).map_or(null_mut(), ComPtr::as_ptr)
    }
    unsafe fn addParameterData(&self, _: *const u32, _: *mut i32) -> *mut IParamValueQueue {
        null_mut()
    }
}

fn create<T: Interface>(factory: &ComPtr<IPluginFactory>, id: &TUID) -> ComPtr<T> {
    let mut obj = null_mut();
    // SAFETY: The factory and both 16-byte IDs are live. The interface
    // requested by IID determines T. Success transfers one owned reference.
    unsafe {
        assert_eq!(
            factory.createInstance(id.as_ptr(), T::IID.as_ptr().cast(), &raw mut obj),
            kResultOk
        );
        ComPtr::from_raw(obj.cast::<T>()).expect("factory returned success with a null interface")
    }
}

fn changes(id: usize, points: Vec<(usize, f64)>) -> ComPtr<IParameterChanges> {
    let queue = ComWrapper::new(Queue {
        id: id as u32,
        points: points
            .into_iter()
            .map(|(frame, value)| (frame, Cell::new(value)))
            .collect(),
    })
    .to_com_ptr()
    .expect("test queue implements IParamValueQueue");
    ComWrapper::new(Automation(vec![queue]))
        .to_com_ptr()
        .expect("test automation implements IParameterChanges")
}

fn render(
    component: &ComPtr<IComponent>,
    desc: &Descriptor,
    rate: f64,
    format: Format,
    setting: Option<(usize, f64)>,
) {
    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    if let Some((index, value)) = setting {
        params[index] = value as f32;
    }
    let latency = desc.configured_latency(rate, |i| params[i]);
    let processor = component
        .cast::<IAudioProcessor>()
        .expect("effect must implement IAudioProcessor");
    let mut setup = ProcessSetup {
        processMode: ProcessModes_::kOffline as int32,
        symbolicSampleSize: format.sample_size(),
        maxSamplesPerBlock: N as i32,
        sampleRate: rate,
    };
    // SAFETY: The component, setup and processor are live. The flush
    // has no audio buses and its automation queue outlives the call.
    unsafe {
        assert_eq!(processor.setupProcessing(&raw mut setup), kResultOk);
        for direction in [BusDirections_::kInput, BusDirections_::kOutput] {
            assert_eq!(
                component.activateBus(MediaTypes_::kAudio as int32, direction as int32, 0, 1),
                kResultOk
            );
        }
        if let Some((index, value)) = setting {
            let quality = changes(index, vec![(0, value)]);
            let mut flush = ProcessData {
                numSamples: 0,
                numInputs: 0,
                numOutputs: 0,
                inputs: null_mut(),
                outputs: null_mut(),
                inputParameterChanges: quality.as_ptr(),
                processMode: setup.processMode,
                symbolicSampleSize: setup.symbolicSampleSize,
                outputParameterChanges: null_mut(),
                inputEvents: null_mut(),
                outputEvents: null_mut(),
                processContext: null_mut(),
            };
            assert_eq!(processor.process(&raw mut flush), kResultOk);

            // While inactive, real audio must fail without consuming the
            // new setup point. The parameter-only flush above is valid.
            let rejected = changes(index, vec![(0, if latency == 0 { 1. } else { 0. })]);
            assert_eq!(
                process_block(&processor, format, Some(&rejected), [0.; N], [0.; N]),
                Err(kResultFalse)
            );
        }
        assert_eq!(processor.getLatencySamples(), latency, "{setting:?}");
        assert_eq!(component.setActive(1), kResultOk);
        assert_eq!(processor.setProcessing(1), kResultOk);

        // A new setup requires deactivation. Exercise the signed binary,
        // then check that it still renders with the original setup.
        setup.sampleRate = if rate == 44_100. { 192_000. } else { 44_100. };
        setup.maxSamplesPerBlock = 1;
        assert_eq!(processor.setupProcessing(&raw mut setup), kResultFalse);
    }

    if desc.name == "Meltdown" {
        crate::check_meltdown(|[l, r], edits| {
            let wet = changes(0, edits.into());
            process_block(&processor, format, Some(&wet), l, r).expect("Meltdown automation")
        });
        // SAFETY: The active processor stays live through stop and restart.
        // The final event restored the default control before this reset.
        unsafe {
            assert_eq!(processor.setProcessing(0), kResultOk);
            assert_eq!(processor.setProcessing(1), kResultOk);
        }
    }
    compare(&processor, desc, rate, format, &params, latency as usize);

    // SAFETY: The processor is still active and owned by this component.
    unsafe {
        assert_eq!(processor.getLatencySamples(), latency, "{setting:?}");
        assert_eq!(
            processor.getTailSamples(),
            desc.tail_at(rate).unwrap_or(kInfiniteTail),
            "{} tail at {rate} Hz",
            desc.name
        );
        assert_eq!(processor.setProcessing(0), kResultOk);
        assert_eq!(processor.setupProcessing(&raw mut setup), kResultFalse);
        assert_eq!(component.setActive(0), kResultOk);
    }
}

// Use fresh double-precision input at each absolute position. A float-only
// source would conceal precision loss in the bypass delay.
fn signal(i: usize) -> [f64; 2] {
    [
        (i as f64 * 0.036).sin() * 0.5,
        (i as f64 * 0.091).cos() * 0.25,
    ]
}

fn compare(
    processor: &ComPtr<IAudioProcessor>,
    desc: &Descriptor,
    rate: f64,
    format: Format,
    params: &[f32],
    latency: usize,
) {
    let mut reference = (desc.create)();
    let bypass = changes(
        desc.params.len(),
        vec![(ON - 1, f64::NAN), (ON, 0.), (ON, 1.0), (OFF, 0.0)],
    );
    let resume = (latency > 0).then(|| changes(desc.params.len(), vec![(0, 1.0), (OFF, 0.0)]));
    // Prime long dry delays across ordinary host blocks. The previous
    // single-block check compared only zeros when latency exceeded OFF.
    let lead = latency.next_multiple_of(N);
    for start in (0..=lead).step_by(N) {
        let source: [[f64; 2]; N] = std::array::from_fn(|i| signal(start + i));
        let mut left = source.map(|[l, _]| l);
        let mut right = source.map(|[_, r]| r);
        let (changes, dry) = if start == 0 {
            (Some(&bypass), ON..OFF)
        } else if start == lead {
            // A bypass at offset zero needs the preceding block even
            // when the delay is only one sample long.
            (resume.as_ref(), 0..OFF)
        } else {
            (None, 0..0)
        };
        let [l, r] =
            process_block(processor, format, changes, left, right).expect("active processor");
        // Bypass selects dry samples without splitting the wet ramp.
        match format {
            Format::Double => reference.process(rate, params, &mut left, &mut right),
            Format::Single => reference.process_f32(rate, params, &mut left, &mut right),
        }
        for i in 0..N {
            let expected = if dry.contains(&i) {
                (start + i).checked_sub(latency).map_or([0.0; 2], signal)
            } else {
                [left[i], right[i]]
            };
            assert!(
                l[i].is_finite() && r[i].is_finite(),
                "{} at {rate}",
                desc.plugin_name()
            );
            assert_eq!(
                [l[i], r[i]],
                expected.map(|s| format.host_sample(s)),
                "{} at {rate} Hz {format:?} {params:?} frame {}",
                desc.plugin_name(),
                start + i
            );
        }
    }
}

// The single-precision call uses separate input and output. The double
// call exercises the in-place host layout.
fn process_block(
    processor: &ComPtr<IAudioProcessor>,
    format: Format,
    changes: Option<&ComPtr<IParameterChanges>>,
    mut left: [f64; N],
    mut right: [f64; N],
) -> Result<[[f64; N]; 2], tresult> {
    let mut in_l = left.map(|x| x as f32);
    let mut in_r = right.map(|x| x as f32);
    let mut out_l = [f32::NAN; N];
    let mut out_r = [f32::NAN; N];
    let mut ins = [in_l.as_mut_ptr(), in_r.as_mut_ptr()];
    let mut outs = [out_l.as_mut_ptr(), out_r.as_mut_ptr()];
    let mut shared = [left.as_mut_ptr(), right.as_mut_ptr()];
    let mut bus = |ptr: *mut *mut f32| AudioBusBuffers {
        numChannels: 2,
        silenceFlags: 0,
        __field0: if format == Format::Double {
            AudioBusBuffers__type0 {
                channelBuffers64: shared.as_mut_ptr(),
            }
        } else {
            AudioBusBuffers__type0 {
                channelBuffers32: ptr,
            }
        },
    };
    let mut input = bus(ins.as_mut_ptr());
    let mut output = bus(outs.as_mut_ptr());
    let mut data = ProcessData {
        processMode: ProcessModes_::kOffline as int32,
        symbolicSampleSize: format.sample_size(),
        numSamples: N as i32,
        numInputs: 1,
        numOutputs: 1,
        inputs: &raw mut input,
        outputs: &raw mut output,
        inputParameterChanges: changes.map_or(null_mut(), ComPtr::as_ptr),
        outputParameterChanges: null_mut(),
        inputEvents: null_mut(),
        outputEvents: null_mut(),
        processContext: null_mut(),
    };
    // SAFETY: The live processor borrows the queue and both N-frame
    // channels only until this call returns.
    let result = unsafe { processor.process(&raw mut data) };
    if result != kResultOk {
        return Err(result);
    }
    Ok(match format {
        Format::Single => [out_l.map(f64::from), out_r.map(f64::from)],
        Format::Double => [left, right],
    })
}

fn class_ids(desc: &Metadata) -> [TUID; 2] {
    [b"rsAWproc", b"rsAWctrl"].map(|role| {
        let mut bytes = [0; 16];
        bytes[..8].copy_from_slice(role);
        bytes[8..].copy_from_slice(&desc.key);
        if cfg!(windows) {
            bytes[..4].reverse();
            bytes[4..6].reverse();
            bytes[6..8].reverse();
        }
        bytes.map(|b| b as _)
    })
}

fn check_text<const N: usize>(field: [c_char; N], expected: &str) {
    let bytes = field.map(|c| c.to_ne_bytes()[0]);
    let text = CStr::from_bytes_until_nul(&bytes).expect("VST3 text must be NUL-terminated");
    assert_eq!(text.to_str().expect("invalid VST3 text"), expected);
}

fn check_classes(factory: &ComPtr<IPluginFactory>, desc: &Descriptor) {
    const VENDOR: &str = "rsAirwindows";
    let name = format!("rs{}", desc.name);
    let factory2 = factory
        .cast::<IPluginFactory2>()
        .expect("missing IPluginFactory2");
    // SAFETY: Both factory interfaces are live. The host owns all output
    // slots and reads each record only after a successful call.
    unsafe {
        let mut vendor = MaybeUninit::uninit();
        assert_eq!(factory.getFactoryInfo(vendor.as_mut_ptr()), kResultOk);
        check_text(vendor.assume_init().vendor, VENDOR);
        assert_eq!(factory.countClasses(), 2, "{name}");
        let mut info = MaybeUninit::uninit();
        let mut details = MaybeUninit::uninit();
        for (i, id) in class_ids(desc).into_iter().enumerate() {
            assert_eq!(factory.getClassInfo(i as i32, info.as_mut_ptr()), kResultOk);
            let info = info.assume_init_ref();
            assert_eq!(info.cid, id, "{name} class {i}");
            check_text(info.name, &name);
            assert_eq!(
                factory2.getClassInfo2(i as i32, details.as_mut_ptr()),
                kResultOk
            );
            let details = details.assume_init_ref();
            assert_eq!(details.cid, id, "{name} class {i}");
            check_text(details.name, &name);
            check_text(details.vendor, VENDOR);
            check_text(details.version, env!("CARGO_PKG_VERSION_MAJOR"));
        }
        assert_ne!(factory.getClassInfo(2, info.as_mut_ptr()), kResultOk);
        assert_ne!(factory2.getClassInfo2(2, details.as_mut_ptr()), kResultOk);

        // Also probe creation directly. A factory could list just one pair
        // but still accept another effect's IDs from a saved session.
        for sibling in CATALOG.iter().filter(|d| d.name != desc.name) {
            let iids = [IComponent::IID, IEditController::IID];
            for (id, iid) in class_ids(sibling).into_iter().zip(iids) {
                let mut obj = null_mut();
                let result = factory.createInstance(id.as_ptr(), iid.as_ptr().cast(), &raw mut obj);
                assert!(
                    result != kResultOk && obj.is_null(),
                    "{name} accepted a class from {}",
                    sibling.plugin_name()
                );
            }
        }
    }
}

fn host_string(text: &[u16]) -> String {
    let n = text
        .iter()
        .position(|&c| c == 0)
        .expect("VST3 text must be NUL-terminated");
    String::from_utf16(&text[..n]).expect("VST3 text must be UTF-16")
}

fn check(factory: &ComPtr<IPluginFactory>, desc: &Descriptor, rates: &[u32]) {
    check_classes(factory, desc);
    if let Some(index) = desc.setup_parameter() {
        setup::check(factory, desc, index);
    }
    let [processor_id, controller_id] = class_ids(desc);
    let component = create::<IComponent>(factory, &processor_id);
    let controller;
    // SAFETY: All COM objects are live until this function returns. Output
    // storage is valid for each call and read only on success.
    unsafe {
        assert_eq!(component.initialize(null_mut()), kResultOk);
        let mut id = [0; 16];
        assert_eq!(component.getControllerClassId(&raw mut id), kResultOk);
        assert_eq!(id, controller_id, "{}", desc.plugin_name());
        controller = create::<IEditController>(factory, &id);
        assert_eq!(controller.initialize(null_mut()), kResultOk);
        assert_eq!(
            controller.getParameterCount() as usize,
            desc.params.len() + 1
        );
        for (j, param) in desc.params.iter().enumerate() {
            let id = j as u32;
            let raw = f64::from(param.default);
            let value = desc
                .menu_index(j, raw)
                .map_or(raw, |choice| choice as f64 / desc.menu_steps(j) as f64);
            assert_eq!(controller.getParamNormalized(id), value);
            let mut info = MaybeUninit::uninit();
            assert_eq!(
                controller.getParameterInfo(j as i32, info.as_mut_ptr()),
                kResultOk
            );
            let info = info.assume_init();
            assert_eq!(host_string(&info.title), param.name);
            assert_eq!(host_string(&info.shortTitle), param.short_name);
            assert_eq!(host_string(&info.units), desc.unit(j));
            assert_eq!(info.stepCount as usize, desc.menu_steps(j));
            assert_eq!(info.defaultNormalizedValue, value);
            assert_eq!(
                info.flags & kCanAutomate != 0,
                desc.setup_parameter() != Some(j)
            );
            assert_eq!(info.flags & kIsList != 0, info.stepCount > 0);
            if info.stepCount > 0 {
                for index in 0..=info.stepCount {
                    let plain = f64::from(index);
                    let standard = plain / f64::from(info.stepCount);
                    assert_eq!(controller.normalizedParamToPlain(id, standard), plain);
                    assert_eq!(controller.plainParamToNormalized(id, plain), standard);
                    let edge = plain / f64::from(info.stepCount + 1);
                    for x in [edge.next_down(), edge, edge.next_up()] {
                        let bin = (x * f64::from(info.stepCount + 1)).floor().max(0.);
                        assert_eq!(controller.normalizedParamToPlain(id, x), bin);
                    }
                }
            }
            let choices =
                (0..info.stepCount).map(|step| f64::from(step) / f64::from(info.stepCount));
            for value in [value, 0.0, 0.4, 0.5, 1.0].into_iter().chain(choices) {
                if info.stepCount == 0 {
                    let plain = controller.normalizedParamToPlain(id, value);
                    assert!(plain.is_finite());
                    let expected = param.plain(value);
                    if expected.is_finite() {
                        assert_eq!(plain, expected);
                    }
                    let restored = controller.plainParamToNormalized(id, plain);
                    assert!(
                        (param.plain(restored) - plain).abs() < 1e-7 || restored == value,
                        "{} {}",
                        desc.name,
                        param.name
                    );
                }
                let mut text = [0; 128];
                assert_eq!(
                    controller.getParamStringByValue(id, value, &raw mut text),
                    kResultOk
                );
                let label = host_string(&text);
                let expected = if let Some(menu) = desc.menu(j) {
                    let selected =
                        ((value * menu.labels.len() as f64) as usize).min(menu.labels.len() - 1);
                    menu.labels[selected].to_owned()
                } else {
                    desc.display(j, value)
                };
                assert_eq!(label, expected);
                if desc.name == "Madoggy" && j == 3 && value == info.defaultNormalizedValue {
                    assert_eq!(param.name, "Input Circuit");
                    assert_eq!(value, 1.0);
                    assert_eq!(label, "1202");
                }
                let mut normalized = 0.0;
                assert_eq!(
                    controller.getParamValueByString(id, text.as_mut_ptr(), &raw mut normalized),
                    kResultOk
                );
                if info.stepCount > 0 {
                    assert_eq!(
                        normalized,
                        controller.normalizedParamToPlain(id, value) / f64::from(info.stepCount)
                    );
                }
                assert_eq!(desc.display(j, normalized), expected);
            }
        }
    }
    // Exercise the untouched defaults before the processor retains a setup
    // choice. Flush each menu value, including the default, on the same instance.
    let check_setting = |setting| {
        for rate in rates.iter().copied().map(f64::from) {
            render(&component, desc, rate, Format::Single, setting);
            render(&component, desc, rate, Format::Double, setting);
        }
    };
    check_setting(None);
    if let Some(index) = desc.setup_parameter() {
        let steps = desc.menu_steps(index);
        assert!(steps > 0);
        for step in 0..=steps {
            let value = desc.menu_value(index, step).expect("setup menu choice");
            check_setting(Some((index, value)));
        }
    }
    // SAFETY: Both interfaces are live and processing is inactive.
    unsafe {
        assert_eq!(controller.terminate(), kResultOk);
        assert_eq!(component.terminate(), kResultOk);
    }
}

/// Compare one packaged VST3 with its direct Rust processor in both precisions.
/// Load only trusted, locally built bundles.
///
/// # Errors
/// Returns an error when a module, export or factory fails to load or unload.
///
/// # Panics
/// Panics if a host contract, latency or rendered sample check fails.
pub fn check_bundle(root: &Path, desc: &Descriptor, rates: &[u32]) -> Result<(), Box<dyn Error>> {
    let name = desc.plugin_name();
    let path = root.join(airwindows_packaging::Target::Native.vst3_path(&name)?);
    // SAFETY: Only trusted suite binaries are loaded. All derived interfaces
    // are dropped before this module, including on early return.
    let loaded = unsafe { Module::load(&path) }?;
    check(loaded.factory(), desc, rates);
    if !loaded.close() {
        return Err(format!("{name} failed to exit its VST3 bundle").into());
    }
    Ok(())
}
