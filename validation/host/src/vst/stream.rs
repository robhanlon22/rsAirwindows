//! Block-oriented VST3 host for measurements of trusted local builds.

use super::{
    AudioBusBuffers, AudioBusBuffers__type0, Automation, BusDirections_, ComPtr, ComWrapper,
    Format, IAudioProcessor, IAudioProcessorTrait, IComponent, IComponentTrait, IParameterChanges,
    IPluginBaseTrait, MediaTypes_, Metadata, Module, ProcessData, ProcessModes_, ProcessSetup,
    Queue, class_ids, create, int32, kResultOk, null_mut,
};
use std::{cell::Cell, fmt, io};

// The host owns the queue storage. Changes arrive on the rendering thread
// at frame zero. No interface or point needs to be allocated per block.
struct Controls {
    queues: Vec<ComWrapper<Queue>>,
    changes: ComPtr<IParameterChanges>,
}

impl Controls {
    fn new(desc: &Metadata) -> Self {
        let queues: Vec<_> = desc
            .params
            .iter()
            .enumerate()
            .map(|(id, p)| {
                ComWrapper::new(Queue {
                    id: id as u32,
                    points: vec![(0, Cell::new(f64::from(p.default)))],
                })
            })
            .collect();
        let changes = Automation(
            queues
                .iter()
                .map(|queue| {
                    queue
                        .to_com_ptr()
                        .expect("queue implements IParamValueQueue")
                })
                .collect(),
        );
        let changes = ComWrapper::new(changes)
            .to_com_ptr()
            .expect("automation implements IParameterChanges");
        Self { queues, changes }
    }

    fn update(&self, desc: &Metadata, controls: &[f32]) {
        assert_eq!(controls.len(), self.queues.len());
        for (id, (queue, &value)) in self.queues.iter().zip(controls).enumerate() {
            // Reference fixtures specify kernel positions, including the original
            // Airwindows menu thresholds. Send the same label in VST3 bins.
            let value = f64::from(value);
            let normalized = desc
                .menu_index(id, value)
                .map_or(value, |choice| choice as f64 / desc.menu_steps(id) as f64);
            queue.points[0].1.set(normalized);
        }
    }
}

/// A single native component, its automation queues and its host buffers.
/// Instances retain DSP state across successive calls at the same rate and precision.
pub struct Vst3<'a> {
    desc: &'a Metadata,
    component: ComPtr<IComponent>,
    processor: ComPtr<IAudioProcessor>,
    controls: Controls,
    active: Option<(f64, Format)>,
    capacity: usize,
    narrow: [Vec<f32>; 2],
    // Release every interface before unloading its implementation.
    _module: Module,
}

impl fmt::Debug for Vst3<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Vst3")
            .field("name", &self.desc.name)
            .field("active", &self.active)
            .field("capacity", &self.capacity)
            .finish_non_exhaustive()
    }
}

impl<'a> Vst3<'a> {
    /// Open the local VST3 with space for up to 65,536 frames per block.
    ///
    /// # Errors
    /// Returns a load error for a missing library, entry point or interface.
    ///
    /// # Panics
    /// Panics on a VST3 contract violation by the local build.
    pub fn open(desc: &'a Metadata) -> io::Result<Self> {
        Self::with_capacity(desc, 65_536)
    }

    /// Open a VST3 with a known maximum host block size.
    ///
    /// # Errors
    /// Returns an error for invalid capacity or a failed load or initialization.
    ///
    /// # Panics
    /// Panics if the factory or host violates the VST3 interface contract.
    pub fn with_capacity(desc: &'a Metadata, capacity: usize) -> io::Result<Self> {
        Self::open_path(&crate::binary(desc, "vst3", "vst3")?, desc, capacity)
    }

    /// Render a specific packaged module, independent of test library overrides.
    ///
    /// # Errors
    /// Returns a load error for an invalid capacity or missing binary or processor.
    ///
    /// # Panics
    /// Panics on a VST3 interface violation.
    pub fn from_bundle(
        root: &std::path::Path,
        desc: &'a Metadata,
        capacity: usize,
    ) -> io::Result<Self> {
        let name = desc.plugin_name();
        let path = root.join(airwindows_packaging::Target::Native.vst3_path(&name)?);
        Self::open_path(&path, desc, capacity)
    }

    fn open_path(path: &std::path::Path, desc: &'a Metadata, capacity: usize) -> io::Result<Self> {
        if !(1..=1_048_576).contains(&capacity) {
            return Err(io::Error::other("invalid VST3 block size"));
        }
        // SAFETY: Only trusted suite binaries are loaded. All derived interfaces
        // are dropped before this module, including on early return.
        let module = unsafe { Module::load(path) }?;
        let component = create::<IComponent>(module.factory(), &class_ids(desc)[0]);
        let processor = component
            .cast::<IAudioProcessor>()
            .ok_or_else(|| io::Error::other("missing VST3 processor"))?;
        // SAFETY: The locally built component accepts a null host context.
        if unsafe { component.initialize(null_mut()) } != kResultOk {
            return Err(io::Error::other("VST3 initialization failed"));
        }
        Ok(Self {
            desc,
            component,
            processor,
            controls: Controls::new(desc),
            active: None,
            capacity,
            narrow: Default::default(),
            _module: module,
        })
    }

    /// Activate the processor and size its conversion buffers before
    /// timing a stream. Repeated calls with the same settings do nothing.
    ///
    /// # Panics
    /// Panics if the plug-in rejects the requested setup.
    pub fn prepare(&mut self, rate: f64, format: Format) {
        if self.active == Some((rate, format)) {
            return;
        }
        self.deactivate();
        if format == Format::Single {
            for channel in &mut self.narrow {
                channel.resize(self.capacity, 0.0);
            }
        }
        let mut setup = ProcessSetup {
            processMode: ProcessModes_::kOffline as int32,
            symbolicSampleSize: format.sample_size(),
            maxSamplesPerBlock: self.capacity as i32,
            sampleRate: rate,
        };
        // SAFETY: The component is live and inactive. The setup and both
        // bus directions remain valid through their respective calls.
        unsafe {
            assert_eq!(self.processor.setupProcessing(&raw mut setup), kResultOk);
            for direction in [BusDirections_::kInput, BusDirections_::kOutput] {
                assert_eq!(
                    self.component.activateBus(
                        MediaTypes_::kAudio as int32,
                        direction as int32,
                        0,
                        1
                    ),
                    kResultOk
                );
            }
            assert_eq!(self.component.setActive(1), kResultOk);
            self.active = Some((rate, format));
            assert_eq!(self.processor.setProcessing(1), kResultOk);
        }
    }

    fn deactivate(&mut self) {
        if self.active.take().is_some() {
            // SAFETY: Stop the active instance once before deactivation.
            unsafe {
                self.processor.setProcessing(0);
                self.component.setActive(0);
            }
        }
    }

    /// Reset the current instance in place, retaining its rate and precision.
    ///
    /// # Panics
    /// Panics if the processor refuses a stop or restart.
    pub fn reset(&mut self) {
        if self.active.is_some() {
            // SAFETY: Both calls address the same active instance.
            unsafe {
                assert_eq!(self.processor.setProcessing(0), kResultOk);
                assert_eq!(self.processor.setProcessing(1), kResultOk);
            }
        }
    }

    /// Actual plug-in latency, in frames.
    pub fn latency(&self) -> u32 {
        // SAFETY: This host holds the processor interface for the entire call.
        unsafe { self.processor.getLatencySamples() }
    }

    /// Render a single block through the native 64-bit path.
    ///
    /// # Panics
    /// Panics on invalid block dimensions, a rejected call or an incorrect latency.
    pub fn process(&mut self, rate: f64, controls: &[f32], left: &mut [f64], right: &mut [f64]) {
        self.render(Format::Double, rate, controls, left, right);
    }

    /// Render one block through the 32-bit path, including both format conversions.
    ///
    /// # Panics
    /// Panics on invalid block dimensions, a rejected call or an incorrect latency.
    pub fn process_f32(
        &mut self,
        rate: f64,
        controls: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.render(Format::Single, rate, controls, left, right);
    }

    /// Render a native block and return the checked latency in frames.
    /// Automatically prepare the processor if the format or rate changed.
    ///
    /// # Panics
    /// Panics on invalid block dimensions, a rejected call or incorrect latency.
    pub fn render(
        &mut self,
        format: Format,
        rate: f64,
        controls: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) -> u32 {
        let len = left.len();
        assert_eq!(right.len(), len);
        assert!(len <= self.capacity, "{}: {len} frames", self.desc.name);
        self.prepare(rate, format);
        self.controls.update(self.desc, controls);
        if format == Format::Single {
            for (src, dst) in [&*left, &*right].into_iter().zip(&mut self.narrow) {
                for (d, &s) in dst.iter_mut().zip(src) {
                    *d = s as f32;
                }
            }
        }
        let mut wide = [left.as_mut_ptr(), right.as_mut_ptr()];
        let mut narrow = self.narrow.each_mut().map(Vec::as_mut_ptr);
        let mut input = AudioBusBuffers {
            numChannels: 2,
            silenceFlags: 0,
            __field0: match format {
                Format::Double => AudioBusBuffers__type0 {
                    channelBuffers64: wide.as_mut_ptr(),
                },
                Format::Single => AudioBusBuffers__type0 {
                    channelBuffers32: narrow.as_mut_ptr(),
                },
            },
        };
        let mut output = input;
        let mut data = ProcessData {
            processMode: ProcessModes_::kOffline as int32,
            symbolicSampleSize: format.sample_size(),
            numSamples: len as i32,
            numInputs: 1,
            numOutputs: 1,
            inputs: &raw mut input,
            outputs: &raw mut output,
            inputParameterChanges: self.controls.changes.as_ptr(),
            outputParameterChanges: null_mut(),
            inputEvents: null_mut(),
            outputEvents: null_mut(),
            processContext: null_mut(),
        };
        // SAFETY: The optional flush advertises no audio. All queues, pointers
        // and channels outlive both calls. The two buses alias exactly in place.
        unsafe {
            if self.desc.setup_parameter().is_some() {
                let mut flush = ProcessData {
                    numSamples: 0,
                    numInputs: 0,
                    numOutputs: 0,
                    inputs: null_mut(),
                    outputs: null_mut(),
                    ..data
                };
                assert_eq!(self.processor.process(&raw mut flush), kResultOk);
            }
            assert_eq!(self.processor.process(&raw mut data), kResultOk);
        }
        let latency = self.latency();
        assert_eq!(
            latency,
            self.desc.configured_latency(rate, |i| controls[i]),
            "{} latency",
            self.desc.name
        );
        if format == Format::Single {
            for (dst, src) in [left, right].into_iter().zip(&self.narrow) {
                for (d, &s) in dst.iter_mut().zip(src) {
                    *d = f64::from(s);
                }
            }
        }
        latency
    }
}

impl Drop for Vst3<'_> {
    fn drop(&mut self) {
        self.deactivate();
        // SAFETY: Initialization succeeded and processing has stopped.
        unsafe {
            self.component.terminate();
        }
    }
}
