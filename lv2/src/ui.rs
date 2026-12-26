//! Bind the 13 native console desks to the host's X11 parent and port events.
use super::{EDITORS, FIRST, PREFIX, normalized, plain, plugin::Plugin};
use airwindows_dsp::Metadata;
use airwindows_editor::EDITOR;
use airwindows_lv2_core::{instance, ui};
use airwindows_panel::{Edit, Feed, Panel, Size, View};
use lv2_sys::{
    LV2_Feature, LV2UI_Controller, LV2UI_Descriptor, LV2UI_Handle, LV2UI_Widget,
    LV2UI_Write_Function,
};
use std::{
    ffi::{CStr, c_char},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::{null, null_mut},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering::Relaxed},
    },
};

struct Console {
    view: Box<dyn View>,
    desc: &'static Metadata,
    values: Arc<[AtomicU32]>,
}

impl ui::Editor for Console {
    fn show(&self) -> bool {
        self.view.visible(true)
    }
    fn poll(&self) {
        self.view.poll();
    }
    fn resize(&self, width: u32, height: u32) -> bool {
        let size = Size { width, height };
        (EDITOR.size)(self.desc).fit(size) == size && self.view.resize(size)
    }
}

impl ui::Controls for Console {
    fn control(&self, port: u32, value: f32) {
        if let Some(i) = (port as usize).checked_sub(FIRST)
            && let Some(value) = normalized(self.desc, i, value)
        {
            self.values[i].store(value.to_bits(), Relaxed);
        }
    }
}

unsafe extern "C" fn open(
    registration: *const LV2UI_Descriptor,
    uri: *const c_char,
    _: *const c_char,
    write: LV2UI_Write_Function,
    controller: LV2UI_Controller,
    out: *mut LV2UI_Widget,
    features: *const *const LV2_Feature,
) -> LV2UI_Handle {
    catch_unwind(AssertUnwindSafe(|| {
        let write = write?;
        // SAFETY: The host borrows the UI descriptor through the open call.
        let editor = unsafe { registration.as_ref() }?.URI;
        if uri.is_null() || editor.is_null() || out.is_null() {
            return None;
        }
        // SAFETY: Both URIs are host-provided C strings valid for this call.
        let (uri, editor) = unsafe { (CStr::from_ptr(uri), CStr::from_ptr(editor)) };
        let name = uri.to_str().ok()?.strip_prefix(PREFIX)?;
        if editor.to_bytes().strip_suffix(b"-ui") != Some(uri.to_bytes())
            || !airwindows_catalog::entries().any(|e| e.has_editor() && e.metadata.name == name)
        {
            return None;
        }
        // SAFETY: Only a matching console URI can reach instance-access.
        // The host keeps that same-process LV2 instance alive throughout the UI lifetime.
        let plugin = unsafe { instance::<Plugin>(features) }?;
        let desc = &plugin.desc.metadata;
        if desc.name != name {
            return None;
        }
        let size = (EDITOR.size)(desc);
        let values = Arc::clone(&plugin.values);
        let panel = Panel {
            desc,
            value: Box::new(move |i| f32::from_bits(values[i].load(Relaxed))),
            reader: Feed::subscribe(plugin.feed.as_ref()),
        };
        let changes = Arc::clone(&plugin.values);
        let notify = |touch: Option<lv2_sys::LV2UI_Touch>| {
            Rc::new(move |edit| {
                match edit {
                    Edit::Set(i, v) => {
                        changes[i].store(v.to_bits(), Relaxed);
                        let value = plain(&desc.params[i], v);
                        // SAFETY: UI notifications run on the host UI thread. Protocol
                        // zero lends the float for this synchronous write only.
                        unsafe {
                            write(
                                controller,
                                (FIRST + i) as u32,
                                4,
                                0,
                                (&raw const value).cast(),
                            );
                        }
                    }
                    Edit::Begin(i) | Edit::End(i) => {
                        if let Some(t) = touch
                            && let Some(f) = t.touch
                        {
                            // SAFETY: The touch feature is live until UI cleanup.
                            unsafe {
                                f(t.handle, (FIRST + i) as u32, matches!(edit, Edit::Begin(_)));
                            }
                        }
                    }
                    _ => {}
                }
            })
        };
        // SAFETY: The UI thread lends an X11 parent, widget slot and optional host features.
        unsafe {
            ui::open(features, out, size.width, size.height, |parent, touch| {
                let view = (EDITOR.open)(parent, size, panel, notify(touch))?;
                Some(Console {
                    view,
                    desc,
                    values: Arc::clone(&plugin.values),
                })
            })
        }
    }))
    .ok()
    .flatten()
    .unwrap_or(null_mut())
}

pub(super) struct Registration(LV2UI_Descriptor);
// SAFETY: Every pointer references a static C string or function.
unsafe impl Sync for Registration {}
impl Registration {
    pub(super) const fn new(uri: &'static CStr) -> Self {
        Self(LV2UI_Descriptor {
            URI: uri.as_ptr(),
            instantiate: Some(open),
            cleanup: Some(ui::close::<Console>),
            port_event: Some(ui::port_event::<Console>),
            extension_data: Some(ui::extension::<Console>),
        })
    }
}

#[unsafe(no_mangle)]
extern "C" fn lv2ui_descriptor(i: u32) -> *const LV2UI_Descriptor {
    EDITORS
        .get(i as usize)
        .map_or(null(), |row| &raw const row.0)
}
