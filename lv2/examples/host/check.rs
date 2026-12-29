use airwindows_dsp::Descriptor;
use anyhow::{Context, Result, ensure};
use libloading::Library;
use lv2_sys::{LV2_Descriptor, LV2_Handle, LV2UI_Descriptor};
use std::{
    env,
    ffi::{CStr, CString},
    path::PathBuf,
    ptr::null,
};

#[path = "window.rs"]
mod window;

type Discover = unsafe extern "C" fn(u32) -> *const LV2_Descriptor;
type Editor = unsafe extern "C" fn(u32) -> *const LV2UI_Descriptor;

pub(super) fn run() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let bundle = PathBuf::from(args.next().context("LV2 bundle path")?).canonicalize()?;
    let gui = match args.next() {
        Some(arg) if arg == "--gui" && args.next().is_none() => true,
        None => false,
        Some(_) => anyhow::bail!("expected LV2 bundle path and optional --gui"),
    };
    let mut parent = gui
        .then(|| airwindows_host_kit::Window::new(1024, 768))
        .transpose()?;
    let path = CString::new(format!("{}/", bundle.display()))?;
    // SAFETY: The caller selects a trusted locally built module. Both tables and
    // their function pointers are borrowed until all handles have been cleaned up.
    let lib = unsafe { Library::new(bundle.join("rsAirwindows.so")) }?;
    // SAFETY: These are the two published LV2 entry points with their native ABI.
    let (discover, ui) = unsafe {
        (
            lib.get::<Discover>(b"lv2_descriptor\0")?,
            lib.get::<Editor>(b"lv2ui_descriptor\0")?,
        )
    };
    let mut count = 0;
    let mut editors = 0;
    for entry in airwindows_catalog::entries() {
        let d = airwindows_processors::find(entry.metadata.name)
            .context("linked kernel")?
            .descriptor();
        let uri = format!("https://github.com/robhanlon22/rsAirwindows#{}", d.name);
        // SAFETY: A non-null result and its URI are static until library unload.
        let api = unsafe { discover(count).as_ref() }.context("missing descriptor")?;
        ensure!(!api.URI.is_null());
        // SAFETY: This registered URI is a NUL-terminated string.
        let actual = unsafe { CStr::from_ptr(api.URI) };
        ensure!(
            actual.to_bytes() == uri.as_bytes(),
            "wrong descriptor {uri}"
        );
        let test = |rate, n| {
            render(api, &path, d, rate, n).with_context(|| format!("{} at {rate} Hz", d.name))
        };
        test(48_000., 257)?;
        if matches!(
            d.name,
            "PurestGain" | "Mackity" | "ToTape6" | "ConsoleX2Pre" | "ClipOnly3" | "Meltdown"
        ) {
            for rate in [44_100., 47_999.5, 88_200., 96_000., 192_000.] {
                test(rate, 16_387)?;
            }
        }
        if entry.has_editor() {
            // SAFETY: A non-null UI descriptor belongs to this loaded library.
            let view = unsafe { ui(editors).as_ref() }.context("missing UI")?;
            ensure!(!view.URI.is_null());
            // SAFETY: Checked the pointer to the descriptor's static URI.
            let editor_uri = unsafe { CStr::from_ptr(view.URI) };
            ensure!(editor_uri.to_bytes() == format!("{uri}-ui").as_bytes());
            if let Some(parent) = &mut parent {
                let instance = Instance::new(api, &path, 48_000.)?;
                window::check(parent, &instance, view, &path, d)
                    .with_context(|| format!("{} editor", d.name))?;
            }
            editors += 1;
        }
        count += 1;
    }
    ensure!(count == 565 && editors == 13);
    // SAFETY: LV2 returns a null pointer past the end of each table.
    ensure!(unsafe { discover(count).is_null() && ui(editors).is_null() });
    println!(
        "{}-bit LV2 host verified {count} processors and {editors} UI descriptors",
        usize::BITS
    );
    if gui {
        println!("Attached, resized, detached and reopened all {editors} X11 console editors.");
    }
    Ok(())
}

struct Instance<'a> {
    api: &'a LV2_Descriptor,
    handle: LV2_Handle,
}

impl<'a> Instance<'a> {
    fn new(api: &'a LV2_Descriptor, path: &CStr, rate: f64) -> Result<Self> {
        let features = [null()];
        let create = api.instantiate.context("instantiate")?;
        ensure!(api.cleanup.is_some());
        // SAFETY: The path and null-terminated feature array outlive instantiation.
        let handle = unsafe { create(api, rate, path.as_ptr(), features.as_ptr()) };
        ensure!(!handle.is_null(), "instantiation failed");
        Ok(Self { api, handle })
    }
}

impl Drop for Instance<'_> {
    fn drop(&mut self) {
        if let Some(cleanup) = self.api.cleanup {
            // SAFETY: This is the original handle, returned exactly once.
            unsafe { cleanup(self.handle) };
        }
    }
}

fn render(api: &LV2_Descriptor, path: &CStr, d: &Descriptor, rate: f64, n: usize) -> Result<()> {
    let connect = api.connect_port.context("connect_port")?;
    let activate = api.activate.context("activate")?;
    let process = api.run.context("run")?;
    let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
    let mut controls: Vec<_> = d
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if let Some((lo, hi, _)) = p.lv2_range() {
                (f64::from(p.default) * (hi - lo) + lo) as f32
            } else if d.menu(i).is_some() {
                p.numeric(f64::from(p.default)) as f32
            } else {
                p.default
            }
        })
        .collect();
    controls.extend([1., -1.]);
    let input: [Vec<f32>; 2] = std::array::from_fn(|ch| {
        (0..n)
            .map(|i| ((i * (ch + 3)) % 257) as f32 / 1024. - 0.125)
            .collect()
    });
    let mut signal = input.clone();
    let p = Instance::new(api, path, rate)?;
    let enabled = params.len();
    let latency = enabled + 1;
    // SAFETY: All ports retain the same allocations until the last render. Both
    // planes can be read and written in-place and contain n samples.
    unsafe {
        for (i, plane) in signal.iter_mut().enumerate() {
            let data = plane.as_mut_ptr().cast();
            connect(p.handle, i as u32, data);
            connect(p.handle, i as u32 + 2, data);
        }
        for (i, port) in controls.iter_mut().enumerate() {
            connect(p.handle, i as u32 + 4, (&raw mut *port).cast());
        }
        activate(p.handle);
        process(p.handle, 0);
    }
    let delay = || d.configured_latency(rate, |i| params[i]);
    ensure!(controls[latency] == delay() as f32, "zero-frame latency");
    let mut kernel = (d.activate)(rate);
    kernel.reset();
    for edited in [false, true] {
        if edited {
            // Drive a second block through the same handles. Change controls in
            // host units, including a different choice on each ordinary menu.
            // Keep setup changes for the next activation.
            for (i, param) in d.params.iter().enumerate() {
                if d.setup_parameter() == Some(i) {
                    continue;
                }
                let value = if let Some(menu) = d.menu(i) {
                    ((controls[i] as usize + 1) % menu.labels.len()) as f32
                } else {
                    let x = if param.default >= 0.5 { 0.25 } else { 0.75 };
                    let x = x + (i % 8) as f64 / 64.;
                    if let Some((lo, hi, _)) = param.lv2_range() {
                        (x * (hi - lo) + lo) as f32
                    } else {
                        x as f32
                    }
                };
                controls[i] = value;
                params[i] = if d.menu(i).is_some() {
                    d.menu_value(i, value as usize).context("menu index")? as f32
                } else if let Some((lo, hi, _)) = param.lv2_range() {
                    ((f64::from(value) - lo) / (hi - lo)) as f32
                } else {
                    value
                };
            }
            for (out, source) in signal.iter_mut().zip(&input) {
                out.copy_from_slice(source);
            }
        }
        // SAFETY: The original connected data is still live.
        unsafe { process(p.handle, n as u32) };
        let [mut l, mut r] = input
            .each_ref()
            .map(|plane| plane.iter().copied().map(f64::from).collect::<Vec<_>>());
        kernel.process_f32(rate, &params, &mut l, &mut r);
        for (got, expected) in signal.iter().zip([l, r]) {
            for (i, (&a, b)) in got.iter().zip(expected).enumerate() {
                let b = b as f32;
                let b = if b.is_normal() { b } else { 0. };
                ensure!(a == b, "edited={edited} sample {i}: {a} vs {b}");
            }
        }
    }
    // Initial bypass is fully dry. Exercise every setup latency and a fresh
    // activation with the same connected storage.
    controls[enabled] = 0.;
    let setup = d.setup_parameter();
    let choices = setup.map_or(1, |i| d.menu_steps(i) + 1);
    for choice in 0..choices {
        if let Some(i) = setup {
            params[i] = d.menu_value(i, choice).context("setup value")? as f32;
            controls[i] = choice as f32;
        }
        let delay = d.configured_latency(rate, |i| params[i]) as usize;
        for (out, source) in signal.iter_mut().zip(&input) {
            out.copy_from_slice(source);
        }
        // SAFETY: The suite has no deactivate callback. Re-activate resets the
        // processor before the next fully connected block.
        unsafe {
            if let Some(stop) = api.deactivate {
                stop(p.handle);
            }
            activate(p.handle);
            process(p.handle, n as u32);
        }
        ensure!(
            controls[latency] == delay as f32,
            "latency after setup change"
        );
        for (out, source) in signal.iter().zip(&input) {
            for (i, &sample) in out.iter().enumerate() {
                let expected = i.checked_sub(delay).map_or(0., |j| source[j]);
                ensure!(sample == expected, "bypass {i}: {sample} vs {expected}");
            }
        }
    }
    Ok(())
}
