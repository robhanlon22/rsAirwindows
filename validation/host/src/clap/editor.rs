use crate::editor::{HostWindow, Result};
use airwindows_dsp::Metadata;
use clack_extensions::{
    gui::{GuiApiType, GuiConfiguration, GuiSize, PluginGui, Window},
    params::PluginParams,
};
use clack_host::{
    events::{
        event_types::{ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent},
        io::EventBuffer,
    },
    prelude::*,
};
use objc2_foundation::NSSize;

pub(crate) fn check_view(desc: &Metadata) -> Result<()> {
    let mut instance = super::open(&crate::binary(desc, "clap", "clap")?, desc)?;
    let handle = instance.plugin_handle();
    let gui = handle
        .get_extension::<PluginGui>()
        .ok_or("missing CLAP GUI")?;
    let params = handle
        .get_extension::<PluginParams>()
        .ok_or("missing CLAP params")?;
    let api = GuiConfiguration {
        api_type: GuiApiType::COCOA,
        is_floating: false,
    };
    assert!(gui.is_api_supported(&handle, api));
    assert!(!gui.is_api_supported(
        &handle,
        GuiConfiguration {
            is_floating: true,
            ..api
        }
    ));
    for pass in 0..2 {
        let handle = instance.plugin_handle();
        gui.create(&handle, api)?;
        let natural = gui.get_size(&handle).ok_or("CLAP editor size")?;
        let parent = HostWindow::new(
            NSSize::new(f64::from(natural.width), f64::from(natural.height)),
            None,
        );
        // SAFETY: The retained NSView lives through gui.destroy.
        unsafe {
            gui.set_parent(&handle, Window::from_cocoa_nsview(parent.handle()))?;
        }
        parent.child(false);
        gui.show(&handle)?;
        parent.child(true);
        super::render::probe_blocks(&mut instance, 16)?;
        let handle = instance.plugin_handle();
        if pass == 0 {
            let id = ClapId::new(desc.params.len() as u32 - 1);
            let before = params.get_value(&handle, id);
            parent.fader();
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
        parent.resize(size.width, size.height);
        parent.child(true);
        gui.hide(&handle)?;
        parent.child(false);
        gui.destroy(&handle);
        parent.detached();
    }
    Ok(())
}
