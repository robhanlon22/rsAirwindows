//! The component description fixes the processor, channel support and controls
//! for the lifetime of each AU. No audio callback borrows an Objective-C object.
use crate::{parameters, render::Render, session::Session};
use airwindows_au_core::PlanarFloat;
use airwindows_auv3_core::{Busses, Internal, fail, preset, state};
use block2::DynBlock;
use objc2::{AnyThread, DefinedClass, define_class, msg_send, rc::Retained, runtime::Bool};
use objc2_audio_toolbox::{
    self as au, AUAudioUnit, AUAudioUnitBus, AUAudioUnitBusArray, AUAudioUnitPreset,
    AudioComponentDescription, AudioComponentInstantiationOptions,
};
use objc2_avf_audio::AVAudioFormat;
use objc2_core_audio_types::AudioStreamBasicDescription;
use objc2_foundation::{NSArray, NSError, NSNumber, NSObjectProtocol, NSString};
use std::sync::{Arc, atomic::Ordering::Relaxed};

pub(super) struct UnitState {
    id: AudioComponentDescription,
    pub session: Arc<Session>,
    buses: Busses,
    render: Render,
}

define_class!(
    // SAFETY: The designated initializer runs before either bus array is
    // published. Rendering retains its own state and performs no ObjC sends.
    #[unsafe(super = AUAudioUnit)]
    #[name = "RSAirwindowsSuiteAudioUnit"]
    #[ivars = UnitState]
    pub(super) struct Unit;

    // SAFETY: Inherits NSObject's protocol implementation.
    unsafe impl NSObjectProtocol for Unit {}

    impl Unit {
        // SAFETY: Both selectors expose the AU-owned immutable bus arrays.
        #[unsafe(method_id(inputBusses))]
        fn inputs(&self) -> Option<Retained<AUAudioUnitBusArray>> {
            self.ivars().buses.inputs()
        }

        #[unsafe(method_id(outputBusses))]
        fn outputs(&self) -> Option<Retained<AUAudioUnitBusArray>> {
            self.ivars().buses.outputs()
        }

        #[unsafe(method_id(channelCapabilities))]
        fn channels(&self) -> Retained<NSArray<NSNumber>> {
            if self.ivars().session.desc.mono {
                NSArray::from_retained_slice(&[1,1,2,2].map(NSNumber::new_i32))
            } else {
                NSArray::from_retained_slice(&[2,2].map(NSNumber::new_i32))
            }
        }

        #[unsafe(method_id(factoryPresets))]
        fn presets(&self) -> Retained<NSArray<AUAudioUnitPreset>> {
            NSArray::from_retained_slice(&[preset(0, self.ivars().session.desc.name)])
        }

        #[unsafe(method_id(currentPreset))]
        fn current(&self) -> Option<Retained<AUAudioUnitPreset>> {
            let s = &self.ivars().session;
            let bank = s.banks.latest();
            (!bank.bypass.load(Relaxed)
                && s.desc.params.iter().enumerate().all(|(i, p)| bank.target(i) == p.default))
                .then(|| preset(0, s.desc.name))
        }

        #[unsafe(method(setCurrentPreset:))]
        fn choose(&self, program: Option<&AUAudioUnitPreset>) {
            // SAFETY: The caller lends the selected preset through the setter.
            if program.is_some_and(|p| unsafe { p.number() } == 0) && self.ivars().session.defaults() {
                self.changed();
            }
        }

        #[unsafe(method_id(fullState))]
        fn save(&self) -> Retained<state::Dictionary> {
            self.snapshot()
        }

        #[unsafe(method(setFullState:))]
        fn load(&self, dict: Option<&state::Dictionary>) {
            self.restore(dict);
        }

        #[unsafe(method_id(fullStateForDocument))]
        fn document(&self) -> Retained<state::Dictionary> {
            self.snapshot()
        }

        #[unsafe(method(setFullStateForDocument:))]
        fn load_document(&self, dict: Option<&state::Dictionary>) {
            self.restore(dict);
        }

        #[unsafe(method(latency))]
        fn latency_seconds(&self) -> f64 {
            let s = &self.ivars().session;
            f64::from(s.latency()) / s.rate()
        }

        #[unsafe(method(tailTime))]
        fn tail_seconds(&self) -> f64 {
            let s = &self.ivars().session;
            let rate = s.rate();
            s.desc.tail_at(rate).map_or(0., |frames| f64::from(frames)/rate)
        }

        #[unsafe(method(shouldChangeToFormat:forBus:))]
        fn accepts(&self, format: &AVAudioFormat, _: &AUAudioUnitBus) -> Bool {
            // SAFETY: The bus retains the proposed format for this call. Confirm
            // the two sides agree later, after the host has set both formats.
            unsafe {
                Bool::new(
                    !self.renderResourcesAllocated()
                        && self.supported(format.streamDescription().as_ref()),
                )
            }
        }

        // SAFETY: Called by the host with a nullable NSError output pointer.
        #[unsafe(method(allocateRenderResourcesAndReturnError:))]
        fn allocate(&self, error: *mut *mut NSError) -> Bool {
            // SAFETY: Forward the original NSError pointer to the superclass.
            let ok: Bool =
                unsafe { msg_send![super(self), allocateRenderResourcesAndReturnError: error] };
            if ok.as_bool() && !self.configure() {
                // SAFETY: Unwind the successful superclass allocation, and return
                // an autoreleased error if requested by the host.
                unsafe {
                    let () = msg_send![super(self), deallocateRenderResources];
                    fail(error, au::kAudioUnitErr_FormatNotSupported);
                }
                Bool::NO
            } else {
                ok
            }
        }

        #[unsafe(method(deallocateRenderResources))]
        fn release_resources(&self) {
            let unit = self.ivars();
            unit.render.release(&unit.session);
            // SAFETY: AUAudioUnit pairs this with the successful allocation.
            let () = unsafe { msg_send![super(self), deallocateRenderResources] };
        }

        #[unsafe(method(reset))]
        fn clear(&self) {
            let unit = self.ivars();
            unit.render.reset(&unit.session);
        }

        #[unsafe(method(shouldBypassEffect))]
        fn bypass(&self) -> Bool {
            Bool::new(self.ivars().session.banks.latest().bypass.load(Relaxed))
        }

        #[unsafe(method(setShouldBypassEffect:))]
        fn set_bypass(&self, value: Bool) {
            self.ivars().session.banks.latest().bypass.store(value.as_bool(), Relaxed);
        }

        // SAFETY: Return the unit-owned +0 block pointer for the lifetime of
        // this audio unit. The host can copy and retain the block separately.
        #[unsafe(method(internalRenderBlock))]
        fn block(&self) -> *mut DynBlock<Internal> {
            self.ivars().render.block.as_ptr()
        }
    }
);

pub(super) unsafe fn make(
    desc: AudioComponentDescription,
    session: Arc<Session>,
    error: *mut *mut NSError,
) -> Option<Retained<Unit>> {
    let object = Unit::alloc().set_ivars(UnitState {
        id: desc,
        buses: Busses::default(),
        render: Render::new(Arc::clone(&session)),
        session,
    });
    // SAFETY: Newly allocated AUAudioUnit subclass with initialized ivars.
    // The host supplies a valid error slot or null.
    let unit: Option<Retained<Unit>> = unsafe {
        msg_send![
            super(object), initWithComponentDescription: desc,
            options: AudioComponentInstantiationOptions::empty(), error: error
        ]
    };
    let unit = unit?;
    let state = unit.ivars();
    // SAFETY: Only the designated initializer installs buses. The unit owns
    // both arrays and the host lends the optional error slot until return.
    unsafe { state.buses.install(&unit, state.session.desc.mono, error) }?;
    unit.changed();
    Some(unit)
}

impl Unit {
    fn supported(&self, fmt: &AudioStreamBasicDescription) -> bool {
        (fmt.mChannelsPerFrame == 2
            || (fmt.mChannelsPerFrame == 1 && self.ivars().session.desc.mono))
            && (44_100.0..=192_000.0).contains(&fmt.mSampleRate)
            && PlanarFloat::from_stream(fmt, fmt.mChannelsPerFrame) == Some(PlanarFloat::F32)
    }

    fn configure(&self) -> bool {
        let state = self.ivars();
        let Some([input, output]) = state.buses.descriptions() else {
            return false;
        };
        if !self.supported(&input)
            || !self.supported(&output)
            || input.mSampleRate != output.mSampleRate
            || input.mChannelsPerFrame != output.mChannelsPerFrame
        {
            return false;
        }
        // SAFETY: The host fixes the maximum during allocation.
        let max = unsafe { self.maximumFramesToRender() };
        state.render.prepare(
            &state.session,
            input.mSampleRate,
            input.mChannelsPerFrame as usize,
            max,
        )
    }

    fn snapshot(&self) -> Retained<state::Dictionary> {
        let unit = self.ivars();
        state::save(&unit.id, unit.session.desc.name, &unit.session.state())
    }

    fn restore(&self, dict: Option<&state::Dictionary>) {
        let unit = self.ivars();
        if let Some(data) = dict.and_then(|d| state::load(&unit.id, d, unit.session.state_len()))
            && unit.session.restore(&data)
        {
            self.changed();
        }
    }

    fn changed(&self) {
        let tree = parameters::tree(&self.ivars().session, self);
        // SAFETY: The superclass retains the tree. Only control paths publish it.
        unsafe {
            self.setParameterTree(Some(&tree));
        }
        self.timing_changed();
    }

    pub(super) fn timing_changed(&self) {
        for key in ["latency", "tailTime"] {
            let key = NSString::from_str(key);
            // SAFETY: This balanced pair notifies observers of the live unit.
            unsafe {
                let () = msg_send![self, willChangeValueForKey: &*key];
                let () = msg_send![self, didChangeValueForKey: &*key];
            }
        }
    }
}
