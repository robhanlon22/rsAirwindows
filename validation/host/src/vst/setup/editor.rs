//! Run a processor and a separately constructed VST3 controller with a real view.
#[cfg(any(target_os = "macos", target_os = "linux"))]
use super::Edit;
use super::{
    ComPtr, ComWrapper, Host, IAudioProcessorTrait, IComponent, IComponentHandler,
    IConnectionPoint, IConnectionPointTrait, IEditController, IEditControllerTrait,
    IHostApplication, IPluginBaseTrait, IPluginFactory, Metadata, Rc, RefCell, class_ids, create,
    kResultOk, null_mut,
};
use crate::vst::{Format, Module, N, process_block};
use airwindows_host_kit::{Vst3Frame, Window};
use vst3::Steinberg::{
    IPlugViewTrait, ViewRect,
    Vst::{IComponentTrait, ProcessModes_, ProcessSetup},
    int32,
};

pub(crate) fn check_view(desc: &Metadata) -> Result<(), Box<dyn std::error::Error>> {
    let path = crate::binary(desc, "vst3", "vst3")?;
    // SAFETY: Only trusted suite binaries are loaded. All derived interfaces
    // are dropped before this module, including on early return.
    let loaded = unsafe { Module::load(&path) }?;
    #[cfg(windows)]
    airwindows_host_kit::verify_mapping(&path, true)?;
    exercise(loaded.factory(), desc);
    assert!(loaded.close());
    Ok(())
}

fn exercise(factory: &ComPtr<IPluginFactory>, desc: &Metadata) {
    let [audio, edit] = class_ids(desc);
    let component = create::<IComponent>(factory, &audio);
    let controller = create::<IEditController>(factory, &edit);
    let host = ComWrapper::new(Host {
        edits: RefCell::default(),
        readings: Rc::default(),
        processor: component.cast().expect("processor"),
        observed: RefCell::default(),
    });
    let context = host
        .as_com_ref::<IHostApplication>()
        .expect("host")
        .as_ptr()
        .cast();
    let handler = host.as_com_ref::<IComponentHandler>().expect("handler");
    let processor = component
        .cast::<IConnectionPoint>()
        .expect("processor link");
    let editor = controller
        .cast::<IConnectionPoint>()
        .expect("controller link");
    // SAFETY: All COM interfaces and the native parent stay live for their
    // respective calls. Release views, links and processor before unloading.
    unsafe {
        assert_eq!(component.initialize(context), kResultOk);
        assert_eq!(controller.initialize(context), kResultOk);
        assert_eq!(processor.connect(editor.as_ptr()), kResultOk);
        assert_eq!(editor.connect(processor.as_ptr()), kResultOk);
        assert_eq!(controller.setComponentHandler(handler.as_ptr()), kResultOk);
        let mut setup = ProcessSetup {
            processMode: ProcessModes_::kOffline as int32,
            symbolicSampleSize: Format::Double.sample_size(),
            maxSamplesPerBlock: N as i32,
            sampleRate: 48000.,
        };
        assert_eq!(host.processor.setupProcessing(&raw mut setup), kResultOk);
        assert_eq!(component.setActive(1), kResultOk);
        assert_eq!(host.processor.setProcessing(1), kResultOk);
        for _pass in 0..2 {
            let view =
                ComPtr::from_raw(controller.createView(c"editor".as_ptr())).expect("IPlugView");
            let platform = Window::PLATFORM;
            let (frame, ptr) = Vst3Frame::create().expect("frame");
            assert_eq!(view.setFrame(ptr.as_ptr()), kResultOk);
            assert_eq!(view.isPlatformTypeSupported(platform), kResultOk);
            let mut rect = ViewRect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            assert_eq!(view.getSize(&raw mut rect), kResultOk);
            #[cfg(not(target_os = "macos"))]
            {
                use vst3::Steinberg::{
                    IPlugViewContentScaleSupport, IPlugViewContentScaleSupportTrait,
                };
                let dpi = view
                    .cast::<IPlugViewContentScaleSupport>()
                    .expect("host scaling");
                let mut strip = ViewRect {
                    left: 0,
                    top: 0,
                    right: 320,
                    bottom: 720,
                };
                assert_eq!(view.onSize(&raw mut strip), kResultOk);
                for (factor, w, h) in [(1.25, 400, 900), (1.25, 400, 900), (1., 320, 720)] {
                    assert_eq!(dpi.setContentScaleFactor(factor), kResultOk);
                    assert_eq!(view.getSize(&raw mut strip), kResultOk);
                    assert_eq!((strip.right, strip.bottom), (w, h));
                }
                assert_eq!(view.onSize(&raw mut rect), kResultOk);
            }
            let mut parent = Window::new(
                rect.right.try_into().expect("width"),
                rect.bottom.try_into().expect("height"),
            )
            .expect("parent");
            assert_eq!(view.attached(parent.ptr(), platform), kResultOk);
            parent.verify_child().expect("attached editor");
            frame.check(true).expect("attached timer");
            assert_eq!(view.canResize(), kResultOk);
            for (w, h) in crate::editor_sizes(desc) {
                rect.right = w.into();
                rect.bottom = h.into();
                assert_eq!(view.checkSizeConstraint(&raw mut rect), kResultOk);
                assert_eq!((rect.right, rect.bottom), (w.into(), h.into()));
                assert_eq!(view.onSize(&raw mut rect), kResultOk);
                parent.resize_and_verify(w, h).expect("resized editor");
                assert_eq!(view.getSize(&raw mut rect), kResultOk);
                assert_eq!((rect.right, rect.bottom), (w.into(), h.into()));
            }
            let previous = host.readings.get();
            for _ in 0..16 {
                let output = process_block(
                    &host.processor,
                    Format::Double,
                    None,
                    [0.125; N],
                    [-0.25; N],
                )
                .expect("render");
                assert!(output.iter().flatten().all(|x| x.is_finite()));
            }
            // Pump native messages and drain X11 polls while the first reading
            // travels back over the host's processor/controller connection.
            let metered = !matches!(desc.name, "ConsoleR" | "ConsoleRMono");
            let start = std::time::Instant::now();
            loop {
                parent.verify_child().expect("visible editor");
                frame.check(true).expect("editor timer");
                if !metered || host.readings.get() > previous || start.elapsed().as_secs() >= 5 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            assert_eq!(host.readings.get() > previous, metered, "meter link");
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            if let Some(id) = crate::gesture_id(desc, _pass) {
                let before = controller.getParamNormalized(id);
                #[cfg(target_os = "macos")]
                crate::editor::fader(parent.parent());
                #[cfg(target_os = "linux")]
                parent
                    .drag((46, 268), (46, 227), _pass, || {
                        frame.check(true).expect("poll gesture");
                        let edits = host.edits.borrow();
                        (edits.len(), matches!(edits.last(), Some(Edit::End(_))))
                    })
                    .expect("X11 knob drag");
                let current = controller.getParamNormalized(id);
                assert_ne!(before, current);
                let edits = host.edits.take();
                assert_eq!(edits.first(), Some(&Edit::Begin(id)));
                assert_eq!(edits.last(), Some(&Edit::End(id)));
                assert_eq!(edits[edits.len() - 2], Edit::Value(id, current));
            }
            assert_eq!(view.removed(), kResultOk);
            frame.check(false).expect("removed timer");
            assert_eq!(view.setFrame(null_mut()), kResultOk);
            parent.detached().expect("detached editor");
        }
        assert_eq!(host.processor.setProcessing(0), kResultOk);
        assert_eq!(component.setActive(0), kResultOk);
        assert_eq!(editor.disconnect(processor.as_ptr()), kResultOk);
        assert_eq!(processor.disconnect(editor.as_ptr()), kResultOk);
        assert_eq!(controller.setComponentHandler(null_mut()), kResultOk);
        assert_eq!(controller.terminate(), kResultOk);
        assert_eq!(component.terminate(), kResultOk);
    }
}
