use super::*;
use std::rc::Rc;

#[derive(Default)]
struct Counts {
    idle: Cell<usize>,
    event: Cell<Option<(u32, f32)>>,
    resized: Cell<(u32, u32)>,
    dropped: Cell<bool>,
}
struct Test(Rc<Counts>);

impl Editor for Test {
    fn show(&self) -> bool {
        true
    }
    fn poll(&self) {
        self.0.idle.set(self.0.idle.get() + 1);
    }
    fn resize(&self, w: u32, h: u32) -> bool {
        if w < 50 {
            return false;
        }
        self.0.resized.set((w, h));
        true
    }
}
impl Controls for Test {
    fn control(&self, port: u32, value: f32) {
        self.0.event.set(Some((port, value)));
    }
}

impl Drop for Test {
    fn drop(&mut self) {
        self.0.dropped.set(true);
    }
}

#[test]
fn missing_features_and_invalid_host_calls_are_rejected() {
    let mut out = null_mut();
    // SAFETY: Null handles and missing features explicitly test the guards.
    unsafe {
        assert!(open::<Test>(null(), &raw mut out, 100, 100, |_, _| panic!()).is_none());
        assert!(out.is_null());
        assert!(extension::<Test>(null()).is_null());
        assert!(extension::<Test>(c"urn:unknown".as_ptr()).is_null());
        assert_ne!(idle::<Test>(null_mut()), 0);
        assert_ne!(resize::<Test>(null_mut(), 1, 1), 0);
        close::<Test>(null_mut());
    }
}

#[test]
#[ignore = "needs an X11 server"]
fn x11_widget_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    // SAFETY: A supported extension URI returns a static table of the
    // matching type. Check both the table and its callback before opening.
    let (poll, configure) = unsafe {
        let idle = extension::<Test>(LV2_UI__idleInterface.as_ptr().cast())
            .cast::<LV2UI_Idle_Interface>()
            .as_ref()
            .ok_or("missing idle interface")?;
        let resize = extension::<Test>(LV2_UI__resize.as_ptr().cast())
            .cast::<LV2UI_Resize>()
            .as_ref()
            .ok_or("missing resize interface")?;
        (idle.idle.ok_or("idle")?, resize.ui_resize.ok_or("resize")?)
    };
    let (connection, screen) = x11rb::connect(None)?;
    let root = connection.setup().roots[screen].root;
    let parent = connection.generate_id()?;
    connection
        .create_window(
            COPY_DEPTH_FROM_PARENT,
            parent,
            root,
            0,
            0,
            640,
            400,
            0,
            WindowClass::INPUT_OUTPUT,
            COPY_FROM_PARENT,
            &CreateWindowAux::new(),
        )?
        .check()?;
    connection.map_window(parent)?.check()?;
    let feature = LV2_Feature {
        URI: LV2_UI__parent.as_ptr().cast(),
        data: parent as usize as *mut _,
    };
    let list = [&raw const feature, null()];
    let counts = Rc::new(Counts::default());
    let mut out = null_mut();
    // SAFETY: The live parent and table outlast both callbacks and cleanup.
    let handle = unsafe {
        open(list.as_ptr(), &raw mut out, 320, 160, |window, touch| {
            assert!(matches!(window.as_raw(), RawWindowHandle::Xcb(_)));
            assert!(touch.is_none());
            Some(Test(Rc::clone(&counts)))
        })
    }
    .ok_or("failed to create widget")?;
    let id = out as usize as u32;
    assert_eq!(connection.query_tree(parent)?.reply()?.children, [id]);
    // SAFETY: All callbacks use the original live Test widget on its UI thread.
    unsafe {
        assert_eq!(poll(handle), 0);
        let value = -2.5_f32;
        let data = (&raw const value).cast();
        port_event::<Test>(handle, 4, 4, 0, data);
        port_event::<Test>(handle, 5, 4, 1, data);
        port_event::<Test>(handle, 5, 3, 0, data);
        port_event::<Test>(handle, 5, 4, 0, null());
        let invalid = f32::NAN;
        port_event::<Test>(handle, 5, 4, 0, (&raw const invalid).cast());
        assert_eq!(counts.event.get(), Some((4, -2.5)));
        assert_eq!(configure(handle, 400, 200), 0);
        for w in [-1, 0, 40, 65536] {
            assert_ne!(configure(handle, w, 300), 0);
        }
    }
    let geometry = connection.get_geometry(id)?.reply()?;
    assert_eq!((geometry.width, geometry.height), (400, 200));
    assert_eq!(counts.resized.get(), (400, 200));
    assert_eq!(counts.idle.get(), 1);
    // SAFETY: Return the original allocation once, after all callbacks.
    unsafe { close::<Test>(handle) };
    assert!(counts.dropped.get());
    Ok(())
}
