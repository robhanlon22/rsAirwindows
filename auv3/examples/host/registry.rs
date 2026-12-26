//! Exercise actual system discovery after CI registers the staged extension.
//! This host never modifies the component registry.
use airwindows_dsp::{Descriptor, Metadata};
use anyhow::{Context, Result, anyhow, bail, ensure};
use block2::RcBlock;
use objc2::rc::autoreleasepool;
use objc2_audio_toolbox::{
    AUAudioUnit, AudioComponentFindNext, AudioComponentFlags, AudioComponentGetDescription,
    AudioComponentGetVersion, AudioComponentInstantiationOptions,
};
use objc2_foundation::{NSDate, NSError, NSRunLoop};
use std::{
    ptr::{NonNull, null_mut},
    sync::mpsc,
    time::{Duration, Instant},
};

fn cycle() {
    autoreleasepool(|_| {
        NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.05));
    });
}

fn published(desc: &Metadata) -> Result<bool> {
    let mut search = super::id(desc);
    let mut found = search;
    let mut version = 0;
    // SAFETY: All parameters are valid until the calls return. The system
    // owns each component. No code is loaded during discovery.
    unsafe {
        let component = AudioComponentFindNext(null_mut(), NonNull::from(&mut search));
        if component.is_null() {
            return Ok(false);
        }
        ensure!(AudioComponentGetDescription(component, NonNull::from(&mut found)) == 0);
        ensure!(AudioComponentGetVersion(component, NonNull::from(&mut version)) == 0);
    }
    ensure!(
        found.componentType == search.componentType
            && found.componentManufacturer == search.componentManufacturer
            && found.componentSubType == search.componentSubType
    );
    ensure!(found.componentFlags & AudioComponentFlags::IsV3AudioUnit.bits() != 0);
    ensure!(version == Metadata::AU_VERSION);
    Ok(true)
}

fn instantiate(desc: &'static Descriptor) -> Result<()> {
    let (send, recv) = mpsc::channel();
    let complete = RcBlock::new(move |unit: *mut AUAudioUnit, error: *mut NSError| {
        // SAFETY: Both nullable callback arguments are borrowed for this call.
        // Finish rendering on this queue. Only the result crosses threads.
        let result = unsafe {
            match unit.as_ref() {
                Some(unit) => super::render(unit, desc, 48_000., 2),
                None => Err(anyhow!("extension launch failed: {:?}", error.as_ref())),
            }
        };
        let _ = send.send(result);
    });
    // SAFETY: The system copies the block before returning. Its captures
    // contain no references to the test stack.
    unsafe {
        AUAudioUnit::instantiateWithComponentDescription_options_completionHandler(
            super::id(desc),
            AudioComponentInstantiationOptions::LoadOutOfProcess,
            &complete,
        );
    }
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if let Ok(result) = recv.try_recv() {
            return result;
        }
        ensure!(Instant::now() < deadline, "extension launch timed out");
        cycle();
    }
}

pub(super) fn verify() -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut count = 0;
    for entry in airwindows_catalog::entries() {
        while !published(entry.metadata)? {
            if Instant::now() >= deadline {
                bail!("macOS did not discover {}", entry.metadata.name);
            }
            cycle();
        }
        count += 1;
    }
    println!("macOS discovered {count} distinct AUv3 components.");
    for name in ["PurestGain", "ToTape9Mono", "ConsoleX2Pre"] {
        let desc = airwindows_processors::entries()
            .map(airwindows_processors::Entry::descriptor)
            .find(|d| d.name == name)
            .context("unknown probe")?;
        instantiate(desc).with_context(|| format!("opening {name}"))?;
        println!("Rendered {name} through the installed extension.");
    }
    Ok(())
}
