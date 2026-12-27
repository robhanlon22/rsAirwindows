use airwindows_dsp::Metadata;
use airwindows_host_kit::Window;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use clack_extensions::params::PluginParams;
use clack_extensions::{
    gui::{AspectRatioStrategy, GuiApiType, GuiConfiguration, GuiSize, PluginGui},
    timer::PluginTimer,
};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use clack_host::{
    events::{
        event_types::{ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent},
        io::EventBuffer,
    },
    prelude::*,
};

pub(crate) fn check_view(desc: &Metadata) -> Result<(), Box<dyn std::error::Error>> {
    let path = crate::binary(desc, "clap", "clap")?;
    let mut instance = super::open(&path, desc)?;
    #[cfg(windows)]
    airwindows_host_kit::verify_mapping(&path, true)?;
    let timers = instance.access_handler(Clone::clone);
    let handle = instance.plugin_handle();
    let gui = handle
        .get_extension::<PluginGui>()
        .ok_or("missing CLAP GUI")?;
    #[cfg(any(target_os = "macos", target_os = "linux"))]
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
        assert!(gui.can_resize(&handle));
        let hints = gui.get_resize_hints(&handle).expect("resize hints");
        assert!(hints.can_resize_horizontally && hints.can_resize_vertically);
        assert!(matches!(hints.strategy, AspectRatioStrategy::Disregard));
        let natural = gui.get_size(&handle).ok_or("CLAP editor size")?;
        #[cfg(not(target_os = "macos"))]
        {
            gui.set_size(
                &handle,
                GuiSize {
                    width: 320,
                    height: 720,
                },
            )?;
            for (factor, w, h) in [(1.25, 400, 900), (1.25, 400, 900), (1., 320, 720)] {
                gui.set_scale(&handle, factor)?;
                let size = gui.get_size(&handle).ok_or("scaled editor size")?;
                assert_eq!((size.width, size.height), (w, h));
            }
            gui.set_size(&handle, natural)?;
        }
        let mut parent = Window::new(natural.width.try_into()?, natural.height.try_into()?)?;
        // SAFETY: The native parent lives through gui.destroy.
        unsafe {
            gui.set_parent(&handle, parent.clap())?;
        }
        #[cfg(target_os = "macos")]
        crate::editor::hidden(parent.parent());
        gui.show(&handle)?;
        parent.verify_child()?;
        for (w, h) in crate::editor_sizes(desc) {
            let request = GuiSize {
                width: w.into(),
                height: h.into(),
            };
            let size = gui.adjust_size(&handle, request).expect("adjust");
            assert_eq!(size, request);
            gui.set_size(&handle, size)?;
            parent.resize_and_verify(w, h)?;
            assert_eq!(gui.get_size(&handle), Some(request));
        }
        super::render::probe_blocks(&mut instance, 16)?;
        let handle = instance.plugin_handle();
        if let Some(id) = timers.active() {
            handle
                .get_extension::<PluginTimer>()
                .ok_or("missing CLAP timer")?
                .on_timer(&handle, id);
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Some(parameter) = crate::gesture_id(desc, _pass) {
            let id = ClapId::new(parameter);
            let before = params.get_value(&handle, id);
            let mut buffer = EventBuffer::new();
            #[cfg(target_os = "linux")]
            let timer = handle.get_extension::<PluginTimer>().expect("editor timer");
            let mut flush = || {
                #[cfg(target_os = "linux")]
                timer.on_timer(
                    &instance.plugin_handle(),
                    timers.active().expect("active timer"),
                );
                params.flush(
                    &mut instance.inactive_plugin_handle().expect("inactive"),
                    &InputEvents::empty(),
                    &mut buffer.as_output(),
                );
                (
                    buffer.len() as usize,
                    !buffer.is_empty()
                        && buffer[buffer.len() as usize - 1]
                            .as_event::<ParamGestureEndEvent>()
                            .is_some(),
                )
            };
            #[cfg(target_os = "macos")]
            {
                crate::editor::fader(parent.parent());
                flush();
            }
            #[cfg(target_os = "linux")]
            {
                parent.drag((46, 268), (46, 227), _pass, &mut flush)?;
            }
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
        gui.hide(&handle)?;
        #[cfg(target_os = "macos")]
        crate::editor::hidden(parent.parent());
        gui.destroy(&handle);
        timers.verify(false)?;
        parent.detached()?;
    }
    Ok(())
}
