//! Offline tests of the packaged CLAP entry, independently of its adapter.
#[cfg(feature = "editor-checks")]
mod editor;
mod render;
#[cfg(feature = "editor-checks")]
pub(crate) use editor::check_view;
pub use render::ClapStream;

use airwindows_dsp::{Descriptor, Metadata, VENDOR};
use clack_extensions::{
    audio_ports::{AudioPortFlags, AudioPortInfoBuffer, AudioPortType, PluginAudioPorts},
    params::{ParamInfoBuffer, ParamInfoFlags, PluginParams},
    state::PluginState,
};
use clack_host::{events::event_types::ParamValueEvent, prelude::*};
use std::{
    error::Error,
    ffi::CString,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

const BYPASS: ClapId = ClapId::new(0x7fff_ffff);

struct Host;
#[derive(Default)]
struct Requests {
    restart: AtomicBool,
}

impl SharedHandler<'_> for Requests {
    fn request_restart(&self) {
        self.restart.store(true, Ordering::Relaxed);
    }
    fn request_process(&self) {}
    fn request_callback(&self) {}
}

impl HostHandlers for Host {
    type Shared<'a> = Requests;
    #[cfg(not(feature = "editor-checks"))]
    type MainThread<'a> = ();
    #[cfg(feature = "editor-checks")]
    type MainThread<'a> = airwindows_host_kit::ClapTimers;
    #[cfg(feature = "editor-checks")]
    fn declare_extensions(builder: &mut HostExtensions<'_, Self>, _: &Requests) {
        builder.register::<clack_extensions::timer::HostTimer>();
    }
    type AudioProcessor<'a> = ();
}

type Instance = PluginInstance<Host>;

fn open(path: &Path, desc: &Metadata) -> Result<Instance, Box<dyn Error>> {
    // SAFETY: The validation runner loads only trusted local CLAP builds.
    // Clack holds the mapped image until the last instance is destroyed.
    let entry = unsafe { PluginEntry::load(path) }?;
    let factory = entry.get_plugin_factory().ok_or("missing CLAP factory")?;
    let mut descriptors = factory.plugin_descriptors();
    let plugin = descriptors.next().ok_or("missing CLAP descriptor")?;
    assert!(
        descriptors.next().is_none(),
        "multiple effects in one CLAP library"
    );
    let id = plugin.id().ok_or("missing CLAP ID")?;
    assert_eq!(id.to_str()?, format!("rsAirwindows.{}", desc.name));
    assert_eq!(
        plugin.name().ok_or("missing CLAP name")?.to_str()?,
        desc.plugin_name()
    );
    assert_eq!(
        plugin.vendor().ok_or("missing CLAP vendor")?.to_str()?,
        VENDOR
    );
    assert_eq!(
        plugin.version().ok_or("missing CLAP version")?.to_str()?,
        env!("CARGO_PKG_VERSION_MAJOR")
    );
    let info = HostInfo::new(
        "Offline validation",
        VENDOR,
        "https://github.com/robhanlon22/rsAirwindows",
        env!("CARGO_PKG_VERSION_MAJOR"),
    )?;
    Ok(Instance::new(
        |()| Requests::default(),
        |_| Default::default(),
        &entry,
        id,
        &info,
    )?)
}

fn change(time: u32, id: ClapId, value: f64) -> ParamValueEvent {
    ParamValueEvent::new(time, id, Pckn::match_all(), value)
}

fn ports(handle: &PluginMainThreadHandle<'_>) {
    let ports = handle
        .get_extension::<PluginAudioPorts>()
        .expect("missing audio ports");
    let mut buffer = AudioPortInfoBuffer::new();
    for input in [true, false] {
        assert_eq!(ports.count(handle, input), 1);
        let port = ports
            .get(handle, 0, input, &mut buffer)
            .expect("missing main port");
        assert_eq!(port.channel_count, 2);
        assert_eq!(port.port_type, Some(AudioPortType::STEREO));
        assert_eq!(port.in_place_pair, Some(ClapId::new(0)));
        assert!(
            port.flags
                .contains(AudioPortFlags::IS_MAIN | AudioPortFlags::SUPPORTS_64BITS)
        );
    }
}

fn controls(instance: &mut Instance, desc: &Metadata) -> Result<(), Box<dyn Error>> {
    let handle = instance.plugin_handle();
    ports(&handle);
    let params = handle
        .get_extension::<PluginParams>()
        .ok_or("missing params")?;
    let state = handle
        .get_extension::<PluginState>()
        .ok_or("missing state")?;
    let count = desc.params.len();
    assert_eq!(params.count(&handle) as usize, count + 1);
    let mut saved = Vec::new();
    state.save(&handle, &mut saved)?;
    let mut info = ParamInfoBuffer::new();
    let mut changes = Vec::new();
    for i in 0..=count {
        let param = params
            .get_info(&handle, i as u32, &mut info)
            .ok_or("missing control")?;
        let (id, name, default) = if i == count {
            (BYPASS, "Bypass", 0.)
        } else {
            let p = &desc.params[i];
            let value = f64::from(p.default);
            (ClapId::new(i as u32), p.name, p.host_value(value))
        };
        let steps = desc.menu_steps(i);
        assert_eq!(param.id, id);
        assert_eq!(param.name, name.as_bytes());
        let host_value = |x| desc.params.get(i).map_or(x, |p| p.host_value(x));
        assert_eq!(param.min_value, host_value(0.));
        assert_eq!(param.max_value, host_value(1.));
        assert_eq!(param.default_value, default);
        assert_eq!(params.get_value(&handle, id), Some(default));
        assert_eq!(param.flags.contains(ParamInfoFlags::IS_BYPASS), i == count);
        assert_eq!(
            param.flags.contains(ParamInfoFlags::IS_AUTOMATABLE),
            desc.setup_parameter() != Some(i)
        );
        assert_eq!(
            param.flags.contains(ParamInfoFlags::IS_STEPPED),
            steps != 0 || i == count
        );
        assert_eq!(param.flags.contains(ParamInfoFlags::IS_ENUM), steps != 0);
        let mut buffer = [0u8; 256];
        let values = (0..=steps.max(1)).map(|choice| {
            if steps == 0 {
                host_value(choice as f64)
            } else {
                choice as f64
            }
        });
        for value in values.chain([default]) {
            let text = params.value_to_text(&handle, id, value, &mut buffer)?;
            let expected = if id == BYPASS {
                if value == 0.0 { "Off" } else { "On" }.to_owned()
            } else if let Some(menu) = desc.menu(i) {
                menu.labels[value as usize].to_owned()
            } else {
                let x = desc.params[i]
                    .normalize_host_value(value)
                    .ok_or("invalid plain value")?;
                format!(
                    "{}{}{}",
                    desc.display(i, f64::from(x as f32)),
                    desc.unit_separator(i),
                    desc.unit(i)
                )
            };
            assert_eq!(std::str::from_utf8(text)?, expected, "{} {name}", desc.name);
            let label = CString::new(text)?;
            let restored = params
                .text_to_value(&handle, id, &label)
                .unwrap_or_else(|| panic!("{} {name} {label:?}", desc.name));
            if steps != 0 || id == BYPASS {
                assert_eq!(restored, value, "{} {name} {label:?}", desc.name);
            } else {
                // Quantized scales can have several positions with the same label.
                let again = params.value_to_text(&handle, id, restored, &mut buffer)?;
                assert_eq!(again, label.as_bytes(), "{} {name} {label:?}", desc.name);
            }
        }
        changes.push(change(
            0,
            id,
            if default == param.min_value {
                param.max_value
            } else {
                param.min_value
            },
        ));
    }

    params.flush(
        &mut instance.inactive_plugin_handle().expect("inactive"),
        &InputEvents::from_buffer(&changes),
        &mut OutputEvents::void(),
    );
    let handle = instance.plugin_handle();
    for event in &changes {
        let id = event.param_id().expect("global control");
        assert_eq!(
            params.get_value(&handle, id),
            Some(event.value()),
            "{} {id:?}",
            desc.name
        );
    }
    let mut edited = Vec::new();
    state.save(&handle, &mut edited)?;
    assert_ne!(edited, saved);
    state.load(&handle, &mut saved.as_slice())?;
    let mut restored = Vec::new();
    state.save(&handle, &mut restored)?;
    assert_eq!(restored, saved, "CLAP preset round trip");
    Ok(())
}

/// Check the CLAP catalog and preset round trip, then render a short block.
///
/// # Errors
/// Returns an error when loading or communicating with a native library fails.
///
/// # Panics
/// Panics on a mismatch between the native interface and the catalog.
pub fn check_controls(desc: &Metadata) -> Result<(), Box<dyn Error>> {
    let path = crate::binary(desc, "clap", "clap")?;
    let mut instance = open(&path, desc)?;
    controls(&mut instance, desc)?;
    render::probe(&mut instance)
}

/// Compare a trusted local CLAP plug-in with its Rust kernel at each rate.
///
/// # Errors
/// Returns an error when loading, configuring or rendering the plug-in fails.
///
/// # Panics
/// Panics on a host contract, latency or sample mismatch.
pub fn check_bundle(root: &Path, desc: &Descriptor, rates: &[u32]) -> Result<(), Box<dyn Error>> {
    let path = root.join(format!("{}.clap", desc.plugin_name()));
    let mut instance = open(&path, desc)?;
    controls(&mut instance, desc)?;
    render::check(&mut instance, desc, rates)
}
