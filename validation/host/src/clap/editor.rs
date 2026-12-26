use airwindows_dsp::Metadata;
use airwindows_host_kit::Window;
#[cfg(target_os = "macos")]
use clack_extensions::params::PluginParams;
use clack_extensions::{
    gui::{GuiApiType, GuiConfiguration, GuiSize, PluginGui},
    timer::PluginTimer,
};
#[cfg(target_os = "macos")]
use clack_host::{
    events::{
        event_types::{ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent},
        io::EventBuffer,
    },
    prelude::*,
};

pub(crate) fn check_view(desc: &Metadata) -> Result<(), Box<dyn std::error::Error>> {
    let mut instance = super::open(&crate::binary(desc, "clap", "clap")?, desc)?;
    let timers = instance.access_handler(Clone::clone);
    let handle = instance.plugin_handle();
    let gui = handle
        .get_extension::<PluginGui>()
        .ok_or("missing CLAP GUI")?;
    #[cfg(target_os = "macos")]
    let params = handle
        .get_extension::<PluginParams>()
        .ok_or("missing CLAP params")?;
    let api = gui.get_preferred_api(&handle).ok_or("no platform GUI")?;
    assert_eq!(
        Some(api.api_type),
        GuiApiType::default_for_current_platform()
    );
    assert!(!api.is_floating);
    assert!(gui.is_api_supported(&handle, api));
    assert!(!gui.is_api_supported(
        &handle,
        GuiConfiguration {
            is_floating: true,
            ..api
        }
    ));
    for _pass in 0..2 {
        let handle = instance.plugin_handle();
        gui.create(&handle, api)?;
        timers.verify(true)?;
        let natural = gui.get_size(&handle).ok_or("CLAP editor size")?;
        let mut parent = Window::new(natural.width.try_into()?, natural.height.try_into()?)?;
        // SAFETY: The native parent lives through gui.destroy.
        unsafe {
            gui.set_parent(&handle, parent.clap())?;
        }
        #[cfg(target_os = "macos")]
        crate::editor::hidden(parent.parent());
        gui.show(&handle)?;
        parent.verify_child()?;
        super::render::probe_blocks(&mut instance, 16)?;
        let handle = instance.plugin_handle();
        if let Some(id) = timers.active() {
            handle
                .get_extension::<PluginTimer>()
                .ok_or("missing CLAP timer")?
                .on_timer(&handle, id);
        }
        #[cfg(target_os = "macos")]
        if _pass == 0 {
            let id = ClapId::new(desc.params.len() as u32 - 1);
            let before = params.get_value(&handle, id);
            crate::editor::fader(parent.parent());
            let mut buffer = EventBuffer::new();
            params.flush(
                &mut instance.inactive_plugin_handle().expect("inactive"),
                &InputEvents::empty(),
                &mut buffer.as_output(),
            );
            let handle = instance.plugin_handle();
            assert_eq!(buffer.len(), 3);
            assert!(buffer[0].as_event::<ParamGestureBeginEvent>().is_some());
            let event = buffer[1]
                .as_event::<ParamValueEvent>()
                .expect("fader value");
            assert_eq!(event.param_id(), Some(id));
            assert_eq!(params.get_value(&handle, id), Some(event.value()));
            assert_ne!(before, Some(event.value()));
            assert!(buffer[2].as_event::<ParamGestureEndEvent>().is_some());
        }
        let handle = instance.plugin_handle();
        let size = gui
            .adjust_size(
                &handle,
                GuiSize {
                    width: natural.width * 4 / 5,
                    height: natural.height * 4 / 5,
                },
            )
            .expect("adjust");
        gui.set_size(&handle, size)?;
        parent.resize_and_verify(size.width.try_into()?, size.height.try_into()?)?;
        gui.hide(&handle)?;
        #[cfg(target_os = "macos")]
        crate::editor::hidden(parent.parent());
        gui.destroy(&handle);
        timers.verify(false)?;
        parent.detached()?;
    }
    Ok(())
}
