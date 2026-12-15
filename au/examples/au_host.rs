//! Isolated host for standalone AU bundles. Check each exported factory,
//! then use Core Audio's process-local registry for all native renders.
//! Run only on trusted, locally built plug-ins.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

mod native;

use airwindows_catalog::CATALOG;
use airwindows_dsp::Descriptor;
use clap::Parser;
use native::{Component, Unit};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, String>;
const MAX: usize = 257;
const RATES: [f64; 4] = [44_100.0, 48_000.0, 96_000.0, 192_000.0];

fn sample(channel: usize, index: usize) -> f32 {
    ((index as f32 + 1.0) * (channel + 1) as f32 * 0.125).sin() * 0.2
}

fn menu_choice(desc: &Descriptor, index: usize, step: usize) -> Result<f32> {
    desc.menu_value(index, step)
        .map(|value| value as f32)
        .ok_or_else(|| format!("unreachable choice {step} for parameter {index}"))
}

fn check_parameter(unit: &Unit, desc: &Descriptor, index: usize) -> Result<()> {
    let param = &desc.params[index];
    let id = index as u32;
    let (name, default, setup) = unit.parameter_info(id)?;
    if setup != (desc.setup_parameter() == Some(index)) {
        return Err(format!("unexpected NonRealTime flag on {name:?}"));
    }
    if default != param.default || name != param.name {
        return Err(format!("unexpected name or default {name:?} = {default}"));
    }
    let steps = desc.menu_steps(index);
    let choices = (0..steps).map(|step| menu_choice(desc, index, step));
    let inputs = [param.default, 0.0, 0.4, 0.5, 1.0].into_iter().map(Ok);
    for input in inputs.chain(choices) {
        let input = input?;
        let (text, value) = unit.display(id, input)?;
        let formatted = desc.display(index, f64::from(input));
        let expected = format!("{} {}", formatted, desc.unit(index).trim());
        if text != expected.trim_end() {
            return Err(format!(
                "display {text:?}, expected {:?}",
                expected.trim_end()
            ));
        }
        let parsed = desc
            .parse_display(index, &formatted)
            .ok_or_else(|| format!("cannot parse formatted value {formatted:?}"))?;
        if value != parsed as f32 {
            return Err(format!("parsed {text:?} as {value}, expected {parsed}"));
        }
    }
    unit.set_parameter(id, 0.217, 0)
}

fn verify(component: &Component, desc: &Descriptor, rate: f64) -> Result<()> {
    let unit = component.open()?;
    let count = desc.params.len();
    let bytes = unit.parameter_bytes()?;
    if bytes != count * size_of::<u32>() {
        return Err(format!("returned {bytes} bytes for {count} parameter IDs"));
    }
    if unit.set_parameter(count as u32, 0.5, 0).is_ok() {
        return Err("accepted an out-of-range parameter ID".into());
    }
    if count > 0 && unit.set_parameter(0, f32::NAN, 0).is_ok() {
        return Err("accepted a NaN parameter value".into());
    }
    unit.check_invalid_state()?;
    if desc.name == "Madoggy"
        && (unit.display(2, unit.parameter(2)?)?.0 != "4x"
            || unit.display(3, unit.parameter(3)?)?.0 != "1202")
    {
        return Err("expected 4x oversampling and the 1202 input by default".into());
    }
    let state = unit.preset()?;
    let expected = format!("rs{}", desc.name);
    if native::preset_name(&state).as_deref() != Some(&expected) {
        return Err(format!("expected AU preset name {expected:?}"));
    }
    for index in 0..count {
        check_parameter(&unit, desc, index).map_err(|e| format!("parameter {index}: {e}"))?;
    }
    // Earlier Rust bundles saved the same payload with the upstream name.
    unit.restore_with_name(&state, desc.name)?;
    for (i, param) in desc.params.iter().enumerate() {
        let value = unit.parameter(i as u32)?;
        if value != param.default {
            return Err(format!(
                "restored parameter {i} to {value}, expected {}",
                param.default
            ));
        }
    }
    let channels = if desc.mono { 1 } else { 2 };
    unit.initialize(rate, channels)?;
    check_latency(&unit, rate, desc.latency_at(rate))?;
    // The oversized request must fail before the unit touches any samples.
    unit.render(channels, 0, MAX + 1, true)?;

    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    // A second wet pass after advancing the bypassed DSP catches incomplete reset.
    for bypass in [false, true, false] {
        unit.restore(&state)?;
        unit.reset(bypass)?;
        check_render(&unit, desc, rate, channels, bypass, &params)?;
    }
    if let Some(index) = desc.setup_parameter() {
        if unit.set_parameter(index as u32, 0.0, 1).is_ok() {
            return Err("accepted a setup change within a block".into());
        }
        check_setup_choices(&unit, desc, rate, channels, index, &mut params)?;
        if desc.name == "Madoggy" {
            params[3] = 0.0;
            check_setup_choices(&unit, desc, rate, channels, index, &mut params)
                .map_err(|e| format!("Original input: {e}"))?;
        }
    }
    unit.close()
}

fn check_setup_choices(
    unit: &Unit,
    desc: &Descriptor,
    rate: f64,
    channels: u32,
    index: usize,
    params: &mut [f32],
) -> Result<()> {
    let steps = desc.menu_steps(index);
    for step in 0..=steps {
        params[index] = menu_choice(desc, index, step)?;
        for (id, &value) in params.iter().enumerate() {
            unit.set_parameter(id as u32, value, 0)?;
        }
        let delay = desc.configured_latency(rate, |i| params[i]);
        check_latency(unit, rate, delay)?;
        let preset = unit.preset()?;
        // Change every control, including compensation, before recalling the preset.
        for (id, &value) in params.iter().enumerate() {
            unit.set_parameter(id as u32, if value == 0.0 { 1.0 } else { 0.0 }, 0)?;
        }
        unit.restore(&preset)?;
        for (id, &value) in params.iter().enumerate() {
            if unit.parameter(id as u32)? != value {
                return Err(format!("preset lost parameter {id} at setup choice {step}"));
            }
        }
        check_latency(unit, rate, delay)?;
        for bypass in [true, false] {
            unit.reset(bypass)?;
            check_render(unit, desc, rate, channels, bypass, params)
                .map_err(|e| format!("setup choice {step}: {e}"))?;
        }
    }
    Ok(())
}

fn check_latency(unit: &Unit, rate: f64, delay: u32) -> Result<()> {
    let latency = unit.latency()? * rate;
    if !latency.is_finite() || (latency - f64::from(delay)).abs() >= 1e-9 {
        return Err(format!(
            "reported {latency} samples of latency, expected {delay}"
        ));
    }
    Ok(())
}

fn check_render(
    unit: &Unit,
    desc: &Descriptor,
    rate: f64,
    channels: u32,
    bypass: bool,
    params: &[f32],
) -> Result<()> {
    let mut direct = (desc.create)();
    let mut params = params.to_vec();
    let delay = desc.configured_latency(rate, |i| params[i]) as usize;
    let mut offset = 0;
    for frames in [1, 53, MAX, 87]
        .into_iter()
        .chain(std::iter::repeat_n(MAX, delay / MAX))
    {
        let automate =
            !bypass && !params.is_empty() && desc.setup_parameter() != Some(0) && frames == 87;
        if automate {
            // Submit changes in reverse order to verify sample offsets.
            unit.set_parameter(0, 0.32, 64)?;
            // The final value at frame 38 is already active. Neither write
            // should cut the processors' frame 13–63 ramps short.
            unit.set_parameter(0, 0.0, 38)?;
            unit.set_parameter(0, 0.76, 38)?;
            unit.set_parameter(0, 0.76, 13)?;
        }
        // Two downstream consumers can request this same block in either
        // order. Change buffer ownership without advancing the processor.
        let output = unit.render(channels, offset, frames, frames == 53)?;
        let repeated = unit.render(channels, offset, frames, frames != 53)?;
        if output != repeated {
            return Err(format!("different audio on repeated render at {offset}"));
        }
        let mut expected: [[f64; MAX]; 2] = std::array::from_fn(|ch| {
            std::array::from_fn(|i| f64::from(sample(ch % channels as usize, i + offset)))
        });
        let [left, right] = &mut expected;
        if automate {
            direct.process_f32(rate, &params, &mut left[..13], &mut right[..13]);
            params[0] = 0.76;
            direct.process_f32(rate, &params, &mut left[13..64], &mut right[13..64]);
            params[0] = 0.32;
            direct.process_f32(rate, &params, &mut left[64..frames], &mut right[64..frames]);
        } else if !bypass {
            direct.process_f32(rate, &params, &mut left[..frames], &mut right[..frames]);
        }
        for (ch, buffer) in output[..channels as usize].iter().enumerate() {
            for (i, &value) in buffer[..frames].iter().enumerate() {
                let target = if bypass {
                    (i + offset)
                        .checked_sub(delay)
                        .map_or(0.0, |j| sample(ch, j))
                } else {
                    let x = expected[ch][i] as f32;
                    if x.is_subnormal() { 0.0 } else { x }
                };
                if !value.is_finite() || value != target {
                    return Err(format!(
                        "ch {ch} sample {} bypass {bypass}, AU {value}, expected {target}",
                        offset + i
                    ));
                }
            }
        }
        offset += frames;
    }
    Ok(())
}

fn check_manifest(xml: &str, desc: &Descriptor) -> Result<()> {
    // Our packaging tool emits XML. Ignore indentation and line breaks
    // between keys and values, while preserving spaces in effect names.
    let xml: String = xml.lines().map(str::trim).collect();
    let name = desc.name;
    let executable = format!("rs{name}");
    let identifier = format!("rs.com.airwindows.audiounit.{name}");
    let display_name = format!("rsAirwindows: {executable}");
    let subtype = desc.id.strip_prefix("rs").ok_or("missing rs prefix")?;
    if !xml.contains("<key>AudioComponents</key><array><dict>") {
        return Err("missing AudioComponents entry".into());
    }
    for (key, value) in [
        ("CFBundleName", executable.as_str()),
        ("CFBundleExecutable", executable.as_str()),
        ("CFBundleIdentifier", identifier.as_str()),
        ("type", "aufx"),
        ("manufacturer", "rsAw"),
        ("subtype", subtype),
        ("name", display_name.as_str()),
        ("factoryFunction", "rsAirwindowsFactory"),
    ] {
        let key = format!("<key>{key}</key>");
        if xml.matches(&key).count() != 1
            || !xml.contains(&format!("{key}<string>{value}</string>"))
        {
            return Err(format!("expected exactly one {key} with value {value:?}"));
        }
    }
    Ok(())
}

fn verify_bundle(root: &Path, desc: &Descriptor) -> Result<()> {
    let executable = desc.plugin_name();
    let contents = root.join(format!("{executable}.component/Contents"));
    let manifest = contents.join("Info.plist");
    let xml = std::fs::read_to_string(&manifest)
        .map_err(|error| format!("{}: {error}", manifest.display()))?;
    check_manifest(&xml, desc).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let path = contents.join("MacOS").join(&executable);
    let component = Component::load(&path, desc).map_err(|e| format!("{}: {e}", path.display()))?;
    for rate in RATES {
        verify(&component, desc, rate).map_err(|e| format!("{executable} at {rate} Hz: {e}"))?;
    }
    component
        .check_connection(if desc.mono { 1 } else { 2 })
        .map_err(|e| format!("{executable} in a 48 kHz graph: {e}"))
}

/// Test trusted, locally built Audio Unit bundles in the native host.
#[derive(Parser)]
struct Args {
    /// Directory containing the bundles.
    #[arg(value_name = "DIR", default_value = "dist/au")]
    root: PathBuf,

    /// Case-sensitive effect names with or without the rs prefix. Omit to test all effects.
    #[arg(value_name = "EFFECT")]
    effects: Vec<String>,
}

fn main() -> Result<()> {
    let Args { root, effects } = Args::parse();
    let mut selected = Vec::new();
    let mut seen = HashSet::new();
    for name in &effects {
        let desc = CATALOG
            .iter()
            .find(|desc| desc.matches_name(name))
            .ok_or_else(|| format!("unknown effect {name:?}, use its exact catalog name"))?;
        if !seen.insert(desc.name) {
            return Err(format!("duplicate effect {}", desc.plugin_name()));
        }
        selected.push(desc);
    }
    if selected.is_empty() {
        selected.extend(CATALOG);
    }
    for desc in &selected {
        verify_bundle(&root, desc)?;
    }
    println!(
        "Passed {} standalone Audio Units at {:?} Hz, graph connections, repeated renders, factory isolation, parameter/state, display, reset, direct render, sample-offset automation and delay-compensated bypass",
        selected.len(),
        RATES
    );
    Ok(())
}
