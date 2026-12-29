//! Signal and automation tests against native VST3 binaries.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use airwindows_dsp::Metadata;
use airwindows_host::Vst3;

mod adjacent;
mod automation;
mod bass;
mod catalog;
mod cathedral;
mod channel_rates;
mod clip_rates;
mod clip_timing;
mod clock;
mod closed_filters;
mod console_filters;
mod console_history;
mod continuity;
mod control_levels;
mod control_rates;
mod control_tails;
mod de_essers;
mod de_rez;
mod decrackle;
mod delay_history;
mod delay_menus;
mod delay_rates;
mod display;
mod driven_filters;
mod dry_paths;
mod dynamics_rates;
mod edits;
mod envelopes;
mod filter_motion;
mod filter_rates;
mod float_range;
mod idle_stages;
mod independent;
mod instant;
mod mode_changes;
mod modulation;
mod overload;
mod pitch;
mod precision;
mod rates;
mod resonators;
mod retuning;
mod room_edits;
mod sample_counts;
mod silent_filters;
mod startup;
mod subsonic;
mod sweep_steps;
mod tape_decay;
mod third_rates;
mod timing_edits;
#[path = "../support/window.rs"]
mod window;

fn find(name: &str) -> &'static Metadata {
    CATALOG
        .iter()
        .find(|d| d.name == name)
        .unwrap_or_else(|| panic!("unknown test effect {name}"))
}

fn load(d: &Metadata) -> Vst3<'_> {
    Vst3::open(d).unwrap_or_else(|err| panic!("{}: {err}", d.name))
}

fn load_small(d: &Metadata) -> Vst3<'_> {
    Vst3::with_capacity(d, 1024).unwrap_or_else(|err| panic!("{}: {err}", d.name))
}

fn render_in_blocks(
    desc: &Metadata,
    params: &[f32],
    single: bool,
    rate: f64,
    block: usize,
    left: &mut [f64],
    right: &mut [f64],
) {
    assert_eq!(left.len(), right.len());
    let mut effect = load(desc);
    let process = if single {
        Vst3::process_f32
    } else {
        Vst3::process
    };
    for (l, r) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
        process(&mut effect, rate, params, l, r);
    }
}
