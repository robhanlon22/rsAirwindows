use objc2::{AnyThread, msg_send, rc::Retained};
use objc2_audio_toolbox::{
    AUAudioUnit, AUAudioUnitBus, AUAudioUnitBusArray, AUAudioUnitBusType as Kind,
};
use objc2_avf_audio::AVAudioFormat;
use objc2_core_audio_types::AudioStreamBasicDescription;
use objc2_foundation::{NSArray, NSError, NSNumber};
use std::cell::OnceCell;

/// The inputBusses and outputBusses properties of an AUAudioUnit.
/// Install after superclass initialization and before publishing the unit.
#[derive(Debug, Default)]
pub struct Busses {
    inputs: OnceCell<Retained<AUAudioUnitBusArray>>,
    outputs: OnceCell<Retained<AUAudioUnitBusArray>>,
}

impl Busses {
    /// Construct a 44.1 kHz stereo pair with optional mono negotiation.
    /// The unit still decides which rates and channel combinations it accepts.
    ///
    /// # Safety
    /// Call exactly once from the unit's initializer. The error slot must
    /// be null or a live NSError out-parameter. The unit must own these buses.
    pub unsafe fn install(
        &self,
        unit: &AUAudioUnit,
        allow_mono: bool,
        error: *mut *mut NSError,
    ) -> Option<()> {
        // SAFETY: Standard AVAudioFormat is non-interleaved float32 stereo.
        let format = unsafe {
            AVAudioFormat::initStandardFormatWithSampleRate_channels(
                AVAudioFormat::alloc(),
                44_100.,
                2,
            )
        }?;
        let channels = if allow_mono {
            NSArray::from_retained_slice(&[NSNumber::new_u32(1), NSNumber::new_u32(2)])
        } else {
            NSArray::from_retained_slice(&[NSNumber::new_u32(2)])
        };
        for (kind, slot) in [(Kind::Input, &self.inputs), (Kind::Output, &self.outputs)] {
            // SAFETY: The cross-framework initializer takes our retained
            // AVAudioFormat and the caller's optional NSError**.
            let bus: Option<Retained<AUAudioUnitBus>> = unsafe {
                msg_send![AUAudioUnitBus::alloc(), initWithFormat: &*format, error: error]
            };
            let bus = bus?;
            // SAFETY: These arrays are installed once during initialization.
            // The supported channel counts and bus are retained by the framework.
            let array = unsafe {
                bus.setMaximumChannelCount(2);
                bus.setSupportedChannelCounts(Some(&channels));
                AUAudioUnitBusArray::initWithAudioUnit_busType_busses(
                    AUAudioUnitBusArray::alloc(),
                    unit,
                    kind,
                    &NSArray::from_retained_slice(&[bus]),
                )
            };
            slot.set(array).ok()?;
        }
        Some(())
    }

    /// The single input bus, if installed.
    pub fn inputs(&self) -> Option<Retained<AUAudioUnitBusArray>> {
        self.inputs.get().cloned()
    }

    /// The single output bus, if installed.
    pub fn outputs(&self) -> Option<Retained<AUAudioUnitBusArray>> {
        self.outputs.get().cloned()
    }

    /// Copy both negotiated descriptions in input, output order at allocation.
    pub fn descriptions(&self) -> Option<[AudioStreamBasicDescription; 2]> {
        Some([self.inputs.get()?, self.outputs.get()?].map(|array| {
            // SAFETY: We always construct a one-bus array. The retained format
            // outlives the borrowed stream description.
            unsafe {
                let bus = array.objectAtIndexedSubscript(0);
                let format: Retained<AVAudioFormat> = msg_send![&*bus, format];
                *format.streamDescription().as_ref()
            }
        }))
    }
}
