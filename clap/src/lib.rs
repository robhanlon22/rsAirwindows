//! One CLAP effect per library. Clack owns the C ABI and the plugin lifecycle.
//! Both channels use the same layout as VST3, including dual mono effects.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

mod audio;
mod controls;
mod entry;
mod gui;
mod state;
#[cfg(test)]
mod tests;

use airwindows_dsp::{
    Descriptor, VENDOR,
    presets::{ActivePreset, PresetSlots, PresetWriter},
};
use clack_extensions::{
    audio_ports::{
        AudioPortFlags, AudioPortInfo, AudioPortInfoWriter, AudioPortType, PluginAudioPorts,
        PluginAudioPortsImpl,
    },
    latency::{PluginLatency, PluginLatencyImpl},
    params::PluginParams,
    state::PluginState,
};
use clack_plugin::{plugin::features, prelude::*};
use controls::Bank;
use std::{
    cell::{Cell, RefCell},
    marker::PhantomData,
    sync::Arc,
};

#[doc(hidden)]
pub use airwindows_panel::Factory as Editor;
#[doc(hidden)]
pub use entry::{EffectBinding, EntryDescriptor, Holder, descriptor};

/// Export only the descriptor attached to this effect crate.
#[macro_export]
macro_rules! export {
    ($descriptor:path $(, $editor:path)?) => {
        // SAFETY: Each cdylib exports exactly one CLAP entry descriptor.
        #[unsafe(export_name = "clap_entry")]
        static CLAP_ENTRY: $crate::EntryDescriptor = {
            struct Binding;
            impl $crate::EffectBinding for Binding {
                const DESCRIPTOR: &'static ::airwindows_dsp::Descriptor = &$descriptor;
                $(const EDITOR: Option<$crate::Editor> = Some($editor);)?
                fn holder() -> &'static $crate::Holder<Self> {
                    static HOLDER: $crate::Holder<Binding> = $crate::Holder::new();
                    &HOLDER
                }
            }
            $crate::descriptor::<Binding>()
        };
    };
}

#[doc(hidden)]
#[derive(Debug)]
pub struct Adapter<B>(PhantomData<B>);

#[doc(hidden)]
#[derive(Debug)]
pub struct Shared {
    desc: &'static Descriptor,
    slots: Arc<PresetSlots<Bank>>,
    editor: Option<gui::Binding>,
}

impl PluginShared<'_> for Shared {}

#[doc(hidden)]
pub struct Main<'a> {
    host: HostMainThreadHandle<'a>,
    shared: &'a Shared,
    writer: RefCell<PresetWriter>,
    cursor: Cell<ActivePreset>,
    latency: Cell<u32>,
    active: Cell<bool>,
    gui: gui::Gui,
}

impl std::fmt::Debug for Main<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Main")
            .field("name", &self.shared.desc.name)
            .field("latency", &self.latency)
            .field("active", &self.active)
            .finish_non_exhaustive()
    }
}

impl<'a> PluginMainThread<'a, Shared> for Main<'a> {}

impl<B: EffectBinding> Plugin for Adapter<B> {
    type Shared<'a> = Shared;
    type MainThread<'a> = Main<'a>;
    type AudioProcessor<'a> = audio::Processor<'a>;

    fn declare_extensions(builder: &mut PluginExtensions<'_, Self>, _: Option<&Shared>) {
        builder
            .register::<PluginAudioPorts>()
            .register::<PluginParams>()
            .register::<PluginState>()
            .register::<PluginLatency>();
        if B::EDITOR.is_some() {
            builder.register::<clack_extensions::gui::PluginGui>();
            #[cfg(target_os = "linux")]
            builder.register::<clack_extensions::timer::PluginTimer>();
        }
    }
}

impl<B: EffectBinding> DefaultPluginFactory for Adapter<B> {
    fn get_descriptor() -> PluginDescriptor {
        let desc = B::DESCRIPTOR;
        PluginDescriptor::new(&desc.id(), &desc.plugin_name())
            .with_vendor(VENDOR)
            .with_version(env!("CARGO_PKG_VERSION_MAJOR"))
            .with_url("https://github.com/robhanlon22/rsAirwindows")
            .with_features([features::AUDIO_EFFECT, features::STEREO])
    }

    fn new_shared(_: HostSharedHandle<'_>) -> Result<Shared, PluginError> {
        let desc = B::DESCRIPTOR;
        Ok(Shared {
            desc,
            slots: Arc::new(PresetSlots::new(|| Bank::new(desc))),
            editor: B::EDITOR.map(|editor| gui::Binding::new(editor, desc)),
        })
    }

    fn new_main_thread<'a>(
        host: HostMainThreadHandle<'a>,
        shared: &'a Shared,
    ) -> Result<Main<'a>, PluginError> {
        Ok(Main {
            host,
            shared,
            writer: RefCell::default(),
            cursor: Cell::default(),
            latency: Cell::new(shared.desc.latency),
            active: Cell::new(false),
            gui: gui::Gui::default(),
        })
    }
}

impl PluginLatencyImpl for Main<'_> {
    fn get(&self) -> u32 {
        self.latency.get()
    }
}

impl PluginAudioPortsImpl for Main<'_> {
    fn count(&self, _: bool) -> u32 {
        1
    }

    fn get(&self, index: u32, input: bool, writer: &mut AudioPortInfoWriter<'_>) {
        if index != 0 {
            return;
        }
        writer.set(&AudioPortInfo {
            id: ClapId::new(0),
            name: if input { b"Input" } else { b"Output" },
            channel_count: 2,
            flags: AudioPortFlags::IS_MAIN
                | AudioPortFlags::SUPPORTS_64BITS
                | AudioPortFlags::REQUIRES_COMMON_SAMPLE_SIZE,
            port_type: Some(AudioPortType::STEREO),
            in_place_pair: Some(ClapId::new(0)),
        });
    }
}
