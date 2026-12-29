//! Compare actual CLAP audio with a fresh, independently constructed kernel.
use super::{BYPASS, Host, Instance, change};
use crate::SampleFormat;
use airwindows_dsp::{Descriptor, Metadata};
use clack_extensions::{latency::PluginLatency, params::PluginParams, state::PluginState};
use clack_host::{events::event_types::ParamValueEvent, prelude::*};
use std::{error::Error, sync::atomic::Ordering};

const N: usize = 257;
const EDIT: usize = 37;
const DRY: usize = 79;
const WET: usize = 221;
type Block = [[f64; N]; 2];
type Processor = StartedPluginAudioProcessor<Host>;

/// Short float renders for comparing packaged interfaces. The processor
/// must stop before the main-thread instance releases its library.
pub struct ClapStream<'a> {
    desc: &'a Metadata,
    processor: Processor,
    instance: Instance,
}

impl std::fmt::Debug for ClapStream<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClapStream")
            .field("name", &self.desc.name)
            .finish_non_exhaustive()
    }
}

impl<'a> ClapStream<'a> {
    /// Open a trusted test library at the specified rate.
    ///
    /// # Errors
    /// Returns a load or activation error if the CLAP adapter fails.
    pub fn start(desc: &'a Metadata, rate: f64) -> Result<Self, Box<dyn Error>> {
        let path = crate::binary(desc, "clap", "clap")?;
        let mut instance = super::open(&path, desc)?;
        let config = PluginAudioConfiguration {
            sample_rate: rate,
            min_frames_count: 1,
            max_frames_count: N as u32,
        };
        let processor = instance
            .activate(|_, _main| (), config)?
            .start_processing()?;
        Ok(Self {
            desc,
            processor,
            instance,
        })
    }

    /// Compare frame-zero automation with the other native formats.
    ///
    /// # Panics
    /// Panics if the controls or frame count are invalid or the render fails.
    pub fn process(&mut self, params: &[f32], left: &mut [f64], right: &mut [f64]) {
        let frames = left.len();
        assert_eq!(params.len(), self.desc.params.len());
        assert_eq!(frames, right.len());
        assert!((1..=N).contains(&frames));
        let events: Vec<_> = params
            .iter()
            .enumerate()
            .map(|(i, &x)| {
                let value = f64::from(x);
                let plain = self.desc.params[i].host_value(value);
                change(0, ClapId::new(i as u32), plain)
            })
            .collect();
        let mut input = [[0.; N]; 2];
        input[0][..frames].copy_from_slice(left);
        input[1][..frames].copy_from_slice(right);
        let output = process(
            &mut self.processor,
            SampleFormat::Single,
            input,
            frames,
            &events,
        )
        .expect("CLAP float block");
        left.copy_from_slice(&output[0][..frames]);
        right.copy_from_slice(&output[1][..frames]);
    }

    /// Reset the processor without changing its controls.
    pub fn reset(&mut self) {
        self.processor.reset();
    }

    /// Stop and deactivate the native plug-in.
    pub fn close(mut self) {
        self.instance.deactivate(self.processor.stop_processing());
    }
}

pub(super) fn probe(instance: &mut Instance) -> Result<(), Box<dyn Error>> {
    probe_blocks(instance, 1)
}

pub(super) fn probe_blocks(instance: &mut Instance, blocks: usize) -> Result<(), Box<dyn Error>> {
    let config = PluginAudioConfiguration {
        sample_rate: 48_000.,
        min_frames_count: 1,
        max_frames_count: N as u32,
    };
    let mut processor = instance
        .activate(|_, _main| (), config)?
        .start_processing()?;
    for _ in 0..blocks {
        let output = process(
            &mut processor,
            SampleFormat::Single,
            [[0.125; N], [-0.25; N]],
            N,
            &[],
        )?;
        assert!(output.iter().flatten().all(|x| x.is_finite()));
    }
    instance.deactivate(processor.stop_processing());
    Ok(())
}

pub(super) fn check(
    instance: &mut Instance,
    desc: &Descriptor,
    rates: &[u32],
) -> Result<(), Box<dyn Error>> {
    let handle = instance.plugin_handle();
    let latency = handle
        .get_extension::<PluginLatency>()
        .ok_or("missing latency")?;
    let state = handle
        .get_extension::<PluginState>()
        .ok_or("missing state")?;
    let params = handle
        .get_extension::<PluginParams>()
        .ok_or("missing parameters")?;
    let mut saved = Vec::new();
    state.save(&handle, &mut saved)?;
    for &rate in rates {
        let rate = f64::from(rate);
        let config = PluginAudioConfiguration {
            sample_rate: rate,
            min_frames_count: 1,
            max_frames_count: N as u32,
        };
        let processor = instance.activate(|_, _main| (), config)?;
        let delay = desc.latency_at(rate);
        assert_eq!(latency.get(&instance.plugin_handle()), delay);
        let mut processor = processor.start_processing()?;
        let defaults: Vec<_> = desc.params.iter().map(|p| p.default).collect();
        for precision in [SampleFormat::Single, SampleFormat::Double] {
            if desc.name == "Meltdown" {
                crate::check_meltdown(|input, edits| {
                    let events = edits.map(|(at, value)| {
                        change(at as u32, ClapId::new(0), desc.params[0].host_value(value))
                    });
                    process(&mut processor, precision, input, N, &events)
                        .expect("Meltdown automation")
                });
                processor.reset();
            }
            compare(
                &mut processor,
                desc,
                rate,
                precision,
                &defaults,
                delay as usize,
            )?;
            // A preset loaded during activation reaches the next block.
            state.load(&instance.plugin_handle(), &mut saved.as_slice())?;
            processor.reset();
        }

        if let Some(i) = desc.setup_parameter() {
            // A setup change should request a restart without moving the
            // current signal or reporting a new delay in the active session.
            let id = ClapId::new(i as u32);
            let next = if desc.menu_index(i, f64::from(defaults[i])) == Some(0) {
                1
            } else {
                0
            };
            let event = change(0, id, next as f64);
            params.flush_active(
                &mut processor.plugin_handle(),
                &InputEvents::from_buffer(&event),
                &mut OutputEvents::void(),
            );
            assert!(instance.access_shared_handler(|h| h.restart.swap(false, Ordering::Relaxed)));
            assert_eq!(latency.get(&instance.plugin_handle()), delay);
            // Reactivation retains the ordinary automation applied during this render.
            let mut updated = compare(
                &mut processor,
                desc,
                rate,
                SampleFormat::Double,
                &defaults,
                delay as usize,
            )?;
            instance.deactivate(processor.stop_processing());
            updated[i] = desc.menu_value(i, next).expect("setup menu choice") as f32;
            let new_delay = desc.configured_latency(rate, |index| updated[index]);
            let processor = instance.activate(|_, _main| (), config)?;
            assert_eq!(latency.get(&instance.plugin_handle()), new_delay);
            let mut processor = processor.start_processing()?;
            compare(
                &mut processor,
                desc,
                rate,
                SampleFormat::Double,
                &updated,
                new_delay as usize,
            )?;
            instance.deactivate(processor.stop_processing());
        } else {
            instance.deactivate(processor.stop_processing());
        }
        state.load(&instance.plugin_handle(), &mut saved.as_slice())?;
    }
    Ok(())
}

fn source(i: usize) -> [f64; 2] {
    [
        (i as f64 * 0.036).sin() * 0.5,
        (i as f64 * 0.091).cos() * 0.25,
    ]
}

fn compare(
    processor: &mut Processor,
    desc: &Descriptor,
    rate: f64,
    precision: SampleFormat,
    defaults: &[f32],
    latency: usize,
) -> Result<Vec<f32>, Box<dyn Error>> {
    let mut effect = (desc.create)();
    let mut controls = defaults.to_vec();
    let edit = (0..controls.len())
        .find(|i| Some(*i) != desc.setup_parameter())
        .map(|i| {
            let steps = desc.menu_steps(i);
            let (plain, value) = if steps == 0 {
                let x = if controls[i] < 0.5 { 0.625 } else { 0.375 };
                (desc.params[i].host_value(x), x)
            } else {
                let choice = usize::from(desc.menu_index(i, f64::from(controls[i])) == Some(0));
                (
                    choice as f64,
                    desc.menu_value(i, choice).expect("menu choice"),
                )
            };
            (
                i,
                change(EDIT as u32, ClapId::new(i as u32), plain),
                value as f32,
            )
        });

    // Include an uninterrupted block and enough input to fill the entire
    // dry delay. Even a one-frame delay must carry across block boundaries.
    let end = latency.next_multiple_of(N) + N * 2;
    for start in (0..=end).step_by(N) {
        let mut events = Vec::new();
        let mut split = N;
        if start == 0
            && let Some((_, event, _)) = edit
        {
            events.push(event);
            split = EDIT;
        }
        let dry = if start == 0 {
            DRY..WET
        } else if start == end {
            0..WET
        } else {
            0..0
        };
        if !dry.is_empty() {
            events.push(change(dry.start as u32, BYPASS, 1.));
            events.push(change(dry.end as u32, BYPASS, 0.));
        }
        let mut expected: Block =
            std::array::from_fn(|c| std::array::from_fn(|i| source(start + i)[c]));
        let actual = process(processor, precision, expected, N, &events)?;
        let [left, right] = &mut expected;
        if split < N {
            effect.scan_block(
                &mut (0..N).map(|i| [left[i], right[i]].map(|x| precision.host_sample(x))),
            );
        }
        let mut wet = |params: &[f32], range: std::ops::Range<usize>| {
            let l = &mut left[range.clone()];
            let r = &mut right[range];
            if precision.is_single() {
                effect.process_f32(rate, params, l, r);
            } else {
                effect.process(rate, params, l, r);
            }
        };
        wet(&controls, 0..split);
        if split < N
            && let Some((i, _, value)) = edit
        {
            controls[i] = value;
            wet(&controls, split..N);
        }
        for i in dry {
            let pair = (start + i).checked_sub(latency).map_or([0.; 2], source);
            for c in 0..2 {
                expected[c][i] = pair[c];
            }
        }
        for (c, channel) in actual.iter().enumerate() {
            for (i, &x) in channel.iter().enumerate() {
                let y = precision.host_sample(expected[c][i]);
                assert!(
                    x.is_finite() && x == y,
                    "{} CLAP {rate} Hz {precision:?}, channel {c}, frame {}: {x} vs {y}",
                    desc.name,
                    start + i
                );
            }
        }
    }
    Ok(controls)
}

fn process(
    processor: &mut Processor,
    precision: SampleFormat,
    mut input: Block,
    frames: usize,
    events: &[ParamValueEvent],
) -> Result<Block, PluginInstanceError> {
    let mut inputs = AudioPorts::with_capacity(2, 1);
    let mut outputs = AudioPorts::with_capacity(2, 1);
    let mut output = [[f64::NAN; N]; 2];
    let mut f32_output = [[f32::NAN; N]; 2];
    let mut f32_input;
    let (source, mut destination) = if precision.is_single() {
        f32_input = input.map(|channel| channel.map(|s| s as f32));
        let source = inputs.with_input_buffers([AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f32_input_only(
                f32_input
                    .iter_mut()
                    .map(|samples| InputChannel::variable(&mut samples[..frames])),
            ),
        }]);
        let destination = outputs.with_output_buffers([AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f32_output_only(
                f32_output.iter_mut().map(|samples| &mut samples[..frames]),
            ),
        }]);
        (source, destination)
    } else {
        let source = inputs.with_input_buffers([AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f64_input_only(
                input
                    .iter_mut()
                    .map(|samples| InputChannel::variable(&mut samples[..frames])),
            ),
        }]);
        let destination = outputs.with_output_buffers([AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f64_output_only(
                output.iter_mut().map(|samples| &mut samples[..frames]),
            ),
        }]);
        (source, destination)
    };
    let status = processor.process(
        &source,
        &mut destination,
        &InputEvents::from_buffer(&events),
        &mut OutputEvents::void(),
        None,
        None,
    )?;
    assert_eq!(status, ProcessStatus::Continue);
    Ok(if precision.is_single() {
        f32_output.map(|channel| channel.map(f64::from))
    } else {
        output
    })
}
