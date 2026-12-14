//! Generic host controls for parameters and the final bypass switch.

use std::ffi::c_char;
use std::ptr;

use airwindows_dsp::Descriptor;
use vst3::Class;
use vst3::Steinberg::Vst::{
    IComponentHandler, IEditController, IEditControllerTrait, ParameterInfo,
    ParameterInfo_::ParameterFlags_::{kCanAutomate, kIsBypass, kIsList},
    String128, TChar,
};
use vst3::Steinberg::{
    FUnknown, IBStream, IPlugView, IPluginBaseTrait, kInvalidArgument, kNotImplemented,
    kResultFalse, kResultOk, tresult,
};

use crate::{state::State, wide};

pub(crate) struct Controller {
    state: State,
}

impl Controller {
    pub(crate) fn new(desc: &'static Descriptor) -> Self {
        Self {
            state: State::new(desc),
        }
    }

    fn parameter_info(&self, index: i32) -> Option<ParameterInfo> {
        let index = usize::try_from(index).ok()?;
        if index >= self.state.len() {
            return None;
        }
        let (title, default, step_count, flags) = match self.state.desc.params.get(index) {
            Some(param) => {
                let steps = self.state.desc.menu_steps(index) as i32;
                (
                    param.name,
                    param.default,
                    steps,
                    if steps > 0 {
                        kCanAutomate | kIsList
                    } else {
                        kCanAutomate
                    },
                )
            }
            None => ("Bypass", 0.0, 1, kCanAutomate | kIsBypass),
        };
        Some(ParameterInfo {
            id: index as u32,
            title: wide(title),
            shortTitle: wide(title),
            units: wide(self.state.desc.unit(index)),
            stepCount: step_count,
            defaultNormalizedValue: f64::from(default),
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
            self.state.desc.parse_display(id as usize, text)
        }
    }

    fn plain(&self, id: u32, value: f64) -> f64 {
        if id as usize >= self.state.len() || !value.is_finite() {
            return 0.0;
        }
        if id == self.state.bypass_id() {
            return f64::from(value >= 0.5);
        }
        self.state
            .desc
            .menu_index(id as usize, value)
            .map_or_else(|| value.clamp(0.0, 1.0), |index| index as f64)
    }

    fn normalized(&self, id: u32, value: f64) -> f64 {
        if id as usize >= self.state.len() || !value.is_finite() {
            return 0.0;
        }
        if id == self.state.bypass_id() {
            return f64::from(value >= 0.5);
        }
        match self.state.desc.menu_steps(id as usize) {
            0 => value.clamp(0.0, 1.0),
            steps => (value.round() / steps as f64).clamp(0.0, 1.0),
        }
    }
}

impl Class for Controller {
    type Interfaces = (IEditController,);
}

impl IPluginBaseTrait for Controller {
    unsafe fn initialize(&self, _: *mut FUnknown) -> tresult {
        kResultOk
    }
    unsafe fn terminate(&self) -> tresult {
        kResultOk
    }
}

impl IEditControllerTrait for Controller {
    unsafe fn setComponentState(&self, stream: *mut IBStream) -> tresult {
        // SAFETY: Forward the borrowed host stream only for this callback.
        unsafe { self.state.load(stream) }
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
            wide(&self.state.desc.display(id as usize, value))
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
        for (i, byte) in buf.iter_mut().enumerate() {
            // SAFETY: VST3 supplies a NUL-terminated string. Stop at its NUL
            // even when a host passes less than a full String128.
            let ch = unsafe { text.add(i).read() };
            if ch == 0 {
                let Ok(s) = std::str::from_utf8(&buf[..i]) else {
                    return kResultFalse;
                };
                let Some(result) = self.parse(id, s) else {
                    return kResultFalse;
                };
                // SAFETY: The host supplies space for one f64.
                unsafe { out.write(result) };
                return kResultOk;
            }
            if ch > 127 {
                return kResultFalse;
            }
            *byte = ch as u8;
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
        f64::from(self.state.get(id))
    }
    unsafe fn setParamNormalized(&self, id: u32, value: f64) -> tresult {
        self.state.set(id, value)
    }
    unsafe fn setComponentHandler(&self, _: *mut IComponentHandler) -> tresult {
        kResultOk
    }

    // Let the DAW provide its stock controls, as for the upstream effects.
    unsafe fn createView(&self, _: *const c_char) -> *mut IPlugView {
        ptr::null_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_dsp::CATALOG;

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
    fn plain_menu_values_are_indices_and_match_displayed_choices() {
        for desc in CATALOG {
            let controller = Controller::new(desc);
            for i in 0..desc.params.len() {
                let steps = desc.menu_steps(i);
                if steps == 0 {
                    assert_eq!(controller.normalized(i as u32, 0.25), 0.25);
                    continue;
                }
                for index in 0..=steps {
                    let x = controller.normalized(i as u32, index as f64);
                    assert_eq!(x, index as f64 / steps as f64, "{}", desc.name);
                    assert_eq!(controller.plain(i as u32, x), index as f64, "{}", desc.name);
                }
            }
            let bypass = controller.state.bypass_id();
            assert_eq!(controller.plain(bypass, 0.4999), 0.0);
            assert_eq!(controller.normalized(bypass, 0.5), 1.0);
        }
    }
}
