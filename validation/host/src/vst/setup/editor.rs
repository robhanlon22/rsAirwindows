//! Run a processor and a separately constructed VST3 controller with a real view.
use super::{
    ComPtr, ComWrapper, Edit, Host, IAudioProcessorTrait, IComponent, IComponentHandler,
    IConnectionPoint, IConnectionPointTrait, IEditController, IEditControllerTrait,
    IHostApplication, IPluginBaseTrait, IPluginFactory, Metadata, Rc, RefCell, class_ids, create,
    kResultOk, null_mut,
};
use crate::editor::{HostWindow, Result};
use crate::vst::{Format, Module, N, process_block};
use objc2_foundation::NSSize;
use vst3::Steinberg::{
    IPlugViewTrait, ViewRect,
    Vst::{IComponentTrait, ProcessModes_, ProcessSetup},
};

pub(crate) fn check_view(desc: &Metadata) -> Result<()> {
    // SAFETY: Only trusted suite binaries are loaded. All derived interfaces
    // are dropped before this module, including on early return.
    let loaded = unsafe { Module::load(&crate::binary(desc, "vst3", "vst3")?) }?;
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
    // SAFETY: All COM interfaces and the AppKit parent stay live for their
    // respective calls. Release views, links and processor before unloading.
    unsafe {
        assert_eq!(component.initialize(context), kResultOk);
        assert_eq!(controller.initialize(context), kResultOk);
        assert_eq!(processor.connect(editor.as_ptr()), kResultOk);
        assert_eq!(editor.connect(processor.as_ptr()), kResultOk);
        assert_eq!(controller.setComponentHandler(handler.as_ptr()), kResultOk);
        let mut setup = ProcessSetup {
            processMode: ProcessModes_::kOffline as i32,
            symbolicSampleSize: Format::Double.sample_size(),
            maxSamplesPerBlock: N as i32,
            sampleRate: 48000.,
        };
        assert_eq!(host.processor.setupProcessing(&raw mut setup), kResultOk);
        assert_eq!(component.setActive(1), kResultOk);
        assert_eq!(host.processor.setProcessing(1), kResultOk);
        for pass in 0..2 {
            let view =
                ComPtr::from_raw(controller.createView(c"editor".as_ptr())).expect("IPlugView");
            let platform = c"NSView".as_ptr();
            assert_eq!(view.isPlatformTypeSupported(platform), kResultOk);
            let mut rect = ViewRect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            assert_eq!(view.getSize(&raw mut rect), kResultOk);
            let parent = HostWindow::new(
                NSSize::new(f64::from(rect.right), f64::from(rect.bottom)),
                None,
            );
            assert_eq!(view.attached(parent.handle(), platform), kResultOk);
            parent.child(true);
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
            parent.pump();
            let metered = !matches!(desc.name, "ConsoleR" | "ConsoleRMono");
            assert_eq!(host.readings.get() > previous, metered, "meter link");
            if pass == 0 {
                let id = desc.params.len() as u32 - 1;
                let before = controller.getParamNormalized(id);
                parent.fader();
                let current = controller.getParamNormalized(id);
                assert_ne!(before, current);
                let edits = host.edits.take();
                assert_eq!(edits.first(), Some(&Edit::Begin(id)));
                assert_eq!(edits.last(), Some(&Edit::End(id)));
                assert_eq!(edits[edits.len() - 2], Edit::Value(id, current));
            }
            rect.right = rect.right * 4 / 5;
            rect.bottom = rect.bottom * 4 / 5;
            assert_eq!(view.checkSizeConstraint(&raw mut rect), kResultOk);
            assert_eq!(view.onSize(&raw mut rect), kResultOk);
            parent.resize(rect.right as u32, rect.bottom as u32);
            parent.child(true);
            assert_eq!(view.removed(), kResultOk);
            parent.detached();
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
