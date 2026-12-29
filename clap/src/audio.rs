//! Render controls at their event offsets without splitting wet DSP ramps on
//! bypass changes or echoes of the current value.
use crate::{Main, Shared, controls::changes};
use airwindows_dsp::{Effect, bypass::DryDelay, presets::ActivePreset};
use clack_extensions::{latency::HostLatency, params::PluginAudioProcessorParams};
use clack_plugin::{
    prelude::*,
    process::{ConstantMask, audio::PairedChannels},
};
use std::{fmt, ops::Range};

const INVALID_PORTS: PluginError =
    PluginError::Message("expected one stereo input and output at a common precision");

/// Per-instance memory, reserved once on the main thread.
pub struct Processor<'a> {
    host: HostAudioProcessorHandle<'a>,
    shared: &'a Shared,
    cursor: ActivePreset,
    rate: f64,
    effect: Box<dyn Effect>,
    params: Box<[f32]>,
    left: Vec<f64>,
    right: Vec<f64>,
    delay: DryDelay,
    bypassed: Vec<bool>,
    failed: bool,
}

impl fmt::Debug for Processor<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Processor")
            .field("name", &self.shared.desc.name)
            .field("rate", &self.rate)
            .finish_non_exhaustive()
    }
}

impl<'a> PluginAudioProcessor<'a, Shared, Main<'a>> for Processor<'a> {
    fn activate(
        host: HostAudioProcessorHandle<'a>,
        main: &Main<'a>,
        shared: &'a Shared,
        config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        let rate = config.sample_rate;
        let frames = config.max_frames_count as usize;
        if !(44100.0..=192000.0).contains(&rate)
            || !(1..=1_048_576).contains(&frames)
            || !(1..=config.max_frames_count).contains(&config.min_frames_count)
        {
            return Err(PluginError::Message("invalid CLAP rate or block size"));
        }
        let desc = shared.desc;
        let state = shared.slots.latest();
        let params: Box<[_]> = (0..desc.params.len()).map(|i| state.get(i)).collect();
        let latency = desc.configured_latency(rate, |i| params[i]);
        let processor = Self {
            host,
            shared,
            rate,
            params,
            effect: airwindows_panel::Feed::observe(shared.feed(), (desc.activate)(rate)),
            left: vec![0.; frames],
            right: vec![0.; frames],
            delay: DryDelay::new(latency),
            bypassed: vec![false; frames],
            failed: false,
            cursor: main.cursor.take(),
        };
        main.active.set(true);
        if main.latency.replace(latency) != latency
            && let Some(extension) = main.host.get_extension::<HostLatency>()
        {
            extension.changed(&main.host);
        }
        Ok(processor)
    }

    fn deactivate(self, main: &Main<'a>) {
        main.cursor.set(self.cursor);
        main.active.set(false);
    }

    fn reset(&mut self) {
        self.failed = true;
        self.effect.reset();
        self.delay.reset();
        self.failed = false;
    }

    fn process(
        &mut self,
        _: Process<'_>,
        mut audio: Audio<'_>,
        events: Events<'_>,
    ) -> Result<ProcessStatus, PluginError> {
        if self.failed || audio.frames_count() as usize > self.left.len() {
            return Err(PluginError::Message(
                "CLAP processor needs reset or reconfiguration",
            ));
        }
        if audio.frames_count() == 0 {
            self.flush(events.input, events.output);
            return Ok(ProcessStatus::Continue);
        }
        if audio.input_port_count() != 1 || audio.output_port_count() != 1 {
            return Err(INVALID_PORTS);
        }
        let mut ports = audio.port_pair(0).ok_or(INVALID_PORTS)?;
        ports
            .output()
            .ok_or(INVALID_PORTS)?
            .set_constant_mask(ConstantMask::from_bits(0));
        match ports.channels().map_err(|_| INVALID_PORTS)? {
            SampleType::F32(channels) => self.transfer(channels, events.input, events.output)?,
            SampleType::F64(channels) => self.transfer(channels, events.input, events.output)?,
            SampleType::Both(..) => return Err(INVALID_PORTS),
        }
        // Tails and generators can remain audible with silent input.
        Ok(ProcessStatus::Continue)
    }
}

impl PluginAudioProcessorParams for Processor<'_> {
    fn flush(&mut self, input: &InputEvents<'_>, output: &mut OutputEvents<'_>) {
        let desc = self.shared.desc;
        let bank = self.shared.slots.begin_block(&mut self.cursor);
        let setup = desc.setup_parameter();
        let before = setup.map(|i| bank.get(i));
        bank.flush(desc, input);
        self.shared.editor_changes(bank, output);
        if before != setup.map(|i| bank.get(i)) {
            self.host.request_restart();
        }
    }
}

impl Processor<'_> {
    fn transfer<S: Sample>(
        &mut self,
        mut channels: PairedChannels<'_, S>,
        events: &InputEvents<'_>,
        output: &mut OutputEvents<'_>,
    ) -> Result<(), PluginError> {
        if channels.input_channel_count() != 2 || channels.output_channel_count() != 2 {
            return Err(INVALID_PORTS);
        }
        let frames = channels.frames_count() as usize;
        let left = capture(
            channels.channel_pair(0).ok_or(INVALID_PORTS)?,
            &mut self.left,
        )?;
        let right = capture(
            channels.channel_pair(1).ok_or(INVALID_PORTS)?,
            &mut self.right,
        )?;
        self.failed = true;
        // Both inputs are now private. The host outputs can hold the
        // delayed dry samples even for in-place processing. Only wet
        // positions are overwritten after the effect has run.
        let has_dry = self.render(frames, S::SINGLE, events, output, |i, [l, r]| {
            left[i] = S::output(l);
            right[i] = S::output(r);
        });
        self.failed = false;
        for (out, source) in [(left, &self.left), (right, &self.right)] {
            if has_dry {
                for (i, sample) in out.iter_mut().enumerate() {
                    if !self.bypassed[i] {
                        *sample = S::output(source[i]);
                    }
                }
            } else {
                for (sample, &x) in out.iter_mut().zip(source) {
                    *sample = S::output(x);
                }
            }
        }
        Ok(())
    }

    fn render(
        &mut self,
        frames: usize,
        single: bool,
        events: &InputEvents<'_>,
        output: &mut OutputEvents<'_>,
        write_dry: impl FnMut(usize, [f64; 2]),
    ) -> bool {
        let desc = self.shared.desc;
        let bank = self.shared.slots.begin_block(&mut self.cursor);
        let setup = desc.setup_parameter();
        let before = setup.map(|i| bank.get(i));
        self.shared.editor_changes(bank, output);
        for (i, param) in self.params.iter_mut().enumerate() {
            if Some(i) != setup {
                *param = bank.get(i);
            }
        }
        let mut bypass = bank.get(self.params.len()) != 0.;
        // Capture before the first wet segment overwrites the input. Even
        // a bypass event later in the block needs the original dry history.
        if bypass || !events.is_empty() {
            self.delay
                .capture(&self.left[..frames], &self.right[..frames], write_dry);
        } else {
            self.delay
                .advance(&self.left[..frames], &self.right[..frames]);
        }
        let mut dry_start = 0;
        let mut wet_start = 0;
        let mut edited = false;
        let mut events = changes(desc, events).peekable();
        let mut last_offset = 0;
        while let Some((at, i, value)) = events.next() {
            if at >= frames || at < last_offset {
                continue;
            }
            last_offset = at;
            edited = true;
            // A host may send several edits to the same control at one
            // sample. Only the final values can change the wet ramp.
            let (mut first, mut last) = (i, i);
            bank.stage(i, value);
            while let Some((_, i, value)) = events.next_if(|e| e.0 == at) {
                bank.stage(i, value);
                first = first.min(i);
                last = last.max(i);
            }
            if last == self.params.len() {
                let next = bank.staged(last) != 0.;
                if next != bypass {
                    self.bypassed[dry_start..at].fill(bypass);
                    dry_start = at;
                    bypass = next;
                }
            }
            for i in first..(last + 1).min(self.params.len()) {
                let value = bank.staged(i);
                if Some(i) != setup && self.params[i] != value {
                    if wet_start < at {
                        if wet_start == 0 {
                            // A later peak can shape audio before the first edit.
                            self.effect.scan_block(
                                &mut (0..frames).map(|i| [self.left[i], self.right[i]]),
                            );
                        }
                        self.effect.set_block_tail(frames - at);
                        self.wet(wet_start..at, single);
                        wet_start = at;
                    }
                    self.params[i] = value;
                }
            }
        }
        if edited {
            bank.commit();
        }
        // The active delay and the DSP must agree until the host reactivates us.
        if before != setup.map(|i| bank.get(i)) {
            self.host.request_restart();
        }
        if dry_start == 0 && !bypass {
            self.wet(wet_start..frames, single);
            return false;
        }
        self.bypassed[dry_start..frames].fill(bypass);
        self.wet(wet_start..frames, single);
        true
    }

    fn wet(&mut self, range: Range<usize>, single: bool) {
        let left = &mut self.left[range.clone()];
        let right = &mut self.right[range];
        if single {
            self.effect
                .process_widened_f32(self.rate, &self.params, left, right);
        } else {
            self.effect.process(self.rate, &self.params, left, right);
        }
    }
}

trait Sample: Copy {
    const SINGLE: bool;
    fn input(self) -> f64;
    fn output(x: f64) -> Self;
}

impl Sample for f32 {
    const SINGLE: bool = true;
    fn input(self) -> f64 {
        if self.is_normal() {
            f64::from(self)
        } else {
            0.
        }
    }
    fn output(x: f64) -> Self {
        let x = x as f32;
        if x.is_normal() { x } else { 0. }
    }
}
impl Sample for f64 {
    const SINGLE: bool = false;
    fn input(self) -> f64 {
        airwindows_dsp::Precision::double_input(self)
    }
    fn output(x: f64) -> Self {
        if x.is_normal() { x } else { 0. }
    }
}

fn capture<'a, S: Sample>(
    pair: ChannelPair<'a, S>,
    buffer: &mut [f64],
) -> Result<&'a mut [S], PluginError> {
    let (input, output) = match pair {
        ChannelPair::InputOutput(input, output) => (Some(input), output),
        ChannelPair::InPlace(samples) => (None, samples),
        _ => return Err(INVALID_PORTS),
    };
    for (slot, x) in buffer.iter_mut().zip(input.unwrap_or(output).iter()) {
        *slot = x.input();
    }
    Ok(output)
}
