//! State format v1. A six-byte effect ID and count precede little-endian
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

fn header(desc: &Metadata) -> [u8; 14] {
    let mut bytes = [0; 14];
    bytes[..4].copy_from_slice(b"rsC1");
    bytes[4..10].copy_from_slice(desc.id.as_bytes());
    bytes[10..].copy_from_slice(&(desc.params.len() as u32 + 1).to_le_bytes());
    bytes
}

fn save(desc: &Metadata, bank: &Bank, mut out: impl Write) -> io::Result<()> {
    out.write_all(&header(desc))?;
    for i in 0..=desc.params.len() {
        out.write_all(&bank.get(i).to_le_bytes())?;
    }
    Ok(())
}

fn load(desc: &Metadata, spare: &Bank, mut input: impl Read) -> io::Result<()> {
    let mut bytes = [0; 14];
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
        spare.set(i, x);
    }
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
