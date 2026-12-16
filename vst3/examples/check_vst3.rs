//! A tiny VST3 host. Run after `cargo xtask package vst3` from the workspace root.
//! Exercise each signed binary including class isolation, interop,
//! both sample formats, setup-only latency changes, and sample-offset bypass.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

#[path = "check_vst3/setup.rs"]
mod setup;

use std::collections::HashSet;
use std::error::Error;
use std::ffi::{CStr, c_char, c_void};
use std::mem::MaybeUninit;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use airwindows_catalog::{CATALOG, select};
use airwindows_dsp::Descriptor;
use airwindows_validation::RATES;
use clap::Parser;
use libloading::{Library, Symbol};
use vst3::Steinberg::Vst::{
    AudioBusBuffers, AudioBusBuffers__type0, BusDirections_, IAudioProcessor, IAudioProcessorTrait,
    IComponent, IComponentTrait, IEditController, IEditControllerTrait, IParamValueQueue,
    IParamValueQueueTrait, IParameterChanges, IParameterChangesTrait, MediaTypes_,
    ParameterInfo_::ParameterFlags_::{kCanAutomate, kIsList},
    ProcessData, ProcessModes_, ProcessSetup, SymbolicSampleSizes_,
};
use vst3::Steinberg::{
    IPluginBaseTrait, IPluginFactory, IPluginFactory2, IPluginFactory2Trait, IPluginFactoryTrait,
    TUID, kInvalidArgument, kNotImplemented, kResultOk, tresult,
};
use vst3::{Class, ComPtr, ComWrapper, Interface};

// An odd-sized block with two non-aligned transitions exercises three
// automation segments in both supported host buffer layouts.
const N: usize = 257;
const ON: usize = 53;
const OFF: usize = 221;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Separate32,
    InPlace64,
}

impl Format {
    fn sample_size(self) -> i32 {
        match self {
            Self::Separate32 => SymbolicSampleSizes_::kSample32 as i32,
            Self::InPlace64 => SymbolicSampleSizes_::kSample64 as i32,
        }
    }

    fn expected_wet(self, sample: f64) -> f64 {
        match self {
            Self::InPlace64 if sample.is_subnormal() => 0.0,
            Self::InPlace64 => sample,
            Self::Separate32 if (sample as f32).is_subnormal() => 0.0,
            Self::Separate32 => f64::from(sample as f32),
        }
    }
}

struct Queue {
    id: u32,
    points: Vec<(usize, f64)>,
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
        let Some((at, v)) = self.points.get(i as usize).copied() else {
            return kInvalidArgument;
        };
        // SAFETY: The processor supplies writable offset and value slots.
        unsafe {
            offset.write(at as i32);
            value.write(v);
        }
        kResultOk
    }
    unsafe fn addPoint(&self, _: i32, _: f64, _: *mut i32) -> tresult {
        kNotImplemented
    }
}

struct Automation(ComPtr<IParamValueQueue>);
impl Class for Automation {
    type Interfaces = (IParameterChanges,);
}
impl IParameterChangesTrait for Automation {
    unsafe fn getParameterCount(&self) -> i32 {
        1
    }
    unsafe fn getParameterData(&self, i: i32) -> *mut IParamValueQueue {
        if i == 0 { self.0.as_ptr() } else { null_mut() }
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
        points,
    })
    .to_com_ptr()
    .expect("test queue implements IParamValueQueue");
    ComWrapper::new(Automation(queue))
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
        processMode: ProcessModes_::kOffline as i32,
        symbolicSampleSize: format.sample_size(),
        maxSamplesPerBlock: N as i32,
        sampleRate: rate,
    };
    let left: [f32; N] = std::array::from_fn(|i| (i as f32 * 0.036).sin() * 0.5);
    let right: [f32; N] = std::array::from_fn(|i| (i as f32 * 0.091).cos() * 0.25);
    let mut in_l = left;
    let mut in_r = right;
    let mut out_l = [f32::NAN; N];
    let mut out_r = [f32::NAN; N];
    let mut l64 = left.map(f64::from);
    let mut r64 = right.map(f64::from);
    let mut ins = [in_l.as_mut_ptr(), in_r.as_mut_ptr()];
    let mut outs = [out_l.as_mut_ptr(), out_r.as_mut_ptr()];
    let mut shared = [l64.as_mut_ptr(), r64.as_mut_ptr()];
    let mut bus = |ptr: *mut *mut f32| AudioBusBuffers {
        numChannels: 2,
        silenceFlags: 0,
        __field0: if format == Format::InPlace64 {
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
    let bypass = changes(desc.params.len(), vec![(ON, 1.0), (OFF, 0.0)]);
    let mut data = ProcessData {
        processMode: setup.processMode,
        symbolicSampleSize: setup.symbolicSampleSize,
        numSamples: N as i32,
        numInputs: 1,
        numOutputs: 1,
        inputs: &raw mut input,
        outputs: &raw mut output,
        inputParameterChanges: bypass.as_ptr(),
        outputParameterChanges: null_mut(),
        inputEvents: null_mut(),
        outputEvents: null_mut(),
        processContext: null_mut(),
    };
    // SAFETY: The flush advertises no audio buses. Each audio channel has N
    // samples. All queues and buffers live through their respective calls.
    unsafe {
        assert_eq!(processor.setupProcessing(&raw mut setup), kResultOk);
        for direction in [BusDirections_::kInput, BusDirections_::kOutput] {
            assert_eq!(
                component.activateBus(MediaTypes_::kAudio as i32, direction as i32, 0, 1),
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
                ..data
            };
            assert_eq!(processor.process(&raw mut flush), kResultOk);
        }
        assert_eq!(processor.getLatencySamples(), latency, "{setting:?}");
        assert_eq!(component.setActive(1), kResultOk);
        assert_eq!(processor.setProcessing(1), kResultOk);
        assert_eq!(
            processor.process(&raw mut data),
            kResultOk,
            "{} at {rate}",
            desc.plugin_name()
        );
        assert_eq!(processor.getLatencySamples(), latency, "{setting:?}");
        assert_eq!(processor.setProcessing(0), kResultOk);
        assert_eq!(component.setActive(0), kResultOk);
    }
    let output = match format {
        Format::Separate32 => [out_l.map(f64::from), out_r.map(f64::from)],
        Format::InPlace64 => [l64, r64],
    };
    compare(desc, rate, format, &params, [left, right], output);
}

fn compare(
    desc: &Descriptor,
    rate: f64,
    format: Format,
    params: &[f32],
    [left, right]: [[f32; N]; 2],
    [l64, r64]: [[f64; N]; 2],
) {
    let mut reference = (desc.create)();
    let latency = desc.configured_latency(rate, |i| params[i]) as usize;
    let mut wet_l = left.map(f64::from);
    let mut wet_r = right.map(f64::from);
    // Bypass selects the dry output without changing the wet processor's
    // block length. In particular its ramps must still run for all N frames.
    match format {
        Format::InPlace64 => reference.process(rate, params, &mut wet_l, &mut wet_r),
        Format::Separate32 => reference.process_f32(rate, params, &mut wet_l, &mut wet_r),
    }
    for (src, dst, wet) in [(left, l64, wet_l), (right, r64, wet_r)] {
        assert!(
            dst.iter().all(|s| s.is_finite()),
            "{} at {rate}",
            desc.plugin_name()
        );
        for (i, sample) in dst.iter().enumerate() {
            let expected = if (ON..OFF).contains(&i) {
                i.checked_sub(latency).map_or(0.0, |j| f64::from(src[j]))
            } else {
                format.expected_wet(wet[i])
            };
            assert_eq!(
                *sample,
                expected,
                "{} at {rate} Hz {format:?} {params:?} frame {i}",
                desc.plugin_name()
            );
        }
    }
}

fn class_ids(desc: &Descriptor) -> [TUID; 2] {
    [b".audioProc", b".paramCtrl"].map(|role| {
        let mut bytes = [0; 16];
        bytes[..6].copy_from_slice(desc.id.as_bytes());
        bytes[6..].copy_from_slice(role);
        bytes.map(|b| b as _)
    })
}

fn check_text<const N: usize>(field: [c_char; N], expected: &str) {
    let bytes = field.map(|c| c as u8);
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

fn check(factory: &ComPtr<IPluginFactory>, desc: &Descriptor) {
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
            let value = f64::from(param.default);
            assert_eq!(controller.getParamNormalized(id), value);
            let mut info = MaybeUninit::uninit();
            assert_eq!(
                controller.getParameterInfo(j as i32, info.as_mut_ptr()),
                kResultOk
            );
            let info = info.assume_init();
            assert_eq!(host_string(&info.title), param.name);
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
                    let expected = desc.menu_index(j, standard).expect("menu index");
                    assert_eq!(
                        controller.normalizedParamToPlain(id, standard),
                        expected as f64
                    );
                    let normalized = desc.menu_value(j, index as usize).expect("menu choice");
                    assert_eq!(controller.plainParamToNormalized(id, plain), normalized);
                    assert_eq!(controller.normalizedParamToPlain(id, normalized), plain);
                }
            }
            let choices = (0..info.stepCount)
                .map(|step| desc.menu_value(j, step as usize).expect("menu choice"));
            for value in [value, 0.0, 0.4, 0.5, 1.0].into_iter().chain(choices) {
                let mut text = [0; 128];
                assert_eq!(
                    controller.getParamStringByValue(id, value, &raw mut text),
                    kResultOk
                );
                let label = host_string(&text);
                assert_eq!(label, desc.display(j, value));
                if desc.name == "Madoggy" && j == 3 && value == info.defaultNormalizedValue {
                    assert_eq!(param.name, "Input");
                    assert_eq!(value, 1.0);
                    assert_eq!(label, "1202");
                }
                let mut normalized = 0.0;
                assert_eq!(
                    controller.getParamValueByString(id, text.as_mut_ptr(), &raw mut normalized),
                    kResultOk
                );
                assert_eq!(desc.display(j, normalized), desc.display(j, value));
            }
        }
    }
    // Exercise the untouched defaults before the processor retains a setup
    // choice. Flush each menu value, including the default, on the same instance.
    let check_setting = |setting| {
        for rate in RATES.map(f64::from) {
            render(&component, desc, rate, Format::Separate32, setting);
            render(&component, desc, rate, Format::InPlace64, setting);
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

// Keep the library borrowed until all COM references have dropped. If a
// check fails, the guard still pairs a successful bundleEntry with bundleExit.
struct BundleExit<'library>(Option<Symbol<'library, unsafe extern "system" fn() -> bool>>);

impl BundleExit<'_> {
    fn finish(&mut self) -> bool {
        self.0.take().is_none_or(|exit| {
            // SAFETY: This guard exists only after a successful bundleEntry.
            // The symbol borrows its library and is consumed exactly once.
            unsafe { exit() }
        })
    }
}

impl Drop for BundleExit<'_> {
    fn drop(&mut self) {
        self.finish();
    }
}

fn check_bundle(root: &Path, desc: &Descriptor) -> Result<(), Box<dyn Error>> {
    let name = desc.plugin_name();
    let path = root.join(format!("{name}.vst3/Contents/MacOS/{name}"));
    // SAFETY: This test loads our own build artifacts with the exact
    // signatures declared by the adapter. Every symbol borrows the library.
    let library = unsafe { Library::new(&path) }.map_err(|e| format!("{}: {e}", path.display()))?;
    // SAFETY: The macOS VST3 entry points for our build use the system ABI.
    let (entry, exit, get) = unsafe {
        (
            library.get::<unsafe extern "system" fn(*const c_void) -> bool>(b"bundleEntry")?,
            library.get::<unsafe extern "system" fn() -> bool>(b"bundleExit")?,
            library
                .get::<unsafe extern "system" fn() -> *mut IPluginFactory>(b"GetPluginFactory")?,
        )
    };
    // SAFETY: Our adapter does not dereference the optional bundle handle.
    if !unsafe { entry(null()) } {
        return Err(format!("{name} failed to enter its VST3 bundle").into());
    }
    let mut exit = BundleExit(Some(exit));
    {
        // SAFETY: The entered bundle returns an owned factory reference.
        // This scope releases it before bundleExit and library unload.
        let factory = unsafe { ComPtr::from_raw(get()) }
            .ok_or_else(|| format!("{name} returned a null factory"))?;
        check(&factory, desc);
    }
    if !exit.finish() {
        return Err(format!("{name} failed to exit its VST3 bundle").into());
    }
    Ok(())
}

/// Test trusted, locally built VST3 bundles in the native host.
#[derive(Parser)]
struct Args {
    /// Directory containing the bundles.
    #[arg(value_name = "DIR", default_value = "dist/vst3")]
    root: PathBuf,

    /// Case-sensitive effect names with or without the rs prefix. Omit to test all effects.
    #[arg(value_name = "EFFECT")]
    effects: Vec<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let Args { root, effects } = Args::parse();
    let selected = select(&effects)?;
    let mut ids = HashSet::new();
    for desc in CATALOG {
        if !desc.id.starts_with("rs") {
            return Err(format!("missing rs prefix for {}", desc.plugin_name()).into());
        }
        for id in class_ids(desc) {
            if !ids.insert(id) {
                return Err(format!("duplicate class ID for {}", desc.plugin_name()).into());
            }
        }
    }
    let mut count = 0;
    for (desc, _) in selected {
        check_bundle(&root, desc)?;
        count += 1;
    }
    println!(
        "{count} VST3 bundles passed, {} rates × 2 precisions",
        RATES.len()
    );
    Ok(())
}
