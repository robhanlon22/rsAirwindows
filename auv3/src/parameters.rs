//! AU addresses are descriptor indices. Values are normalized, with the
//! processor's own conversions handling menus, readouts and text edits.
use super::{session::Session, unit::Unit};
use airwindows_panel::Edit;
use block2::RcBlock;
use objc2::rc::{Retained, Weak};
use objc2_audio_toolbox::{
    AUAudioUnit, AUParameter, AUParameterAutomationEventType as Action, AUParameterTree,
    AudioUnitParameterOptions as Flags, AudioUnitParameterUnit as Units,
};
use objc2_foundation::{NSArray, NSString};
use std::{
    ptr::{self, NonNull},
    sync::Arc,
};

fn index(parameter: NonNull<AUParameter>) -> usize {
    // SAFETY: AudioToolbox passes a live tree parameter to each callback.
    unsafe { parameter.as_ref().address() as usize }
}

pub(super) fn tree(session: &Arc<Session>, unit: &Unit) -> Retained<AUParameterTree> {
    let desc = session.desc;
    let setup = desc.setup_parameter();
    let mut children = Vec::with_capacity(desc.params.len());
    for (i, p) in desc.params.iter().enumerate() {
        let mut flags =
            Flags::Flag_IsReadable | Flags::Flag_IsWritable | Flags::Flag_ValuesHaveStrings;
        if setup == Some(i) {
            flags |= Flags::Flag_NonRealTime;
        } else if desc.menu(i).is_none() {
            flags |= Flags::Flag_CanRamp;
        }
        // SAFETY: Each address and identifier is unique. The new parameter
        // is private until its parent tree is installed.
        let child = unsafe {
            let param = AUParameterTree::createParameterWithIdentifier_name_address_min_max_unit_unitName_flags_valueStrings_dependentParameters(
                &NSString::from_str(&format!("p{i}")), &NSString::from_str(p.name),
                i as u64, 0., 1., Units::Generic, None, flags, None, None,
            );
            param.setValue(session.value(i));
            param.into_super()
        };
        children.push(child);
    }
    // SAFETY: The array contains only initialized parameter nodes.
    let tree = unsafe {
        AUParameterTree::createTreeWithChildren(&NSArray::from_retained_slice(&children))
    };
    // Keep the session reachable from a retained parameter, without an AU
    // retain cycle. Only a non-real-time setup change sends a KVO notification.
    let owner = Weak::new(unit);
    let s = Arc::clone(session);
    let observe = RcBlock::new(move |param: NonNull<AUParameter>, value: f32| {
        let i = index(param);
        let before = (setup == Some(i)).then(|| s.latency());
        s.banks.latest().set(i, value);
        if before.is_some_and(|latency| latency != s.latency())
            && let Some(unit) = owner.load()
        {
            unit.timing_changed();
        }
    });
    let s = Arc::clone(session);
    let provide = RcBlock::new(move |param: NonNull<AUParameter>| s.value(index(param)));
    let s = Arc::clone(session);
    let string = RcBlock::new(move |param: NonNull<AUParameter>, x: *const f32| {
        let i = index(param);
        // SAFETY: The optional value is borrowed from the host for this call.
        let value = unsafe { x.as_ref() }.copied().unwrap_or_else(|| s.value(i));
        let label = format!(
            "{}{}{}",
            desc.display(i, f64::from(value)),
            desc.unit_separator(i),
            desc.unit(i)
        );
        let text = NSString::from_str(&label);
        // SAFETY: The host receives a +0 autoreleased NSString.
        NonNull::new(Retained::autorelease_return(text)).expect("owned string")
    });
    let s = Arc::clone(session);
    let parse = RcBlock::new(
        move |param: NonNull<AUParameter>, text: NonNull<NSString>| {
            let i = index(param);
            // SAFETY: AudioToolbox lends the string for this callback.
            let text = unsafe { text.as_ref() }.to_string();
            desc.parse_display(i, &text)
                .map_or_else(|| s.value(i), |v| v as f32)
        },
    );
    // SAFETY: The tree copies each block. All captured state is owned.
    unsafe {
        tree.setImplementorValueObserver(RcBlock::as_ptr(&observe));
        tree.setImplementorValueProvider(RcBlock::as_ptr(&provide));
        tree.setImplementorStringFromValueCallback(RcBlock::as_ptr(&string));
        tree.setImplementorValueFromStringCallback(RcBlock::as_ptr(&parse));
    }
    tree
}

pub(super) fn send(unit: &AUAudioUnit, session: &Session, edit: Edit) {
    let (i, action, value) = match edit {
        Edit::Begin(i) => (i, Action::Touch, session.value(i)),
        Edit::Set(i, value) => (i, Action::Value, value),
        Edit::End(i) => (i, Action::Release, session.value(i)),
        _ => return,
    };
    // SAFETY: Retain the current parameter for the synchronous notification.
    // No editor or engine lock is held during a call back into the host.
    unsafe {
        if let Some(p) = unit
            .parameterTree()
            .and_then(|t| t.parameterWithAddress(i as u64))
        {
            p.setValue_originator_atHostTime_eventType(value, ptr::null_mut(), 0, action);
        }
    }
}
