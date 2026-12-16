//! Keep the module mapped until the last COM interface has been released.
use super::{ComPtr, IPluginFactory, c_void, null};
use libloading::Library;
use std::io;
use std::path::Path;

type Exit = unsafe extern "system" fn() -> bool;

struct Entered {
    exit: Option<Exit>,
    _image: Library,
}

impl Entered {
    fn finish(&mut self) -> bool {
        self.exit.take().is_none_or(|exit| {
            // SAFETY: The image owning this function pointer is still mapped.
            // Take the hook once to pair it with the successful bundleEntry.
            unsafe { exit() }
        })
    }
}

impl Drop for Entered {
    fn drop(&mut self) {
        self.finish();
    }
}

pub(super) struct Module {
    // Struct fields drop in declaration order. The factory must go first.
    pub(super) factory: ComPtr<IPluginFactory>,
    entry: Entered,
}

impl Module {
    pub(super) fn load(path: &Path) -> io::Result<Self> {
        let context = |e: libloading::Error| io::Error::other(format!("{}: {e}", path.display()));
        // SAFETY: The test runner loads only trusted, locally built plug-ins.
        let image = unsafe { Library::new(path) }.map_err(context)?;
        // SAFETY: These are the macOS VST3 entry points exported by the
        // adapter. The copied pointers remain private to this image's lifetime.
        let (enter, exit, get) = unsafe {
            (
                *image
                    .get::<unsafe extern "system" fn(*const c_void) -> bool>(b"bundleEntry")
                    .map_err(context)?,
                *image.get::<Exit>(b"bundleExit").map_err(context)?,
                *image
                    .get::<unsafe extern "system" fn() -> *mut IPluginFactory>(b"GetPluginFactory")
                    .map_err(context)?,
            )
        };
        // SAFETY: Our adapter never dereferences the optional bundle handle.
        if !unsafe { enter(null()) } {
            return Err(io::Error::other(format!(
                "{}: bundleEntry failed",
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

    pub(super) fn close(mut self) -> bool {
        drop(self.factory);
        self.entry.finish()
    }
}
