# airwindows-host-kit

The rsAirwindows projects use this crate to test a plug-in from the host
side. A test opens a local binary, exercises its public interface, and
unloads it. The product supplies the expected IDs, controls, audio,
saved state, and editor behavior. The host kit runs in the test process.

## Load a VST3 module

1. Pass the path to the native binary inside a trusted VST3 bundle to
   [`Module::load`](src/module.rs). Loading executes native code. The
   module must support the test host’s null handle and allow initialization
   and shutdown on the calling thread.
2. Use `Module::factory()` to create the component and controller. Keep the
   module alive while any interface or callback can still enter it.
3. Detach the editor and release every interface you obtained, including
   streams and factory clones. Call `Module::close()` to check the exit
   hook’s result. On early return or unwinding, the module also releases
   its factory before it calls the exit hook.

## Exercise a native editor

Enable the `native` feature for an AppKit, Win32, or X11 parent. Create a
`Window` with positive dimensions and keep it alive through detach.
The parent checks geometry and presentation. Choose an area of the editor
that should change, then feed the plug-in a signal that changes it.
[`ClapTimers` and `Vst3Frame`](src/timers.rs) check the host callbacks
used while an editor is attached.

On Windows, [`verify_mapping`](src/win.rs) checks whether the DLL is
still mapped. On macOS, [`DesktopBundles::check`](src/bundles.rs) reads
the staged desktop product’s property lists with `plutil`. Supply
expected identifiers, subtypes, factories, and build number independently
of the packager. Pass a controller class to check the app and its embedded
AUv3 extension too.

Run `cargo test --locked -p airwindows-host-kit --features native` from
the workspace root. For a real plug-in, follow the
[packaged plug-in checks](../CONTRIBUTING.md#test-the-packaged-plug-ins).

The VST3 loader comes from the rsAirwindows validation host. The native
parents adapt the [rsMeter test windows](https://github.com/robhanlon22/rsMeter/tree/47fbe0b/validation/src)
under their [MIT license](LICENSE).
