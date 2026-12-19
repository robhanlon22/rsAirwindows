//! State format v2. An eight-byte effect key and count precede little-endian
//! normalized Float32 controls in catalog order, followed by bypass.
use crate::{Main, controls::Bank};
use airwindows_dsp::Metadata;
use clack_extensions::{
    params::{HostParams, ParamRescanFlags},
    state::PluginStateImpl,
};
use clack_plugin::{
    plugin::PluginError,
    stream::{InputStream, OutputStream},
};
use std::io::{self, Read, Write};

fn header(desc: &Metadata) -> [u8; 16] {
    let mut bytes = [0; 16];
    bytes[..4].copy_from_slice(b"rsC2");
    bytes[4..12].copy_from_slice(&desc.key);
    bytes[12..].copy_from_slice(&(desc.params.len() as u32 + 1).to_le_bytes());
    bytes
}

fn save(desc: &Metadata, bank: &Bank, mut out: impl Write) -> io::Result<()> {
    // A host stream can run arbitrary work between successive writes.
    let mut snapshot = vec![[0; 4]; desc.params.len() + 1];
    bank.revision.read(|| {
        for (i, word) in snapshot.iter_mut().enumerate() {
            *word = bank.get(i).to_le_bytes();
        }
    });
    out.write_all(&header(desc))?;
    for word in snapshot {
        out.write_all(&word)?;
    }
    Ok(())
}

fn load(desc: &Metadata, spare: &Bank, mut input: impl Read) -> io::Result<()> {
    let mut bytes = [0; 16];
    input.read_exact(&mut bytes)?;
    if bytes != header(desc) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "wrong CLAP preset identity or control count",
        ));
    }
    for i in 0..=desc.params.len() {
        let mut word = [0; 4];
        input.read_exact(&mut word)?;
        let x = f32::from_le_bytes(word);
        if !(0.0..=1.0).contains(&x) || (i == desc.params.len() && x != 0. && x != 1.) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid CLAP control value",
            ));
        }
        // A failed read leaves the unpublished scratch bank available to reuse.
        spare.stage(i, x);
    }
    spare.commit();
    Ok(())
}

impl PluginStateImpl for Main<'_> {
    fn save(&self, output: &mut OutputStream<'_>) -> Result<(), PluginError> {
        save(self.shared.desc, self.shared.slots.latest(), output)?;
        Ok(())
    }
    fn load(&self, input: &mut InputStream<'_>) -> Result<(), PluginError> {
        let shared = self.shared;
        let setup = shared.desc.setup_parameter();
        let previous = setup.map(|i| shared.slots.latest().get(i));
        {
            let mut writer = self
                .writer
                .try_borrow_mut()
                .map_err(|_| PluginError::Message("nested preset load"))?;
            shared
                .slots
                .publish(&mut writer, |bank| load(shared.desc, bank, input))?;
        }
        if self.active.get() && previous != setup.map(|i| shared.slots.latest().get(i)) {
            self.host.request_restart();
        }
        if let Some(params) = self.host.get_extension::<HostParams>() {
            params.rescan(&self.host, ParamRescanFlags::VALUES);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_validation::fixtures::RAMP;

    #[test]
    fn a_save_uses_one_complete_set_even_if_the_stream_renders_audio() {
        let bank = Bank::new(&RAMP);
        let mut before = Vec::new();
        save(&RAMP, &bank, &mut before).unwrap();
        let mut stream = Interleaved {
            bank: &bank,
            bytes: Vec::new(),
        };
        save(&RAMP, &bank, &mut stream).unwrap();
        assert_eq!(stream.bytes, before);
        assert_eq!(bank.get(0), 0.25);
        assert_eq!(bank.get(1), 0.75);
        assert_eq!(bank.get(3), 1.);
    }

    struct Interleaved<'a> {
        bank: &'a Bank,
        bytes: Vec<u8>,
    }
    impl Write for Interleaved<'_> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            if self.bytes.len() == 20 {
                self.bank.stage(0, 0.25);
                self.bank.stage(1, 0.75);
                self.bank.stage(3, 1.);
                self.bank.commit();
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn canceled_changes_never_reach_the_host_or_state_stream() {
        let bank = Bank::new(&RAMP);
        let mut before = Vec::new();
        save(&RAMP, &bank, &mut before).unwrap();
        for (id, temporary, final_value) in [(0, 0., 0.5), (3, 1., 0.)] {
            bank.stage(id, temporary);
            assert_eq!(bank.get(id), final_value);
            let mut saved = Vec::new();
            save(&RAMP, &bank, &mut saved).unwrap();
            assert_eq!(saved, before);
            bank.stage(id, final_value);
        }
        bank.commit();
        let mut saved = Vec::new();
        save(&RAMP, &bank, &mut saved).unwrap();
        assert_eq!(saved, before);
    }
}
