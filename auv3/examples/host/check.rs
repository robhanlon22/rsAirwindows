use airwindows_dsp::{Descriptor, Metadata};
use airwindows_host_kit::Window;
#[path = "bundle.rs"]
mod bundle;
#[path = "presets.rs"]
mod presets;
#[path = "registry.rs"]
mod registry;
#[path = "window.rs"]
mod window;
use anyhow::{Context, Result, anyhow, ensure};
use block2::RcBlock;
use objc2::{
    AnyThread, MainThreadMarker, msg_send,
    rc::{Retained, autoreleasepool},
    runtime::ProtocolObject,
};
use objc2_app_kit::NSApplication;
use objc2_audio_toolbox::{
    AUAudioUnit, AUAudioUnitFactory, AudioComponentDescription, AudioUnitRenderActionFlags as Flags,
};
use objc2_avf_audio::AVAudioFormat;
use objc2_core_audio_kit::AUViewController;
use objc2_core_audio_types::{AudioBuffer, AudioBufferList, AudioTimeStamp, AudioTimeStampFlags};
use objc2_foundation::NSError;
use std::ptr::{NonNull, null_mut};

const N: usize = 257;

fn subtype(desc: &Metadata) -> u32 {
    let mut key = u64::from_be_bytes(desc.key);
    for byte in b".AUv3" {
        key = (key ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut code = [0; 4];
    for c in code.iter_mut().rev() {
        *c = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"[(key % 36) as usize];
        key /= 36;
    }
    u32::from_be_bytes(code)
}

fn id(desc: &Metadata) -> AudioComponentDescription {
    AudioComponentDescription {
        componentType: u32::from_be_bytes(*b"aufx"),
        componentSubType: subtype(desc),
        componentManufacturer: u32::from_be_bytes(*b"rsAw"),
        componentFlags: 0,
        componentFlagsMask: 0,
    }
}

fn create(
    desc: &Descriptor,
    early: Option<&Window>,
) -> Result<(Retained<AUViewController>, Retained<AUAudioUnit>)> {
    let principal = airwindows_auv3::register();
    // SAFETY: This registered principal class is an AUViewController subclass.
    let controller: Retained<AUViewController> = unsafe { msg_send![principal, new] };
    if let Some(window) = early {
        window.set_controller(Some(&controller));
    }
    // SAFETY: The principal class conforms to AUAudioUnitFactory. Keep the
    // controller alive through the single invocation of the factory.
    let unit = unsafe {
        NonNull::from(&*controller)
            .cast::<ProtocolObject<dyn AUAudioUnitFactory>>()
            .as_ref()
            .createAudioUnitWithComponentDescription_error(id(desc))
    }
    .map_err(|error| anyhow!("factory failed {error:?}"))?;
    Ok((controller, unit))
}

pub(super) fn check() -> Result<()> {
    let main = MainThreadMarker::new().context("main thread")?;
    let mut args = std::env::args_os().skip(1).peekable();
    if args.next_if(|a| a == "--bundle").is_some() {
        let app = args.next().context("supply the AUv3 app path")?;
        bundle::verify(std::path::Path::new(&app))?;
    }
    if args.next_if(|a| a == "--presets").is_some() {
        let root = args
            .next()
            .context("expected the staged presets directory")?;
        NSApplication::sharedApplication(main).finishLaunching();
        return presets::check(std::path::Path::new(&root));
    }
    if args.next_if(|a| a == "--registered").is_some() {
        NSApplication::sharedApplication(main).finishLaunching();
        return registry::verify();
    }
    let mut selected: Vec<_> = args.map(|s| s.to_string_lossy().into_owned()).collect();
    let window = if selected.first().is_some_and(|s| s == "--gui") {
        selected.remove(0);
        Some(Window::new(960, 550)?)
    } else {
        NSApplication::sharedApplication(main).finishLaunching();
        None
    };
    let mut total = 0;
    let mut visible = 0;
    let mut fixed = false;
    ensure!(airwindows_processors::entries().len() == airwindows_catalog::entries().len());
    for (entry, catalog) in airwindows_processors::entries().zip(airwindows_catalog::entries()) {
        let desc = entry.descriptor();
        if !selected.is_empty() && !selected.iter().any(|s| s == desc.name) {
            continue;
        }
        ensure!(catalog.metadata.key == desc.key);
        ensure!(desc.params.len() <= airwindows_catalog::MAX_PARAMETERS);
        let show = window.as_ref().filter(|_| {
            catalog.has_editor()
                || desc.name == "PurestGain"
                || (!fixed && desc.params.is_empty())
                || !selected.is_empty()
        });
        autoreleasepool(|_| {
            let early = visible % 2 != 0;
            let (view, unit) = create(desc, show.filter(|_| early))?;
            if let Some(w) = show {
                window::check(w, &view, early, catalog.has_editor())?;
                visible += 1;
                fixed |= desc.params.is_empty();
            }
            check_state(&unit, desc)?;
            render(&unit, desc, 48_000., 2)?;
            if desc.mono {
                render(&unit, desc, 44_100., 1)?;
            }
            Ok::<_, anyhow::Error>(())
        })
        .with_context(|| format!("checking {}", desc.name))?;
        total += 1;
    }
    ensure!(total > 0 && (selected.is_empty() || total == selected.len()));
    if window.is_some() {
        println!("Attached, resized, detached and reopened {visible} AUv3 editors.");
    }
    println!("Verified {total} AUv3 factories, state dictionaries and public render blocks.");
    Ok(())
}

fn check_state(unit: &AUAudioUnit, desc: &Descriptor) -> Result<()> {
    // SAFETY: The live factory product owns the tree and copies state dictionaries.
    unsafe {
        ensure!(unit.componentDescription().componentSubType == subtype(desc));
        let tree = unit.parameterTree().context("parameter tree")?;
        ensure!(tree.allParameters().count() == desc.params.len());
        for (i, p) in desc.params.iter().enumerate() {
            let param = tree
                .parameterWithAddress(i as u64)
                .context("missing control")?;
            ensure!(param.displayName().to_string() == p.name);
            ensure!(param.value() == p.default, "default {}", p.name);
        }
        let program = unit
            .factoryPresets()
            .and_then(|p| p.firstObject())
            .context("factory preset")?;
        ensure!(program.number() == 0 && program.name().to_string() == desc.name);
        let saved = unit.fullStateForDocument().context("missing state")?;
        if let Some(p) = tree.parameterWithAddress(0) {
            let value = if p.value() > 0.5 { 0. } else { 1. };
            p.setValue(value);
            ensure!(p.value() == value);
        }
        unit.setShouldBypassEffect(true);
        ensure!(unit.shouldBypassEffect() && unit.currentPreset().is_none());
        let edited = unit.fullState().context("edited state")?;
        unit.setCurrentPreset(Some(&program));
        ensure!(!unit.shouldBypassEffect());
        ensure!(unit.currentPreset().is_some_and(|p| p.number() == 0));
        unit.setFullStateForDocument(Some(&edited));
        ensure!(unit.shouldBypassEffect());
        unit.setFullState(Some(&saved));
        ensure!(!unit.shouldBypassEffect());
        if let Some(p) = desc.params.first() {
            ensure!(
                unit.parameterTree()
                    .and_then(|t| t.parameterWithAddress(0))
                    .context("restored control")?
                    .value()
                    == p.default
            );
        }
    }
    Ok(())
}

#[repr(C)]
struct List {
    count: u32,
    buffers: [AudioBuffer; 2],
}

fn render(unit: &AUAudioUnit, desc: &Descriptor, rate: f64, channels: u32) -> Result<()> {
    // SAFETY: Mutate the bus formats only while render resources are released.
    // Both arrays have the single, negotiated bus.
    unsafe {
        for buses in [unit.inputBusses(), unit.outputBusses()] {
            let format = AVAudioFormat::initStandardFormatWithSampleRate_channels(
                AVAudioFormat::alloc(),
                rate,
                channels,
            )
            .context("AVAudioFormat")?;
            let bus = buses.objectAtIndexedSubscript(0);
            let status: Result<(), Retained<NSError>> =
                msg_send![&*bus, setFormat: &*format, error: _];
            status.map_err(|e| anyhow!("setting {rate} Hz format {e:?}"))?;
        }
        unit.setMaximumFramesToRender(N as u32);
        unit.allocateRenderResourcesAndReturnError()
            .map_err(|e| anyhow!("allocation {e:?}"))?;
    }
    let meltdown = desc.name == "Meltdown";
    let input: [[f32; N]; 2] = std::array::from_fn(|ch| {
        std::array::from_fn(|i| {
            if ch >= channels as usize {
                return 0.;
            }
            if meltdown {
                // The left peak follows the first ramp edit. The right
                // peak precedes it and must still govern the last samples.
                return match ch {
                    0 if i == N - 1 => 2.,
                    0 => 0.25,
                    _ if i == N / 2 => -4.,
                    _ => -0.125,
                };
            }
            ((i * (29 + 12 * ch) % 251) as f32 - 125.) / 256.
        })
    });
    let pull = RcBlock::new(
        move |_: NonNull<Flags>,
              _: NonNull<AudioTimeStamp>,
              n: u32,
              _: isize,
              data: NonNull<AudioBufferList>| {
            // SAFETY: The host callback receives the negotiated descriptor count.
            let count = unsafe { data.as_ref() }.mNumberBuffers;
            if n != N as u32 || count != channels {
                return -1;
            }
            // SAFETY: The live list has count buffers and the unit provides n writable samples per plane.
            unsafe {
                let ptr = (&raw mut (*data.as_ptr()).mBuffers).cast::<AudioBuffer>();
                for (i, samples) in input.iter().take(count as usize).enumerate() {
                    let dst = *ptr.add(i);
                    if dst.mData.is_null() || (dst.mDataByteSize as usize) < N * size_of::<f32>() {
                        return -2;
                    }
                    dst.mData
                        .cast::<f32>()
                        .copy_from_nonoverlapping(samples.as_ptr(), N);
                }
            }
            0
        },
    );
    let mut expected = (desc.activate)(rate);
    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    let latency = desc.configured_latency(rate, |i| params[i]);
    let mut delay = airwindows_dsp::bypass::DryDelay::new(latency);
    // SAFETY: The unit, timestamp, pull block and both output descriptors
    // outlive every synchronous call. Inspect each loan before the next pull.
    unsafe {
        ensure!((unit.latency() * rate - f64::from(latency)).abs() < 1e-6);
        if let Some(i) = desc.setup_parameter() {
            let p = unit
                .parameterTree()
                .and_then(|tree| tree.parameterWithAddress(i as u64))
                .context("setup control")?;
            for value in [0., 1., params[i]] {
                p.setValue(value);
                let frames = desc.configured_latency(rate, |_| value);
                ensure!((unit.latency() * rate - f64::from(frames)).abs() < 1e-6);
            }
        }
        let ramp = desc.name == "PurestGain" || meltdown;
        let menus = || {
            (0..desc.params.len())
                .filter(|&i| desc.menu(i).is_some() && Some(i) != desc.setup_parameter())
        };
        let destination = |i: usize| if desc.params[i].default < 0.5 { 1. } else { 0. };
        if ramp || menus().next().is_some() {
            let schedule = unit
                .scheduleParameterBlock()
                .as_ref()
                .context("parameter scheduling")?;
            if meltdown {
                schedule.call((0, 0, 0, 1.));
                params[0] = 1.;
            }
            if ramp {
                schedule.call((N as i64 - 4, 8, 0, 0.75));
                // Start a second ramp on the final frame. Its destination
                // must be available before the first interpolated sample.
                schedule.call(((3 * N - 1) as i64, 64, 0, 0.25));
            }
            // A menu ignores the ramp, but the subsequent step is legal.
            for i in menus() {
                schedule.call((2, 16, i as u64, destination(i)));
            }
            for i in menus() {
                schedule.call(((2 * N) as i64, 0, i as u64, destination(i)));
            }
        }
        let render = unit.renderBlock().as_ref().context("public render block")?;
        let mut flags = Flags::empty();
        let mut time: AudioTimeStamp = std::mem::zeroed();
        time.mFlags = AudioTimeStampFlags::SampleTimeValid;
        for turn in 0..3 {
            let bypass = turn == if ramp { 2 } else { 1 };
            unit.setShouldBypassEffect(bypass);
            time.mSampleTime = (turn * N) as f64;
            let mut dest = [[0_f32; N]; 2];
            let mut list = List {
                count: channels,
                buffers: dest.each_mut().map(|d| AudioBuffer {
                    mNumberChannels: 1,
                    mDataByteSize: (N * size_of::<f32>()) as u32,
                    mData: if turn == 0 {
                        null_mut()
                    } else {
                        d.as_mut_ptr().cast()
                    },
                }),
            };
            let mut status = -1;
            let allocations = allocation_counter::measure(|| {
                status = render.call((
                    NonNull::from(&mut flags),
                    NonNull::from(&mut time),
                    N as u32,
                    0,
                    NonNull::from(&mut list).cast(),
                    RcBlock::as_ptr(&pull),
                ));
            });
            ensure!(status == 0, "render returned {status}");
            ensure!(allocations.count_total == 0, "allocation in render");
            let [mut l, mut r] = input.map(|samples| samples.map(f64::from));
            let mut dry = [[0.; N]; 2];
            delay.capture(&l, &r, |i, frame| [dry[0][i], dry[1][i]] = frame);
            let mut start = 0;
            if meltdown {
                expected.scan_block(&mut l.iter().zip(&r).map(|(&x, &y)| [x, y]));
            }
            if ramp {
                // Eight frames to 0.75, straddling the first two blocks.
                let from = if meltdown { 1. } else { 0.5 };
                for frame in 1..=8 {
                    let t = N - 4 + frame;
                    if t / N == turn {
                        let at = t % N;
                        if start < at {
                            expected.set_block_tail(N - at);
                            expected.process_f32(
                                rate,
                                &params,
                                &mut l[start..at],
                                &mut r[start..at],
                            );
                        }
                        params[0] = from + (0.75 - from) * frame as f32 / 8.;
                        start = at;
                    }
                }
            }
            if turn == 2 {
                for i in menus() {
                    params[i] = destination(i);
                }
            }
            for i in menus() {
                check_parameter(unit, desc, i, params[i], params[i])
                    .with_context(|| format!("menu {i} at block {turn}"))?;
            }
            if ramp {
                let target = if turn == 2 { 0.25 } else { 0.75 };
                check_parameter(unit, desc, 0, target, params[0])?;
            }
            expected.set_block_tail(0);
            expected.process_f32(rate, &params, &mut l[start..], &mut r[start..]);
            if meltdown && turn == 0 {
                // A final peak of 2 halves the very first 0.25 sample.
                ensure!((l[0] - 0.125).abs() < 1e-7, "missing callback lookahead");
            }
            let reference = if bypass { dry } else { [l, r] };
            for (out, want) in list.buffers.iter().zip(&reference).take(channels as usize) {
                let samples = NonNull::new(out.mData.cast::<f32>()).context("missing output")?;
                ensure!(out.mDataByteSize as usize == N * size_of::<f32>());
                for (i, sample) in want.iter().enumerate() {
                    let actual = samples.add(i).read_unaligned();
                    ensure!(
                        actual == *sample as f32,
                        "channel sample {i} at block {turn}: {actual} vs {sample}"
                    );
                }
            }
        }
        if ramp {
            unit.reset();
            check_parameter(unit, desc, 0, 0.25, 0.25)?;
        }
        unit.deallocateRenderResources();
        if ramp || menus().next().is_some() {
            let default = unit
                .factoryPresets()
                .and_then(|p| p.firstObject())
                .context("preset")?;
            unit.setCurrentPreset(Some(&default));
        }
    }
    Ok(())
}

fn check_parameter(
    unit: &AUAudioUnit,
    desc: &Descriptor,
    i: usize,
    target: f32,
    rendered: f32,
) -> Result<()> {
    use std::time::{Duration, Instant};
    // SAFETY: The host reads the live parameter and property list between calls.
    let (parameter, state) = unsafe {
        let p = unit
            .parameterTree()
            .and_then(|t| t.parameterWithAddress(i as u64))
            .context("parameter")?;
        (p, unit.fullState().context("render state")?)
    };
    let data = airwindows_auv3_core::state::load(&id(desc), &state, 5 + desc.params.len() * 4)
        .context("parameter state")?;
    let start = 5 + 4 * i;
    ensure!(
        data[start..start + 4] == rendered.to_le_bytes(),
        "state lost the rendered value of parameter {i}"
    );
    // AudioToolbox can refresh the cached parameter on a later tick.
    // Never advance the renderer to make a stale destination visible.
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        // SAFETY: Retained parameter of the live unit.
        let cached = unsafe { parameter.value() };
        if cached == target {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "AU parameter cached {cached} instead of {target}"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}
