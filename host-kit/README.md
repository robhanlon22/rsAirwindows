# Native validation host

Use `Module` with trusted, locally built VST3 binaries. Release the last
controller, component, stream and factory reference before unloading.
Calling `close` reports the exit hook result. Early returns and unwinding
release the factory before running that hook automatically.

The `native` feature provides a test parent for AppKit, Win32 or X11.
Keep the parent alive through detach. Each product chooses the editor size,
the X11 readback region and the audio block used to change those pixels.
The parent checks child geometry and presentation. Each product still
tests its own ABI, parameters, state, sound and editor behavior.

On macOS the same feature provides `DesktopBundles::check`. Pass the host's
expected product identifiers and release number, independently of the
packager. It reads the installed metadata with `plutil`, checking property
types, AU factories and versions as well as bundle identifiers. Provide the
controller class to require both the app and its embedded AUv3.

The module loader comes from the rsAirwindows validation host. The native
parents adapt the [rsMeter test windows](https://github.com/robhanlon22/rsMeter/tree/47fbe0b/validation/src)
under their [MIT license](LICENSE).
