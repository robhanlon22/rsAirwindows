//! Keep the module mapped until the last COM interface has been released.
use libloading::Library;
use std::io;
use std::path::Path;
#[cfg(not(windows))]
use std::{ffi::c_void, ptr::null};
use vst3::{ComPtr, Steinberg::IPluginFactory};

#[cfg(windows)]
type Enter = unsafe extern "system" fn() -> bool;
#[cfg(not(windows))]
type Enter = unsafe extern "system" fn(*const c_void) -> bool;
#[cfg(target_os = "macos")]
const HOOKS: (&[u8], &[u8]) = (b"bundleEntry", b"bundleExit");
#[cfg(windows)]
const HOOKS: (&[u8], &[u8]) = (b"InitDll", b"ExitDll");
#[cfg(target_os = "linux")]
const HOOKS: (&[u8], &[u8]) = (b"ModuleEntry", b"ModuleExit");

type Exit = unsafe extern "system" fn() -> bool;

struct Entered {
    exit: Option<Exit>,
    _image: Library,
}

impl Entered {
    fn finish(&mut self) -> bool {
        self.exit.take().is_none_or(|exit| {
            // SAFETY: The image owning this function pointer is still mapped.
            // Take the hook once to pair it with the successful module initialization.
            unsafe { exit() }
        })
    }
}

impl Drop for Entered {
    fn drop(&mut self) {
        self.finish();
    }
}

/// A loaded VST3 test fixture. Its factory is dropped before the exit hook runs.
pub struct Module {
    // Struct fields drop in declaration order. The factory must go first.
    factory: ComPtr<IPluginFactory>,
    entry: Entered,
}

impl std::fmt::Debug for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Module").finish_non_exhaustive()
    }
}

impl Module {
    /// Enter a trusted VST3 image and acquire its factory.
    ///
    /// # Safety
    /// The image must implement the native VST3 ABI, accept the test host's null
    /// module handle and be safe to initialize and unload on this thread. Release
    /// every derived COM interface (including factory clones) before drop or close.
    ///
    /// # Errors
    /// Returns a load, symbol lookup, module entry or factory initialization failure.
    pub unsafe fn load(path: &Path) -> io::Result<Self> {
        let context = |e: libloading::Error| io::Error::other(format!("{}: {e}", path.display()));
        // SAFETY: The test runner loads only trusted, locally built plug-ins.
        let image = unsafe { Library::new(path) }.map_err(context)?;
        // SAFETY: These are the native VST3 entry points exported by the
        // adapter. The copied pointers remain private to this image's lifetime.
        let (enter, exit, get) = unsafe {
            (
                *image.get::<Enter>(HOOKS.0).map_err(context)?,
                *image.get::<Exit>(HOOKS.1).map_err(context)?,
                *image
                    .get::<unsafe extern "system" fn() -> *mut IPluginFactory>(b"GetPluginFactory")
                    .map_err(context)?,
            )
        };
        #[cfg(windows)]
        // SAFETY: InitDll takes no arguments, and the library is still mapped.
        let initialized = unsafe { enter() };
        #[cfg(not(windows))]
        // SAFETY: Our adapter never dereferences the optional module handle.
        let initialized = unsafe { enter(null()) };
        if !initialized {
            return Err(io::Error::other(format!(
                "{}: VST3 module entry failed",
                path.display()
            )));
        }
        let entry = Entered {
            exit: Some(exit),
            _image: image,
        };
        // SAFETY: After entry this factory returns one owned interface.
        let factory = unsafe { ComPtr::from_raw(get()) }
            .ok_or_else(|| io::Error::other(format!("{}: null VST3 factory", path.display())))?;
        Ok(Self { factory, entry })
    }

    /// Borrow the factory. All interfaces it returns must be released before unload.
    pub fn factory(&self) -> &ComPtr<IPluginFactory> {
        &self.factory
    }

    /// Release the factory, exit once, and report the image's exit status.
    #[must_use]
    pub fn close(mut self) -> bool {
        drop(self.factory);
        self.entry.finish()
    }
}
