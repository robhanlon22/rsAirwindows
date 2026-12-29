//! Run the adapter in the same allocation domain as the test harness.
#![forbid(unsafe_code)]

use crate::{Adapter, EffectBinding, Holder};
use airwindows_dsp::Descriptor;
use airwindows_validation::fixtures::RAMP;
use clack_extensions::params::PluginParams;
use clack_host::{events::event_types::ParamValueEvent, prelude::*};
use clack_plugin::entry::SinglePluginEntry;

struct Fixture;

impl EffectBinding for Fixture {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        metadata: RAMP.metadata.with_version("513", "3", "4"),
        ..RAMP
    };
    fn holder() -> &'static Holder<Self> {
        static HOLDER: Holder<Fixture> = Holder::new();
        &HOLDER
    }
}

#[test]
fn descriptor_uses_the_effect_release() {
    use clack_plugin::prelude::DefaultPluginFactory;

    let descriptor = Adapter::<Fixture>::get_descriptor();
    assert_eq!(descriptor.version(), Some(c"513"));
}

fn instance() -> PluginInstance<()> {
    let entry = PluginEntry::load_from_clack::<SinglePluginEntry<Adapter<Fixture>>>(c"rsRamp.clap")
        .unwrap();
    let info = HostInfo::new("validation", "rsAirwindows", "", "1").unwrap();
    PluginInstance::new(|()| (), |()| (), &entry, c"rsAirwindows.Ramp", &info).unwrap()
}

fn point(time: u32, id: u32, value: f64) -> ParamValueEvent {
    ParamValueEvent::new(time, ClapId::new(id), Pckn::match_all(), value)
}

#[test]
fn bypass_and_redundant_events_leave_the_wet_ramp_intact() {
    let mut instance = instance();
    let stopped = instance
        .activate(
            |(), ()| (),
            PluginAudioConfiguration {
                sample_rate: 48_000.,
                min_frames_count: 1,
                max_frames_count: 8,
            },
        )
        .unwrap();
    let mut processor = stopped.start_processing().unwrap();
    let mut inputs = AudioPorts::with_capacity(2, 1);
    let mut outputs = AudioPorts::with_capacity(2, 1);
    let mut source = [[1.0f64; 8]; 2];
    let mut result = [[f64::NAN; 8]; 2];
    let input = inputs.with_input_buffers([AudioPortBuffer {
        latency: 0,
        channels: AudioPortBufferType::f64_input_only(
            source.iter_mut().map(InputChannel::variable),
        ),
    }]);
    let mut output = outputs.with_output_buffers([AudioPortBuffer {
        latency: 0,
        channels: AudioPortBufferType::f64_output_only(
            result.iter_mut().map(<[_; 8]>::as_mut_slice),
        ),
    }]);
    let points = [
        point(0, 0, 1.),
        point(1, 0, f64::NAN),
        point(2, 0, 1.),
        point(3, 1, 0.),
        point(3, 1, 0.5),
        point(4, 0x7fff_ffff, 1.),
        point(5, 1234, 0.),
        point(6, 0x7fff_ffff, 0.),
        point(8, 0, 0.),
    ];
    let params = instance
        .plugin_handle()
        .get_extension::<PluginParams>()
        .unwrap();
    let activity = allocation_counter::measure(|| {
        for events in [InputEvents::empty(), InputEvents::from_buffer(&points)] {
            processor
                .process(
                    &input,
                    &mut output,
                    &events,
                    &mut OutputEvents::void(),
                    None,
                    None,
                )
                .unwrap();
        }
        params.flush_active(
            &mut processor.plugin_handle(),
            &InputEvents::empty(),
            &mut OutputEvents::void(),
        );
        processor.reset();
    });
    assert_eq!(activity, allocation_counter::AllocationInfo::default());
    assert_eq!(
        params.get_value(&instance.plugin_handle(), ClapId::new(0)),
        Some(1.)
    );
    assert_eq!(result, [[1.125, 1.25, 1.375, 1.5, 1., 1., 1.875, 2.]; 2]);
    instance.deactivate(processor.stop_processing());
}

#[test]
fn delayed_bypass_keeps_each_channel_and_wet_history_across_blocks() {
    struct Delayed;
    impl EffectBinding for Delayed {
        const DESCRIPTOR: &'static Descriptor = &airwindows_validation::fixtures::DELAY;
        fn holder() -> &'static Holder<Self> {
            static HOLDER: Holder<Delayed> = Holder::new();
            &HOLDER
        }
    }
    let entry =
        PluginEntry::load_from_clack::<SinglePluginEntry<Adapter<Delayed>>>(c"rsDelay.clap")
            .unwrap();
    let info = HostInfo::new("validation", "rsAirwindows", "", "1").unwrap();
    let mut instance =
        PluginInstance::<()>::new(|()| (), |()| (), &entry, c"rsAirwindows.Delay", &info).unwrap();
    let mut processor = instance
        .activate(
            |(), ()| (),
            PluginAudioConfiguration {
                sample_rate: 48_000.,
                min_frames_count: 1,
                max_frames_count: 64,
            },
        )
        .unwrap()
        .start_processing()
        .unwrap();
    let mut inputs = AudioPorts::with_capacity(2, 1);
    let mut outputs = AudioPorts::with_capacity(2, 1);
    let wave = [0.125f32, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.];
    let mut source = [wave, wave.map(|x| -x)];
    let input = inputs.with_input_buffers([AudioPortBuffer {
        latency: 0,
        channels: AudioPortBufferType::f32_input_only(
            source.iter_mut().map(InputChannel::variable),
        ),
    }]);
    let mut render = |events: &InputEvents<'_>| {
        let mut result = [[f32::NAN; 8]; 2];
        let mut output = outputs.with_output_buffers([AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f32_output_only(
                result.iter_mut().map(<[_; 8]>::as_mut_slice),
            ),
        }]);
        let activity = allocation_counter::measure(|| {
            processor
                .process(
                    &input,
                    &mut output,
                    events,
                    &mut OutputEvents::void(),
                    None,
                    None,
                )
                .unwrap();
        });
        assert_eq!(activity, allocation_counter::AllocationInfo::default());
        result
    };
    let bypass = 0x7fff_ffff;
    let edits = [
        point(0, bypass, 1.),
        point(1, bypass, 0.),
        point(2, 0, 0.25),
        point(3, bypass, 1.),
        point(5, bypass, 0.),
        point(7, bypass, 1.),
    ];
    render(&InputEvents::empty());
    let mixed = [0.875, 0.5, 0.03125, 0.25, 0.375, 0.125, 0.15625, 0.75];
    assert_eq!(
        render(&InputEvents::from_buffer(&edits)),
        [mixed, mixed.map(|x| -x)]
    );
    let dry = [0.875, 1., 0.125, 0.25, 0.375, 0.5, 0.625, 0.75];
    assert_eq!(render(&InputEvents::empty()), [dry, dry.map(|x| -x)]);
    let wet = dry.map(|x| x * 0.25);
    assert_eq!(
        render(&InputEvents::from_buffer(&[point(0, bypass, 0.)])),
        [wet, wet.map(|x| -x)]
    );
    instance.deactivate(processor.stop_processing());
}

#[test]
fn invalid_presets_never_publish_a_partial_edit() {
    use clack_extensions::state::PluginState;
    let mut instance = instance();
    let handle = instance.plugin_handle();
    let state = handle.get_extension::<PluginState>().unwrap();
    let mut original = Vec::new();
    state.save(&handle, &mut original).unwrap();
    let mut changed = original.clone();
    changed[16..20].copy_from_slice(&1f32.to_le_bytes());
    for len in 0..changed.len() {
        assert!(state.load(&handle, &mut &changed[..len]).is_err());
    }
    for (offset, word) in [
        (0, *b"rsC1"),
        (4, *b"rsXX"),
        (12, 2u32.to_le_bytes()),
        (20, f32::NAN.to_le_bytes()),
        (24, (-1f32).to_le_bytes()),
        (28, 0.5f32.to_le_bytes()),
    ] {
        let mut bad = changed.clone();
        bad[offset..offset + 4].copy_from_slice(&word);
        assert!(state.load(&handle, &mut bad.as_slice()).is_err());
        let mut actual = Vec::new();
        state.save(&handle, &mut actual).unwrap();
        assert_eq!(actual, original);
    }
    state.load(&handle, &mut changed.as_slice()).unwrap();
    let mut actual = Vec::new();
    state.save(&handle, &mut actual).unwrap();
    assert_eq!(actual, changed);
}

#[test]
fn activation_rejects_invalid_rates_and_block_sizes() {
    let mut instance = instance();
    for (rate, min, max) in [
        (8_000., 1, 512),
        (192_001., 1, 512),
        (f64::NAN, 1, 512),
        (48_000., 1, 1_048_577),
    ] {
        assert!(
            instance
                .activate(
                    |(), ()| (),
                    PluginAudioConfiguration {
                        sample_rate: rate,
                        min_frames_count: min,
                        max_frames_count: max,
                    }
                )
                .is_err()
        );
    }
}

#[test]
fn short_bypass_strings_are_unambiguous_and_reenterable() {
    let mut instance = instance();
    let handle = instance.plugin_handle();
    let params = handle.get_extension::<PluginParams>().unwrap();
    let id = ClapId::new(0x7fff_ffff);
    for value in [0., 1.] {
        for capacity in 1..=4 {
            let mut storage = [0; 4];
            let result = params.value_to_text(&handle, id, value, &mut storage[..capacity]);
            if capacity == 1 {
                assert!(result.is_err());
            } else {
                let text = std::ffi::CString::new(result.unwrap()).unwrap();
                assert_eq!(params.text_to_value(&handle, id, &text), Some(value));
            }
        }
    }
}
