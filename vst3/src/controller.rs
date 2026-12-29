//! Generic host controls for parameters and the final bypass switch.

use std::ffi::c_char;
use std::ptr;

use airwindows_dsp::Metadata;
use vst3::Steinberg::Vst::{
    IComponentHandler, IConnectionPoint, IConnectionPointTrait, IEditController,
    IEditControllerTrait, IHostApplication, IMessage, ParameterInfo,
    ParameterInfo_::ParameterFlags_::{kCanAutomate, kIsBypass, kIsList},
    String128, TChar,
};
use vst3::Steinberg::{
    FUnknown, IBStream, IPlugView, IPluginBaseTrait, kInvalidArgument, kNotImplemented,
    kResultFalse, kResultOk, tresult,
};
use vst3::{Class, ComRef};

use crate::{
    setup::Connection,
    state::{State, choice, from_kernel, to_kernel},
    wide,
};

use airwindows_panel::{Factory, Feed};
use std::{rc::Rc, sync::Arc};

pub(crate) struct Controller {
    state: Arc<State>,
    connection: Rc<Connection>,
    editor: Option<Factory>,
    feed: Option<Arc<Feed>>,
}

impl Controller {
    #[cfg(test)]
    pub(crate) fn new(desc: &'static Metadata) -> Self {
        Self::with_editor(desc, None)
    }

    pub(crate) fn with_editor(desc: &'static Metadata, editor: Option<Factory>) -> Self {
        Self {
            state: Arc::new(State::new(desc)),
            connection: Rc::new(Connection::default()),
            editor,
            feed: Factory::stream(editor, desc),
        }
    }

    // The controller lives on the host UI thread. Never call back into the
    // host from the audio processor, or with the handler slot borrowed.
    fn update(&self, edit: bool, change: impl FnOnce(&State) -> tresult) -> tresult {
        let Some(index) = self.state.desc.setup_parameter() else {
            return change(&self.state);
        };
        // Setup latency is independent of the host sample rate.
        let previous = self.state.normalized(index as u32);
        let before = self.state.latency(44_100.0);
        let result = change(&self.state);
        if result == kResultOk && self.state.latency(44_100.0) != before {
            // A preset was already loaded by the component. Only a new
            // controller edit needs to reach it before the latency query.
            if edit && !self.connection.publish(self.state.get(index as u32)) {
                self.state.set(index as u32, previous);
                return kResultFalse;
            }
            self.connection.restart();
        }
        result
    }

    fn parameter_info(&self, index: i32) -> Option<ParameterInfo> {
        let index = usize::try_from(index).ok()?;
        if index >= self.state.len() {
            return None;
        }
        let (title, short_title, default, step_count, flags) =
            match self.state.desc.params.get(index) {
                Some(param) => {
                    let steps = self.state.desc.menu_steps(index) as i32;
                    (
                        param.name,
                        param.short_name,
                        param.default,
                        steps,
                        if self.state.desc.setup_parameter() == Some(index) {
                            kIsList
                        } else if steps > 0 {
                            kCanAutomate | kIsList
                        } else {
                            kCanAutomate
                        },
                    )
                }
                None => ("Bypass", "Bypass", 0.0, 1, kCanAutomate | kIsBypass),
            };
        Some(ParameterInfo {
            id: index as u32,
            title: wide(title),
            shortTitle: wide(short_title),
            units: wide(self.state.desc.unit(index)),
            stepCount: step_count,
            defaultNormalizedValue: from_kernel(self.state.desc, index, f64::from(default)),
            unitId: 0,
            flags,
        })
    }

    fn parse(&self, id: u32, text: &str) -> Option<f64> {
        let text = text.trim();
        if id == self.state.bypass_id() {
            match text {
                "On" | "1" => Some(1.0),
                "Off" | "0" => Some(0.0),
                _ => None,
            }
        } else {
            self.state
                .desc
                .parse_display(id as usize, text)
                .map(|x| from_kernel(self.state.desc, id as usize, x))
        }
    }

    fn plain(&self, id: u32, value: f64) -> f64 {
        if id as usize >= self.state.len() || !value.is_finite() {
            return 0.0;
        }
        if id == self.state.bypass_id() {
            return f64::from(value >= 0.5);
        }
        let index = id as usize;
        let steps = self.state.desc.menu_steps(index);
        if steps == 0 {
            self.state.desc.params[index].numeric(value)
        } else {
            choice(steps, value) as f64
        }
    }

    fn normalized(&self, id: u32, value: f64) -> f64 {
        if id as usize >= self.state.len() || !value.is_finite() {
            return 0.0;
        }
        if id == self.state.bypass_id() {
            return f64::from(value >= 0.5);
        }
        let index = id as usize;
        let steps = self.state.desc.menu_steps(index);
        if steps == 0 {
            self.state.desc.params[index].normalize_numeric(value)
        } else {
            (value.round() / steps as f64).clamp(0., 1.)
        }
    }
}

impl Class for Controller {
    type Interfaces = (IEditController, IConnectionPoint);
}

impl IConnectionPointTrait for Controller {
    unsafe fn connect(&self, other: *mut IConnectionPoint) -> tresult {
        if self.state.desc.setup_parameter().is_none() && self.editor.is_none() {
            return kResultOk;
        }
        // SAFETY: The host supplies a live connection for this call.
        let Some(peer) = (unsafe { ComRef::from_raw(other) }) else {
            return kInvalidArgument;
        };
        self.connection.connect(peer.to_com_ptr())
    }

    unsafe fn disconnect(&self, other: *mut IConnectionPoint) -> tresult {
        if self.state.desc.setup_parameter().is_some() || self.editor.is_some() {
            return self.connection.disconnect(other);
        }
        kResultOk
    }

    unsafe fn notify(&self, message: *mut IMessage) -> tresult {
        // SAFETY: The sender owns the message during notify.
        let Some(message) = (unsafe { ComRef::from_raw(message) }) else {
            return kInvalidArgument;
        };
        let Some(feed) = &self.feed else {
            return kResultFalse;
        };
        crate::setup::meter::receive(feed, message)
    }
}

impl IPluginBaseTrait for Controller {
    unsafe fn initialize(&self, context: *mut FUnknown) -> tresult {
        if self.state.desc.setup_parameter().is_some() || self.editor.is_some() {
            // SAFETY: The borrowed host context is live during initialize.
            let context = unsafe { ComRef::from_raw(context) };
            self.connection
                .initialize(context.and_then(|c| c.cast::<IHostApplication>()));
        }
        kResultOk
    }
    unsafe fn terminate(&self) -> tresult {
        self.connection.terminate();
        kResultOk
    }
}

impl IEditControllerTrait for Controller {
    unsafe fn setComponentState(&self, stream: *mut IBStream) -> tresult {
        // SAFETY: Forward the borrowed host stream only for this callback.
        self.update(false, |state| unsafe { state.load(stream) })
    }

    // This generic controller has no extra UI state to save.
    unsafe fn setState(&self, _: *mut IBStream) -> tresult {
        kNotImplemented
    }
    unsafe fn getState(&self, _: *mut IBStream) -> tresult {
        kNotImplemented
    }

    unsafe fn getParameterCount(&self) -> i32 {
        self.state.len() as i32
    }

    unsafe fn getParameterInfo(&self, index: i32, info: *mut ParameterInfo) -> tresult {
        let Some(param) = self.parameter_info(index) else {
            return kInvalidArgument;
        };
        if info.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: The host provides writable ParameterInfo storage.
        unsafe { info.write(param) };
        kResultOk
    }

    unsafe fn getParamStringByValue(&self, id: u32, value: f64, out: *mut String128) -> tresult {
        if id as usize >= self.state.len() || !value.is_finite() || out.is_null() {
            return kInvalidArgument;
        }
        let text = if id == self.state.bypass_id() {
            wide(if value >= 0.5 { "On" } else { "Off" })
        } else {
            wide(
                &self
                    .state
                    .desc
                    .display(id as usize, to_kernel(self.state.desc, id as usize, value)),
            )
        };
        // SAFETY: VST3 provides storage for 128 UTF-16 code units.
        unsafe { out.write(text) };
        kResultOk
    }

    unsafe fn getParamValueByString(&self, id: u32, text: *mut TChar, out: *mut f64) -> tresult {
        if id as usize >= self.state.len() || text.is_null() || out.is_null() {
            return kInvalidArgument;
        }
        let mut buf = [0; 128];
        for (i, unit) in buf.iter_mut().enumerate() {
            // SAFETY: VST3 supplies a NUL-terminated string. Stop at its NUL
            // even when a host passes less than a full String128.
            let ch = unsafe { text.add(i).read() };
            if ch == 0 {
                let Ok(s) = String::from_utf16(&buf[..i]) else {
                    return kResultFalse;
                };
                let Some(result) = self.parse(id, &s) else {
                    return kResultFalse;
                };
                // SAFETY: The host supplies space for one f64.
                unsafe { out.write(result) };
                return kResultOk;
            }
            *unit = ch;
        }
        kResultFalse
    }

    unsafe fn normalizedParamToPlain(&self, id: u32, value: f64) -> f64 {
        self.plain(id, value)
    }
    unsafe fn plainParamToNormalized(&self, id: u32, value: f64) -> f64 {
        self.normalized(id, value)
    }
    unsafe fn getParamNormalized(&self, id: u32) -> f64 {
        self.state.normalized(id)
    }
    unsafe fn setParamNormalized(&self, id: u32, value: f64) -> tresult {
        self.update(true, |state| state.set(id, value))
    }
    unsafe fn setComponentHandler(&self, handler: *mut IComponentHandler) -> tresult {
        if self.state.desc.setup_parameter().is_some() || self.editor.is_some() {
            // SAFETY: The host supplies a live interface or null to detach.
            let handler = unsafe { ComRef::from_raw(handler) };
            self.connection.set_handler(handler.map(|h| h.to_com_ptr()));
        }
        kResultOk
    }

    unsafe fn createView(&self, name: *const c_char) -> *mut IPlugView {
        let Some(editor) = self.editor else {
            return ptr::null_mut();
        };
        // SAFETY: VST3 provides a null-terminated name for the requested view.
        if name.is_null() || unsafe { std::ffi::CStr::from_ptr(name) } != c"editor" {
            return ptr::null_mut();
        }
        crate::view::create(
            editor,
            Arc::clone(&self.state),
            Rc::clone(&self.connection),
            self.feed.clone(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_catalog::CATALOG;
    use vst3::Steinberg::Vst::{IComponentHandlerTrait, RestartFlags_::kLatencyChanged};

    #[derive(Default)]
    struct Handler(std::sync::atomic::AtomicU32);

    impl Class for Handler {
        type Interfaces = (IComponentHandler,);
    }

    impl IComponentHandlerTrait for Handler {
        unsafe fn beginEdit(&self, _: u32) -> tresult {
            kNotImplemented
        }
        unsafe fn performEdit(&self, _: u32, _: f64) -> tresult {
            kNotImplemented
        }
        unsafe fn endEdit(&self, _: u32) -> tresult {
            kNotImplemented
        }
        unsafe fn restartComponent(&self, flags: i32) -> tresult {
            if flags == kLatencyChanged {
                self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            kResultOk
        }
    }

    #[test]
    fn disconnected_setup_edit_is_rejected_without_a_stale_restart() {
        let desc = &airwindows_validation::fixtures::SETUP_DELAY;
        let controller = Controller::new(desc);
        let id = desc.setup_parameter().unwrap() as u32;
        assert_eq!(controller.parameter_info(id as i32).unwrap().flags, kIsList);
        let handler = vst3::ComWrapper::new(Handler::default());
        let ptr = handler.to_com_ptr::<IComponentHandler>().unwrap();
        // SAFETY: The local COM wrapper remains live through terminate.
        unsafe {
            controller.setComponentHandler(ptr.as_ptr());
            assert_eq!(controller.setParamNormalized(0, 0.0), kResultOk);
            assert_eq!(controller.setParamNormalized(id, 0.66), kResultOk);
            assert_eq!(controller.setParamNormalized(id, 0.0), kResultFalse);
            assert_eq!(controller.setParamNormalized(id, 1.0), kResultFalse);
            assert_eq!(controller.getParamNormalized(id), 2. / 3.);
            controller.terminate();
            controller.setParamNormalized(id, 0.0);
        }
        assert_eq!(handler.0.load(std::sync::atomic::Ordering::Relaxed), 0);
    }

    #[test]
    fn parameter_edits_accept_utf16_and_reject_malformed_text() {
        let desc = CATALOG.iter().find(|d| d.name == "PurestGain").unwrap();
        let controller = Controller::new(desc);
        let mut text = wide::<5>("0\u{202f}dB");
        let mut value = -1.0;
        // SAFETY: Both inputs are NUL-terminated and value is writable throughout.
        unsafe {
            assert_eq!(
                controller.getParamValueByString(0, text.as_mut_ptr(), &raw mut value),
                kResultOk
            );
            assert_eq!(value, 0.5);
            text[1] = 0xd800;
            assert_eq!(
                controller.getParamValueByString(0, text.as_mut_ptr(), &raw mut value),
                kResultFalse
            );
            assert_eq!(value, 0.5);
        }
    }

    #[test]
    fn bypass_follows_controls_and_rejects_unknown_indices_and_text() {
        for desc in CATALOG {
            let controller = Controller::new(desc);
            let bypass = controller.state.bypass_id();
            let index = bypass as i32;
            let info = controller
                .parameter_info(index)
                .expect("bypass is always the last parameter");
            assert_eq!(info.id, bypass);
            assert_eq!(info.flags, kCanAutomate | kIsBypass);
            assert!(controller.parameter_info(-1).is_none());
            assert!(controller.parameter_info(index + 1).is_none());
            assert_eq!(controller.parse(bypass, " On "), Some(1.0));
            assert_eq!(controller.parse(bypass, "0"), Some(0.0));
            assert_eq!(controller.parse(bypass, "0.5"), None);
        }
    }

    #[test]
    fn tempo_and_decibels_use_the_units_shown_by_the_host() {
        let controller = |name| Controller::new(CATALOG.iter().find(|d| d.name == name).unwrap());
        let clock = controller("SoftClock3");
        assert_eq!(clock.plain(0, 0.5), 140.);
        assert!((clock.normalized(0, 140.) - 100.5 / 200.99).abs() < 1e-12);
        for (edit, expected) in [(140., 140.), (140.2, 140.), (140.8, 141.)] {
            let x = clock.normalized(0, edit) as f32;
            assert_eq!(clock.plain(0, f64::from(x)), expected);
        }
        let gain = controller("Fracture");
        let amplitude = 10_f64.powf(-6. / 20.);
        assert!((gain.plain(2, amplitude) + 6.).abs() < 1e-10);
        assert!((gain.normalized(2, -6.) - amplitude).abs() < 1e-10);
        let mute = gain.plain(2, 0.);
        assert!(mute.is_finite() && mute < -120.);
        assert_eq!(gain.normalized(2, mute), 0.);
    }

    #[test]
    fn plain_menu_index_can_select_a_narrow_bin() {
        use airwindows_dsp::{Menu, Parameter};

        const MENU: Menu = Menu::with_selector(&["Low", "Mid", "High"], |x, _| {
            usize::from(x >= 0.8) + usize::from(x >= 0.9)
        });
        const DESC: Metadata =
            Metadata::stereo("Example", &[Parameter::new("Mode", 0.0).menu(MENU)]);
        let controller = Controller::new(&DESC);
        assert_eq!(controller.plain(0, 0.5), 1.0);
        let mid = controller.normalized(0, 1.0);
        assert_eq!(controller.plain(0, mid), 1.0);
        assert_eq!(DESC.display(0, to_kernel(&DESC, 0, mid)), "Mid");
    }

    #[test]
    fn plain_menu_values_are_indices_and_match_displayed_choices() {
        for desc in CATALOG {
            let controller = Controller::new(desc);
            for i in 0..desc.params.len() {
                let steps = desc.menu_steps(i);
                if steps == 0 {
                    let plain = controller.plain(i as u32, 0.25);
                    let x = controller.normalized(i as u32, plain);
                    assert!(
                        (controller.plain(i as u32, x) - plain).abs() < 1e-7,
                        "{} {}",
                        desc.name,
                        i
                    );
                    continue;
                }
                for index in 0..=steps {
                    let x = controller.normalized(i as u32, index as f64);
                    assert_eq!(x, index as f64 / steps as f64);
                    assert_eq!(controller.plain(i as u32, x), index as f64, "{}", desc.name);
                    let kernel = to_kernel(desc, i, x);
                    assert_eq!(desc.menu_index(i, kernel), Some(index));
                    assert_eq!(
                        controller.parse(i as u32, &desc.display(i, kernel)),
                        Some(x)
                    );
                    for boundary in [index as f64 / (steps + 1) as f64, x] {
                        for value in [boundary.next_down(), boundary, boundary.next_up()] {
                            let expected =
                                (value * (steps + 1) as f64).floor().clamp(0., steps as f64);
                            assert_eq!(controller.plain(i as u32, value), expected);
                            controller.state.set(i as u32, value);
                            assert_eq!(
                                desc.menu_index(i, f64::from(controller.state.get(i as u32))),
                                Some(expected as usize)
                            );
                        }
                    }
                }
            }
            let bypass = controller.state.bypass_id();
            assert_eq!(controller.plain(bypass, 0.4999), 0.0);
            assert_eq!(controller.normalized(bypass, 0.5), 1.0);
        }
    }
}
