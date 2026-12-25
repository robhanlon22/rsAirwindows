//! Keep the three unsafe callbacks in the adapter. Clack's export macro
//! emits an unsafe-code allowance, which the effect crates forbid.
use crate::Adapter;
use airwindows_dsp::Descriptor;
pub use clack_plugin::entry::EntryDescriptor;
use clack_plugin::{
    entry::{EntryHolder, SinglePluginEntry},
    utils::ClapVersion,
};
use std::ffi::{c_char, c_void};

/// Clack factory and initialization count local to one cdylib.
pub type Holder<B> = EntryHolder<SinglePluginEntry<Adapter<B>>>;

/// The one descriptor and factory declared by the effect.
pub trait EffectBinding: Sized + 'static {
    /// DSP and parameter definition.
    const DESCRIPTOR: &'static Descriptor;
    /// Only the console binaries supply a native editor.
    const EDITOR: Option<airwindows_panel::Factory> = None;
    /// Library-local entry storage.
    fn holder() -> &'static Holder<Self>;
}

/// Construct the static CLAP entry point.
#[must_use]
pub const fn descriptor<B: EffectBinding>() -> EntryDescriptor {
    unsafe extern "C" fn init<B: EffectBinding>(path: *const c_char) -> bool {
        // SAFETY: The CLAP host initializes the entry with a live C path
        // before querying factories. Clack tracks nested initializations.
        unsafe { B::holder().init(path) }
    }
    unsafe extern "C" fn deinit<B: EffectBinding>() {
        // SAFETY: CLAP pairs this with init after releasing its instances.
        unsafe { B::holder().de_init() }
    }
    unsafe extern "C" fn factory<B: EffectBinding>(id: *const c_char) -> *const c_void {
        // SAFETY: CLAP supplies a null-terminated ID between init and deinit.
        unsafe { B::holder().get_factory(id) }
    }
    EntryDescriptor {
        clap_version: ClapVersion::CURRENT.to_raw(),
        init: Some(init::<B>),
        deinit: Some(deinit::<B>),
        get_factory: Some(factory::<B>),
    }
}
