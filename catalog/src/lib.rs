//! Host metadata for all effects, in stable catalog order.
#![forbid(unsafe_code)]

use airwindows_dsp::Metadata;
use std::collections::HashSet;
use std::fmt;

/// A requested effect could not be selected unambiguously.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SelectionError {
    /// No catalog entry matches the supplied name.
    Unknown(String),
    /// The same effect was requested twice, possibly with different names.
    Duplicate(&'static str),
}

impl fmt::Display for SelectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(name) => write!(f, "unknown effect {name:?}, use its exact catalog name"),
            Self::Duplicate(name) => write!(f, "duplicate effect {name}"),
        }
    }
}

impl std::error::Error for SelectionError {}

/// Resolve exact effect or plug-in names to descriptors and module directories
/// in catalog order. An empty request selects the entire catalog.
///
/// # Errors
///
/// Returns [`SelectionError`] for an unknown name or a repeated effect.
pub fn select(
    names: &[String],
) -> Result<impl Iterator<Item = (&'static Metadata, &'static str)> + use<>, SelectionError> {
    let mut requested = HashSet::new();
    for name in names {
        let desc = CATALOG
            .iter()
            .find(|d| d.matches_name(name))
            .ok_or_else(|| SelectionError::Unknown(name.clone()))?;
        if !requested.insert(desc.name) {
            return Err(SelectionError::Duplicate(desc.name));
        }
    }

    const { assert!(CATALOG.len() == MODULES.len()) };
    Ok(CATALOG
        .iter()
        .zip(MODULES.iter().copied())
        .filter(move |(desc, _)| requested.is_empty() || requested.contains(desc.name)))
}

#[path = "../../plugins/a_quick_voice_clip/src/metadata.rs"]
mod a_quick_voice_clip;
#[path = "../../plugins/acceleration/src/metadata.rs"]
mod acceleration;
#[path = "../../plugins/acceleration2/src/metadata.rs"]
mod acceleration2;
#[path = "../../plugins/ad_clip7/src/metadata.rs"]
mod ad_clip7;
#[path = "../../plugins/ad_clip8/src/metadata.rs"]
mod ad_clip8;
#[path = "../../plugins/ad_clip9/src/metadata.rs"]
mod ad_clip9;
#[path = "../../plugins/adt/src/metadata.rs"]
mod adt;
#[path = "../../plugins/air/src/metadata.rs"]
mod air;
#[path = "../../plugins/air2/src/metadata.rs"]
mod air2;
#[path = "../../plugins/air3/src/metadata.rs"]
mod air3;
#[path = "../../plugins/air4/src/metadata.rs"]
mod air4;
#[path = "../../plugins/angle_eq/src/metadata.rs"]
mod angle_eq;
#[path = "../../plugins/angle_filter/src/metadata.rs"]
mod angle_filter;
#[path = "../../plugins/apicolypse/src/metadata.rs"]
mod apicolypse;
#[path = "../../plugins/atmosphere_buss/src/metadata.rs"]
mod atmosphere_buss;
#[path = "../../plugins/atmosphere_channel/src/metadata.rs"]
mod atmosphere_channel;
#[path = "../../plugins/aura/src/metadata.rs"]
mod aura;
#[path = "../../plugins/auto_pan/src/metadata.rs"]
mod auto_pan;
#[path = "../../plugins/aver_matrix/src/metadata.rs"]
mod aver_matrix;
#[path = "../../plugins/average/src/metadata.rs"]
mod average;
#[path = "../../plugins/balanced/src/metadata.rs"]
mod balanced;
#[path = "../../plugins/bass_amp/src/metadata.rs"]
mod bass_amp;
#[path = "../../plugins/bass_drive/src/metadata.rs"]
mod bass_drive;
#[path = "../../plugins/bass_kit/src/metadata.rs"]
mod bass_kit;
#[path = "../../plugins/baxandall/src/metadata.rs"]
mod baxandall;
#[path = "../../plugins/baxandall2/src/metadata.rs"]
mod baxandall2;
#[path = "../../plugins/baxandall3/src/metadata.rs"]
mod baxandall3;
#[path = "../../plugins/beam/src/metadata.rs"]
mod beam;
#[path = "../../plugins/bez_eq/src/metadata.rs"]
mod bez_eq;
#[path = "../../plugins/bez_eq2/src/metadata.rs"]
mod bez_eq2;
#[path = "../../plugins/bez_eq3/src/metadata.rs"]
mod bez_eq3;
#[path = "../../plugins/bez_eq4/src/metadata.rs"]
mod bez_eq4;
#[path = "../../plugins/bezi_comp/src/metadata.rs"]
mod bezi_comp;
#[path = "../../plugins/bezi_comp_mono/src/metadata.rs"]
mod bezi_comp_mono;
#[path = "../../plugins/big_amp/src/metadata.rs"]
mod big_amp;
#[path = "../../plugins/biquad/src/metadata.rs"]
mod biquad;
#[path = "../../plugins/biquad2/src/metadata.rs"]
mod biquad2;
#[path = "../../plugins/biquad_double/src/metadata.rs"]
mod biquad_double;
#[path = "../../plugins/biquad_hi_lo/src/metadata.rs"]
mod biquad_hi_lo;
#[path = "../../plugins/biquad_non_lin/src/metadata.rs"]
mod biquad_non_lin;
#[path = "../../plugins/biquad_one_half/src/metadata.rs"]
mod biquad_one_half;
#[path = "../../plugins/biquad_plus/src/metadata.rs"]
mod biquad_plus;
#[path = "../../plugins/biquad_stack/src/metadata.rs"]
mod biquad_stack;
#[path = "../../plugins/biquad_stereo/src/metadata.rs"]
mod biquad_stereo;
#[path = "../../plugins/biquad_triple/src/metadata.rs"]
mod biquad_triple;
#[path = "../../plugins/bit_dual_pan/src/metadata.rs"]
mod bit_dual_pan;
#[path = "../../plugins/bit_glitter/src/metadata.rs"]
mod bit_glitter;
#[path = "../../plugins/bit_shift_gain/src/metadata.rs"]
mod bit_shift_gain;
#[path = "../../plugins/bit_shift_pan/src/metadata.rs"]
mod bit_shift_pan;
#[path = "../../plugins/bite/src/metadata.rs"]
mod bite;
#[path = "../../plugins/block_party/src/metadata.rs"]
mod block_party;
#[path = "../../plugins/brass_rider/src/metadata.rs"]
mod brass_rider;
#[path = "../../plugins/bright_ambience/src/metadata.rs"]
mod bright_ambience;
#[path = "../../plugins/bright_ambience2/src/metadata.rs"]
mod bright_ambience2;
#[path = "../../plugins/bright_ambience3/src/metadata.rs"]
mod bright_ambience3;
#[path = "../../plugins/build_atpdf/src/metadata.rs"]
mod build_atpdf;
#[path = "../../plugins/buss_colors4/src/metadata.rs"]
mod buss_colors4;
#[path = "../../plugins/butter_comp/src/metadata.rs"]
mod butter_comp;
#[path = "../../plugins/butter_comp2/src/metadata.rs"]
mod butter_comp2;
#[path = "../../plugins/c5_raw_buss/src/metadata.rs"]
mod c5_raw_buss;
#[path = "../../plugins/c5_raw_channel/src/metadata.rs"]
mod c5_raw_channel;
#[path = "../../plugins/c_strip/src/metadata.rs"]
mod c_strip;
#[path = "../../plugins/c_strip2/src/metadata.rs"]
mod c_strip2;
#[path = "../../plugins/cabs/src/metadata.rs"]
mod cabs;
#[path = "../../plugins/cabs2/src/metadata.rs"]
mod cabs2;
#[path = "../../plugins/calibre/src/metadata.rs"]
mod calibre;
#[path = "../../plugins/cans/src/metadata.rs"]
mod cans;
#[path = "../../plugins/cans_aw/src/metadata.rs"]
mod cans_aw;
#[path = "../../plugins/capacitor/src/metadata.rs"]
mod capacitor;
#[path = "../../plugins/capacitor2/src/metadata.rs"]
mod capacitor2;
#[path = "../../plugins/chamber/src/metadata.rs"]
mod chamber;
#[path = "../../plugins/chamber2/src/metadata.rs"]
mod chamber2;
#[path = "../../plugins/channel4/src/metadata.rs"]
mod channel4;
#[path = "../../plugins/channel5/src/metadata.rs"]
mod channel5;
#[path = "../../plugins/channel6/src/metadata.rs"]
mod channel6;
#[path = "../../plugins/channel7/src/metadata.rs"]
mod channel7;
#[path = "../../plugins/channel8/src/metadata.rs"]
mod channel8;
#[path = "../../plugins/channel9/src/metadata.rs"]
mod channel9;
#[path = "../../plugins/channel_x/src/metadata.rs"]
mod channel_x;
#[path = "../../plugins/chimey_deluxe/src/metadata.rs"]
mod chimey_deluxe;
#[path = "../../plugins/chimey_guitar/src/metadata.rs"]
mod chimey_guitar;
#[path = "../../plugins/chimey_guitar2/src/metadata.rs"]
mod chimey_guitar2;
#[path = "../../plugins/chorus/src/metadata.rs"]
mod chorus;
#[path = "../../plugins/chorus_ensemble/src/metadata.rs"]
mod chorus_ensemble;
#[path = "../../plugins/chrome_oxide/src/metadata.rs"]
mod chrome_oxide;
#[path = "../../plugins/cider/src/metadata.rs"]
mod cider;
#[path = "../../plugins/clear_coat/src/metadata.rs"]
mod clear_coat;
#[path = "../../plugins/clip_only/src/metadata.rs"]
mod clip_only;
#[path = "../../plugins/clip_only2/src/metadata.rs"]
mod clip_only2;
#[path = "../../plugins/clip_only3/src/metadata.rs"]
mod clip_only3;
#[path = "../../plugins/clip_only3_mod/src/metadata.rs"]
mod clip_only3_mod;
#[path = "../../plugins/clip_softly/src/metadata.rs"]
mod clip_softly;
#[path = "../../plugins/cloud_coat/src/metadata.rs"]
mod cloud_coat;
#[path = "../../plugins/coils/src/metadata.rs"]
mod coils;
#[path = "../../plugins/coils2/src/metadata.rs"]
mod coils2;
#[path = "../../plugins/cojones/src/metadata.rs"]
mod cojones;
#[path = "../../plugins/compresaturator/src/metadata.rs"]
mod compresaturator;
#[path = "../../plugins/console0_buss/src/metadata.rs"]
mod console0_buss;
#[path = "../../plugins/console0_channel/src/metadata.rs"]
mod console0_channel;
#[path = "../../plugins/console4_buss/src/metadata.rs"]
mod console4_buss;
#[path = "../../plugins/console4_channel/src/metadata.rs"]
mod console4_channel;
#[path = "../../plugins/console5_buss/src/metadata.rs"]
mod console5_buss;
#[path = "../../plugins/console5_channel/src/metadata.rs"]
mod console5_channel;
#[path = "../../plugins/console5_dark_ch/src/metadata.rs"]
mod console5_dark_ch;
#[path = "../../plugins/console6_buss/src/metadata.rs"]
mod console6_buss;
#[path = "../../plugins/console6_channel/src/metadata.rs"]
mod console6_channel;
#[path = "../../plugins/console7_buss/src/metadata.rs"]
mod console7_buss;
#[path = "../../plugins/console7_cascade/src/metadata.rs"]
mod console7_cascade;
#[path = "../../plugins/console7_channel/src/metadata.rs"]
mod console7_channel;
#[path = "../../plugins/console7_crunch/src/metadata.rs"]
mod console7_crunch;
#[path = "../../plugins/console8_buss_hype/src/metadata.rs"]
mod console8_buss_hype;
#[path = "../../plugins/console8_buss_in/src/metadata.rs"]
mod console8_buss_in;
#[path = "../../plugins/console8_buss_out/src/metadata.rs"]
mod console8_buss_out;
#[path = "../../plugins/console8_channel_hype/src/metadata.rs"]
mod console8_channel_hype;
#[path = "../../plugins/console8_channel_in/src/metadata.rs"]
mod console8_channel_in;
#[path = "../../plugins/console8_channel_out/src/metadata.rs"]
mod console8_channel_out;
#[path = "../../plugins/console8_lite_buss/src/metadata.rs"]
mod console8_lite_buss;
#[path = "../../plugins/console8_lite_channel/src/metadata.rs"]
mod console8_lite_channel;
#[path = "../../plugins/console8_sub_hype/src/metadata.rs"]
mod console8_sub_hype;
#[path = "../../plugins/console8_sub_in/src/metadata.rs"]
mod console8_sub_in;
#[path = "../../plugins/console8_sub_out/src/metadata.rs"]
mod console8_sub_out;
#[path = "../../plugins/console9_buss/src/metadata.rs"]
mod console9_buss;
#[path = "../../plugins/console9_buss_mono/src/metadata.rs"]
mod console9_buss_mono;
#[path = "../../plugins/console9_channel/src/metadata.rs"]
mod console9_channel;
#[path = "../../plugins/console9_channel_mono/src/metadata.rs"]
mod console9_channel_mono;
#[path = "../../plugins/console_h_buss/src/metadata.rs"]
mod console_h_buss;
#[path = "../../plugins/console_h_channel/src/metadata.rs"]
mod console_h_channel;
#[path = "../../plugins/console_h_pre/src/metadata.rs"]
mod console_h_pre;
#[path = "../../plugins/console_la_buss/src/metadata.rs"]
mod console_la_buss;
#[path = "../../plugins/console_la_channel/src/metadata.rs"]
mod console_la_channel;
#[path = "../../plugins/console_mc_buss/src/metadata.rs"]
mod console_mc_buss;
#[path = "../../plugins/console_mc_channel/src/metadata.rs"]
mod console_mc_channel;
#[path = "../../plugins/console_md_buss/src/metadata.rs"]
mod console_md_buss;
#[path = "../../plugins/console_md_channel/src/metadata.rs"]
mod console_md_channel;
#[path = "../../plugins/console_r/src/metadata.rs"]
mod console_r;
#[path = "../../plugins/console_r_mono/src/metadata.rs"]
mod console_r_mono;
#[path = "../../plugins/console_x2_buss/src/metadata.rs"]
mod console_x2_buss;
#[path = "../../plugins/console_x2_channel/src/metadata.rs"]
mod console_x2_channel;
#[path = "../../plugins/console_x2_pre/src/metadata.rs"]
mod console_x2_pre;
#[path = "../../plugins/console_x3/src/metadata.rs"]
mod console_x3;
#[path = "../../plugins/console_x3_mono/src/metadata.rs"]
mod console_x3_mono;
#[path = "../../plugins/console_x_buss/src/metadata.rs"]
mod console_x_buss;
#[path = "../../plugins/console_x_channel/src/metadata.rs"]
mod console_x_channel;
#[path = "../../plugins/console_x_pre/src/metadata.rs"]
mod console_x_pre;
#[path = "../../plugins/content_hide_d/src/metadata.rs"]
mod content_hide_d;
#[path = "../../plugins/cream_coat/src/metadata.rs"]
mod cream_coat;
#[path = "../../plugins/creature/src/metadata.rs"]
mod creature;
#[path = "../../plugins/crick_bass/src/metadata.rs"]
mod crick_bass;
#[path = "../../plugins/crunch_coat/src/metadata.rs"]
mod crunch_coat;
#[path = "../../plugins/crunchy_groove_wear/src/metadata.rs"]
mod crunchy_groove_wear;
#[path = "../../plugins/crystal/src/metadata.rs"]
mod crystal;
#[path = "../../plugins/curve/src/metadata.rs"]
mod curve;
#[path = "../../plugins/curvemono/src/metadata.rs"]
mod curvemono;
#[path = "../../plugins/dark/src/metadata.rs"]
mod dark;
#[path = "../../plugins/dark_noise/src/metadata.rs"]
mod dark_noise;
#[path = "../../plugins/dattorro/src/metadata.rs"]
mod dattorro;
#[path = "../../plugins/dc_voltage/src/metadata.rs"]
mod dc_voltage;
#[path = "../../plugins/de_bess/src/metadata.rs"]
mod de_bess;
#[path = "../../plugins/de_bez/src/metadata.rs"]
mod de_bez;
#[path = "../../plugins/de_crackle/src/metadata.rs"]
mod de_crackle;
#[path = "../../plugins/de_ess/src/metadata.rs"]
mod de_ess;
#[path = "../../plugins/de_hiss/src/metadata.rs"]
mod de_hiss;
#[path = "../../plugins/de_noise/src/metadata.rs"]
mod de_noise;
#[path = "../../plugins/de_rez/src/metadata.rs"]
mod de_rez;
#[path = "../../plugins/de_rez2/src/metadata.rs"]
mod de_rez2;
#[path = "../../plugins/de_rez3/src/metadata.rs"]
mod de_rez3;
#[path = "../../plugins/de_rez4/src/metadata.rs"]
mod de_rez4;
#[path = "../../plugins/de_rez5/src/metadata.rs"]
mod de_rez5;
#[path = "../../plugins/deckwrecka/src/metadata.rs"]
mod deckwrecka;
#[path = "../../plugins/density/src/metadata.rs"]
mod density;
#[path = "../../plugins/density2/src/metadata.rs"]
mod density2;
#[path = "../../plugins/density3/src/metadata.rs"]
mod density3;
#[path = "../../plugins/desk/src/metadata.rs"]
mod desk;
#[path = "../../plugins/desk4/src/metadata.rs"]
mod desk4;
#[path = "../../plugins/digital_black/src/metadata.rs"]
mod digital_black;
#[path = "../../plugins/dirt/src/metadata.rs"]
mod dirt;
#[path = "../../plugins/discontapeity/src/metadata.rs"]
mod discontapeity;
#[path = "../../plugins/discontinuity/src/metadata.rs"]
mod discontinuity;
#[path = "../../plugins/disintegrate/src/metadata.rs"]
mod disintegrate;
#[path = "../../plugins/distance/src/metadata.rs"]
mod distance;
#[path = "../../plugins/distance2/src/metadata.rs"]
mod distance2;
#[path = "../../plugins/distance3/src/metadata.rs"]
mod distance3;
#[path = "../../plugins/distortion/src/metadata.rs"]
mod distortion;
#[path = "../../plugins/dither_float/src/metadata.rs"]
mod dither_float;
#[path = "../../plugins/dither_me_diskers/src/metadata.rs"]
mod dither_me_diskers;
#[path = "../../plugins/dither_me_timbers/src/metadata.rs"]
mod dither_me_timbers;
#[path = "../../plugins/ditherbox/src/metadata.rs"]
mod ditherbox;
#[path = "../../plugins/donut/src/metadata.rs"]
mod donut;
#[path = "../../plugins/double_paul/src/metadata.rs"]
mod double_paul;
#[path = "../../plugins/doublelay/src/metadata.rs"]
mod doublelay;
#[path = "../../plugins/drive/src/metadata.rs"]
mod drive;
#[path = "../../plugins/drum_slam/src/metadata.rs"]
mod drum_slam;
#[path = "../../plugins/dub_center/src/metadata.rs"]
mod dub_center;
#[path = "../../plugins/dub_plate/src/metadata.rs"]
mod dub_plate;
#[path = "../../plugins/dub_plate2/src/metadata.rs"]
mod dub_plate2;
#[path = "../../plugins/dub_sub/src/metadata.rs"]
mod dub_sub;
#[path = "../../plugins/dub_sub2/src/metadata.rs"]
mod dub_sub2;
#[path = "../../plugins/dubly/src/metadata.rs"]
mod dubly;
#[path = "../../plugins/dubly2/src/metadata.rs"]
mod dubly2;
#[path = "../../plugins/dubly3/src/metadata.rs"]
mod dubly3;
#[path = "../../plugins/dust_bunny/src/metadata.rs"]
mod dust_bunny;
#[path = "../../plugins/dynamics/src/metadata.rs"]
mod dynamics;
#[path = "../../plugins/dynamics2/src/metadata.rs"]
mod dynamics2;
#[path = "../../plugins/dynamics2_mono/src/metadata.rs"]
mod dynamics2_mono;
#[path = "../../plugins/dynamics3/src/metadata.rs"]
mod dynamics3;
#[path = "../../plugins/dynamics3_mono/src/metadata.rs"]
mod dynamics3_mono;
#[path = "../../plugins/dynamics4/src/metadata.rs"]
mod dynamics4;
#[path = "../../plugins/dynamics4_mono/src/metadata.rs"]
mod dynamics4_mono;
#[path = "../../plugins/dynamics_mono/src/metadata.rs"]
mod dynamics_mono;
#[path = "../../plugins/dyno/src/metadata.rs"]
mod dyno;
#[path = "../../plugins/echojam/src/metadata.rs"]
mod echojam;
#[path = "../../plugins/ed_is_dim/src/metadata.rs"]
mod ed_is_dim;
#[path = "../../plugins/edge/src/metadata.rs"]
mod edge;
#[path = "../../plugins/elation/src/metadata.rs"]
mod elation;
#[path = "../../plugins/electro_hat/src/metadata.rs"]
mod electro_hat;
#[path = "../../plugins/elliptical/src/metadata.rs"]
mod elliptical;
#[path = "../../plugins/energy/src/metadata.rs"]
mod energy;
#[path = "../../plugins/energy2/src/metadata.rs"]
mod energy2;
#[path = "../../plugins/ensemble/src/metadata.rs"]
mod ensemble;
#[path = "../../plugins/eq/src/metadata.rs"]
mod eq;
#[path = "../../plugins/every_console/src/metadata.rs"]
mod every_console;
#[path = "../../plugins/every_slew/src/metadata.rs"]
mod every_slew;
#[path = "../../plugins/every_trim/src/metadata.rs"]
mod every_trim;
#[path = "../../plugins/exciter/src/metadata.rs"]
mod exciter;
#[path = "../../plugins/facet/src/metadata.rs"]
mod facet;
#[path = "../../plugins/fast_distance/src/metadata.rs"]
mod fast_distance;
#[path = "../../plugins/fast_distance2/src/metadata.rs"]
mod fast_distance2;
#[path = "../../plugins/fat_eq/src/metadata.rs"]
mod fat_eq;
#[path = "../../plugins/fathom_five/src/metadata.rs"]
mod fathom_five;
#[path = "../../plugins/final_clip/src/metadata.rs"]
mod final_clip;
#[path = "../../plugins/fire_amp/src/metadata.rs"]
mod fire_amp;
#[path = "../../plugins/flipity/src/metadata.rs"]
mod flipity;
#[path = "../../plugins/floor/src/metadata.rs"]
mod floor;
#[path = "../../plugins/flutter/src/metadata.rs"]
mod flutter;
#[path = "../../plugins/flutter2/src/metadata.rs"]
mod flutter2;
#[path = "../../plugins/focus/src/metadata.rs"]
mod focus;
#[path = "../../plugins/fracture/src/metadata.rs"]
mod fracture;
#[path = "../../plugins/fracture2/src/metadata.rs"]
mod fracture2;
#[path = "../../plugins/from_tape/src/metadata.rs"]
mod from_tape;
#[path = "../../plugins/galactic/src/metadata.rs"]
mod galactic;
#[path = "../../plugins/galactic2/src/metadata.rs"]
mod galactic2;
#[path = "../../plugins/galactic3/src/metadata.rs"]
mod galactic3;
#[path = "../../plugins/galactic_vibe/src/metadata.rs"]
mod galactic_vibe;
#[path = "../../plugins/gatelinked/src/metadata.rs"]
mod gatelinked;
#[path = "../../plugins/gatelope/src/metadata.rs"]
mod gatelope;
#[path = "../../plugins/glitch_shifter/src/metadata.rs"]
mod glitch_shifter;
#[path = "../../plugins/golden_slew/src/metadata.rs"]
mod golden_slew;
#[path = "../../plugins/golem/src/metadata.rs"]
mod golem;
#[path = "../../plugins/grind_amp/src/metadata.rs"]
mod grind_amp;
#[path = "../../plugins/gringer/src/metadata.rs"]
mod gringer;
#[path = "../../plugins/groove_wear/src/metadata.rs"]
mod groove_wear;
#[path = "../../plugins/guitar_conditioner/src/metadata.rs"]
mod guitar_conditioner;
#[path = "../../plugins/hard_vacuum/src/metadata.rs"]
mod hard_vacuum;
#[path = "../../plugins/herme_trim/src/metadata.rs"]
mod herme_trim;
#[path = "../../plugins/hermepass/src/metadata.rs"]
mod hermepass;
#[path = "../../plugins/high_gloss_dither/src/metadata.rs"]
mod high_gloss_dither;
#[path = "../../plugins/high_impact/src/metadata.rs"]
mod high_impact;
#[path = "../../plugins/highpass/src/metadata.rs"]
mod highpass;
#[path = "../../plugins/highpass2/src/metadata.rs"]
mod highpass2;
#[path = "../../plugins/hip_crush/src/metadata.rs"]
mod hip_crush;
#[path = "../../plugins/holt/src/metadata.rs"]
mod holt;
#[path = "../../plugins/holt2/src/metadata.rs"]
mod holt2;
#[path = "../../plugins/hombre/src/metadata.rs"]
mod hombre;
#[path = "../../plugins/huge/src/metadata.rs"]
mod huge;
#[path = "../../plugins/hull/src/metadata.rs"]
mod hull;
#[path = "../../plugins/hull2/src/metadata.rs"]
mod hull2;
#[path = "../../plugins/hype/src/metadata.rs"]
mod hype;
#[path = "../../plugins/hypersoft/src/metadata.rs"]
mod hypersoft;
#[path = "../../plugins/hyperson_x/src/metadata.rs"]
mod hyperson_x;
#[path = "../../plugins/hypersonic/src/metadata.rs"]
mod hypersonic;
#[path = "../../plugins/infinity/src/metadata.rs"]
mod infinity;
#[path = "../../plugins/infinity2/src/metadata.rs"]
mod infinity2;
#[path = "../../plugins/inflamer/src/metadata.rs"]
mod inflamer;
#[path = "../../plugins/infrasonic/src/metadata.rs"]
mod infrasonic;
#[path = "../../plugins/interstage/src/metadata.rs"]
mod interstage;
#[path = "../../plugins/iron_oxide5/src/metadata.rs"]
mod iron_oxide5;
#[path = "../../plugins/iron_oxide_classic/src/metadata.rs"]
mod iron_oxide_classic;
#[path = "../../plugins/iron_oxide_classic2/src/metadata.rs"]
mod iron_oxide_classic2;
#[path = "../../plugins/isolator/src/metadata.rs"]
mod isolator;
#[path = "../../plugins/isolator2/src/metadata.rs"]
mod isolator2;
#[path = "../../plugins/isolator3/src/metadata.rs"]
mod isolator3;
#[path = "../../plugins/k_alien_spaceship/src/metadata.rs"]
mod k_alien_spaceship;
#[path = "../../plugins/k_beyond/src/metadata.rs"]
mod k_beyond;
#[path = "../../plugins/k_cathedral/src/metadata.rs"]
mod k_cathedral;
#[path = "../../plugins/k_cathedral2/src/metadata.rs"]
mod k_cathedral2;
#[path = "../../plugins/k_cathedral3/src/metadata.rs"]
mod k_cathedral3;
#[path = "../../plugins/k_cathedral4/src/metadata.rs"]
mod k_cathedral4;
#[path = "../../plugins/k_cathedral5/src/metadata.rs"]
mod k_cathedral5;
#[path = "../../plugins/k_chamber_ar/src/metadata.rs"]
mod k_chamber_ar;
#[path = "../../plugins/k_cosmos/src/metadata.rs"]
mod k_cosmos;
#[path = "../../plugins/k_cyber_city/src/metadata.rs"]
mod k_cyber_city;
#[path = "../../plugins/k_guitar_hall/src/metadata.rs"]
mod k_guitar_hall;
#[path = "../../plugins/k_guitar_hall2/src/metadata.rs"]
mod k_guitar_hall2;
#[path = "../../plugins/k_plate140/src/metadata.rs"]
mod k_plate140;
#[path = "../../plugins/k_plate240/src/metadata.rs"]
mod k_plate240;
#[path = "../../plugins/k_plate_a/src/metadata.rs"]
mod k_plate_a;
#[path = "../../plugins/k_plate_b/src/metadata.rs"]
mod k_plate_b;
#[path = "../../plugins/k_plate_c/src/metadata.rs"]
mod k_plate_c;
#[path = "../../plugins/k_plate_d/src/metadata.rs"]
mod k_plate_d;
#[path = "../../plugins/k_rockstar/src/metadata.rs"]
mod k_rockstar;
#[path = "../../plugins/k_rockstar2/src/metadata.rs"]
mod k_rockstar2;
#[path = "../../plugins/k_station/src/metadata.rs"]
mod k_station;
#[path = "../../plugins/k_wood_room/src/metadata.rs"]
mod k_wood_room;
#[path = "../../plugins/kalman/src/metadata.rs"]
mod kalman;
#[path = "../../plugins/lead_amp/src/metadata.rs"]
mod lead_amp;
#[path = "../../plugins/lefto_mono/src/metadata.rs"]
mod lefto_mono;
#[path = "../../plugins/lil_amp/src/metadata.rs"]
mod lil_amp;
#[path = "../../plugins/logical4/src/metadata.rs"]
mod logical4;
#[path = "../../plugins/longhand/src/metadata.rs"]
mod longhand;
#[path = "../../plugins/loud/src/metadata.rs"]
mod loud;
#[path = "../../plugins/lowpass/src/metadata.rs"]
mod lowpass;
#[path = "../../plugins/lowpass2/src/metadata.rs"]
mod lowpass2;
#[path = "../../plugins/lr_convolve/src/metadata.rs"]
mod lr_convolve;
#[path = "../../plugins/lr_convolve2/src/metadata.rs"]
mod lr_convolve2;
#[path = "../../plugins/lr_convolve3/src/metadata.rs"]
mod lr_convolve3;
#[path = "../../plugins/lr_flip_timer/src/metadata.rs"]
mod lr_flip_timer;
#[path = "../../plugins/luxor/src/metadata.rs"]
mod luxor;
#[path = "../../plugins/mack_eq/src/metadata.rs"]
mod mack_eq;
#[path = "../../plugins/mackity/src/metadata.rs"]
mod mackity;
#[path = "../../plugins/madoggy/src/metadata.rs"]
mod madoggy;
#[path = "../../plugins/mastering/src/metadata.rs"]
mod mastering;
#[path = "../../plugins/mastering2/src/metadata.rs"]
mod mastering2;
#[path = "../../plugins/mastering_mono/src/metadata.rs"]
mod mastering_mono;
#[path = "../../plugins/matrix_verb/src/metadata.rs"]
mod matrix_verb;
#[path = "../../plugins/melt/src/metadata.rs"]
mod melt;
#[path = "../../plugins/meltdown/src/metadata.rs"]
mod meltdown;
#[path = "../../plugins/mid_amp/src/metadata.rs"]
mod mid_amp;
#[path = "../../plugins/mid_bump/src/metadata.rs"]
mod mid_bump;
#[path = "../../plugins/mid_side/src/metadata.rs"]
mod mid_side;
#[path = "../../plugins/mo_noam/src/metadata.rs"]
mod mo_noam;
#[path = "../../plugins/mojo/src/metadata.rs"]
mod mojo;
#[path = "../../plugins/monitoring/src/metadata.rs"]
mod monitoring;
#[path = "../../plugins/monitoring2/src/metadata.rs"]
mod monitoring2;
#[path = "../../plugins/monitoring3/src/metadata.rs"]
mod monitoring3;
#[path = "../../plugins/ms_flip_timer/src/metadata.rs"]
mod ms_flip_timer;
#[path = "../../plugins/multi_band_distortion/src/metadata.rs"]
mod multi_band_distortion;
#[path = "../../plugins/mv/src/metadata.rs"]
mod mv;
#[path = "../../plugins/mv2/src/metadata.rs"]
mod mv2;
#[path = "../../plugins/naturalize_dither/src/metadata.rs"]
mod naturalize_dither;
#[path = "../../plugins/nc_seventeen/src/metadata.rs"]
mod nc_seventeen;
#[path = "../../plugins/neverland/src/metadata.rs"]
mod neverland;
#[path = "../../plugins/nikola/src/metadata.rs"]
mod nikola;
#[path = "../../plugins/node_dither/src/metadata.rs"]
mod node_dither;
#[path = "../../plugins/noise/src/metadata.rs"]
mod noise;
#[path = "../../plugins/nonlinear_space/src/metadata.rs"]
mod nonlinear_space;
#[path = "../../plugins/not_just_another_cd/src/metadata.rs"]
mod not_just_another_cd;
#[path = "../../plugins/not_just_another_dither/src/metadata.rs"]
mod not_just_another_dither;
#[path = "../../plugins/one_corner_clip/src/metadata.rs"]
mod one_corner_clip;
#[path = "../../plugins/orbit_kick/src/metadata.rs"]
mod orbit_kick;
#[path = "../../plugins/orbit_kick_mono/src/metadata.rs"]
mod orbit_kick_mono;
#[path = "../../plugins/overheads/src/metadata.rs"]
mod overheads;
#[path = "../../plugins/pafnuty/src/metadata.rs"]
mod pafnuty;
#[path = "../../plugins/pafnuty2/src/metadata.rs"]
mod pafnuty2;
#[path = "../../plugins/parametric/src/metadata.rs"]
mod parametric;
#[path = "../../plugins/paul_dither/src/metadata.rs"]
mod paul_dither;
#[path = "../../plugins/paul_wide/src/metadata.rs"]
mod paul_wide;
#[path = "../../plugins/pd_buss/src/metadata.rs"]
mod pd_buss;
#[path = "../../plugins/pd_channel/src/metadata.rs"]
mod pd_channel;
#[path = "../../plugins/peaks_only/src/metadata.rs"]
mod peaks_only;
#[path = "../../plugins/pear/src/metadata.rs"]
mod pear;
#[path = "../../plugins/pear2/src/metadata.rs"]
mod pear2;
#[path = "../../plugins/pear_eq/src/metadata.rs"]
mod pear_eq;
#[path = "../../plugins/pear_lite_eq/src/metadata.rs"]
mod pear_lite_eq;
#[path = "../../plugins/phase_nudge/src/metadata.rs"]
mod phase_nudge;
#[path = "../../plugins/pitch_delay/src/metadata.rs"]
mod pitch_delay;
#[path = "../../plugins/pitch_nasty/src/metadata.rs"]
mod pitch_nasty;
#[path = "../../plugins/platinum_slew/src/metadata.rs"]
mod platinum_slew;
#[path = "../../plugins/pocket_verbs/src/metadata.rs"]
mod pocket_verbs;
#[path = "../../plugins/pockey/src/metadata.rs"]
mod pockey;
#[path = "../../plugins/pockey2/src/metadata.rs"]
mod pockey2;
#[path = "../../plugins/podcast/src/metadata.rs"]
mod podcast;
#[path = "../../plugins/podcast_deluxe/src/metadata.rs"]
mod podcast_deluxe;
#[path = "../../plugins/point/src/metadata.rs"]
mod point;
#[path = "../../plugins/pointy_deluxe/src/metadata.rs"]
mod pointy_deluxe;
#[path = "../../plugins/pointy_deluxe2/src/metadata.rs"]
mod pointy_deluxe2;
#[path = "../../plugins/pointy_guitar/src/metadata.rs"]
mod pointy_guitar;
#[path = "../../plugins/pop/src/metadata.rs"]
mod pop;
#[path = "../../plugins/pop2/src/metadata.rs"]
mod pop2;
#[path = "../../plugins/pop3/src/metadata.rs"]
mod pop3;
#[path = "../../plugins/pop3_mono/src/metadata.rs"]
mod pop3_mono;
#[path = "../../plugins/power_sag/src/metadata.rs"]
mod power_sag;
#[path = "../../plugins/power_sag2/src/metadata.rs"]
mod power_sag2;
#[path = "../../plugins/precious/src/metadata.rs"]
mod precious;
#[path = "../../plugins/preponderant/src/metadata.rs"]
mod preponderant;
#[path = "../../plugins/pressure4/src/metadata.rs"]
mod pressure4;
#[path = "../../plugins/pressure4_mono/src/metadata.rs"]
mod pressure4_mono;
#[path = "../../plugins/pressure5/src/metadata.rs"]
mod pressure5;
#[path = "../../plugins/pressure6/src/metadata.rs"]
mod pressure6;
#[path = "../../plugins/pressure6_mono/src/metadata.rs"]
mod pressure6_mono;
#[path = "../../plugins/prime_fir/src/metadata.rs"]
mod prime_fir;
#[path = "../../plugins/punchy_deluxe/src/metadata.rs"]
mod punchy_deluxe;
#[path = "../../plugins/punchy_deluxe2/src/metadata.rs"]
mod punchy_deluxe2;
#[path = "../../plugins/punchy_guitar/src/metadata.rs"]
mod punchy_guitar;
#[path = "../../plugins/purest_air/src/metadata.rs"]
mod purest_air;
#[path = "../../plugins/purest_console2_buss/src/metadata.rs"]
mod purest_console2_buss;
#[path = "../../plugins/purest_console2_channel/src/metadata.rs"]
mod purest_console2_channel;
#[path = "../../plugins/purest_console3_buss/src/metadata.rs"]
mod purest_console3_buss;
#[path = "../../plugins/purest_console3_channel/src/metadata.rs"]
mod purest_console3_channel;
#[path = "../../plugins/purest_console4/src/metadata.rs"]
mod purest_console4;
#[path = "../../plugins/purest_console4_buss/src/metadata.rs"]
mod purest_console4_buss;
#[path = "../../plugins/purest_console4_channel/src/metadata.rs"]
mod purest_console4_channel;
#[path = "../../plugins/purest_console4_mono/src/metadata.rs"]
mod purest_console4_mono;
#[path = "../../plugins/purest_console_buss/src/metadata.rs"]
mod purest_console_buss;
#[path = "../../plugins/purest_console_channel/src/metadata.rs"]
mod purest_console_channel;
#[path = "../../plugins/purest_drive/src/metadata.rs"]
mod purest_drive;
#[path = "../../plugins/purest_dual_pan/src/metadata.rs"]
mod purest_dual_pan;
#[path = "../../plugins/purest_echo/src/metadata.rs"]
mod purest_echo;
#[path = "../../plugins/purest_fade/src/metadata.rs"]
mod purest_fade;
#[path = "../../plugins/purest_gain/src/metadata.rs"]
mod purest_gain;
#[path = "../../plugins/purest_saturation/src/metadata.rs"]
mod purest_saturation;
#[path = "../../plugins/purest_squish/src/metadata.rs"]
mod purest_squish;
#[path = "../../plugins/purest_warm/src/metadata.rs"]
mod purest_warm;
#[path = "../../plugins/purest_warm2/src/metadata.rs"]
mod purest_warm2;
#[path = "../../plugins/purest_warm3/src/metadata.rs"]
mod purest_warm3;
#[path = "../../plugins/pyewacket/src/metadata.rs"]
mod pyewacket;
#[path = "../../plugins/pyewacket_mono/src/metadata.rs"]
mod pyewacket_mono;
#[path = "../../plugins/raw_glitters/src/metadata.rs"]
mod raw_glitters;
#[path = "../../plugins/raw_timbers/src/metadata.rs"]
mod raw_timbers;
#[path = "../../plugins/recurve/src/metadata.rs"]
mod recurve;
#[path = "../../plugins/remap/src/metadata.rs"]
mod remap;
#[path = "../../plugins/res_eq/src/metadata.rs"]
mod res_eq;
#[path = "../../plugins/res_eq2/src/metadata.rs"]
mod res_eq2;
#[path = "../../plugins/retro_bass/src/metadata.rs"]
mod retro_bass;
#[path = "../../plugins/reverb/src/metadata.rs"]
mod reverb;
#[path = "../../plugins/righteous4/src/metadata.rs"]
mod righteous4;
#[path = "../../plugins/righto_mono/src/metadata.rs"]
mod righto_mono;
#[path = "../../plugins/ring_modulator/src/metadata.rs"]
mod ring_modulator;
#[path = "../../plugins/ring_modulator_mono/src/metadata.rs"]
mod ring_modulator_mono;
#[path = "../../plugins/sample_delay/src/metadata.rs"]
mod sample_delay;
#[path = "../../plugins/sample_undelay/src/metadata.rs"]
mod sample_undelay;
#[path = "../../plugins/shape/src/metadata.rs"]
mod shape;
#[path = "../../plugins/short_buss/src/metadata.rs"]
mod short_buss;
#[path = "../../plugins/side_dull/src/metadata.rs"]
mod side_dull;
#[path = "../../plugins/sidepass/src/metadata.rs"]
mod sidepass;
#[path = "../../plugins/silhouette/src/metadata.rs"]
mod silhouette;
#[path = "../../plugins/silken/src/metadata.rs"]
mod silken;
#[path = "../../plugins/sinew/src/metadata.rs"]
mod sinew;
#[path = "../../plugins/single_ended_triode/src/metadata.rs"]
mod single_ended_triode;
#[path = "../../plugins/slew/src/metadata.rs"]
mod slew;
#[path = "../../plugins/slew2/src/metadata.rs"]
mod slew2;
#[path = "../../plugins/slew3/src/metadata.rs"]
mod slew3;
#[path = "../../plugins/slew4/src/metadata.rs"]
mod slew4;
#[path = "../../plugins/slew4_mod/src/metadata.rs"]
mod slew4_mod;
#[path = "../../plugins/slew_only/src/metadata.rs"]
mod slew_only;
#[path = "../../plugins/slew_sonic/src/metadata.rs"]
mod slew_sonic;
#[path = "../../plugins/smooth/src/metadata.rs"]
mod smooth;
#[path = "../../plugins/smooth_eq/src/metadata.rs"]
mod smooth_eq;
#[path = "../../plugins/smooth_eq2/src/metadata.rs"]
mod smooth_eq2;
#[path = "../../plugins/smooth_eq3/src/metadata.rs"]
mod smooth_eq3;
#[path = "../../plugins/soft_clock/src/metadata.rs"]
mod soft_clock;
#[path = "../../plugins/soft_clock2/src/metadata.rs"]
mod soft_clock2;
#[path = "../../plugins/soft_clock3/src/metadata.rs"]
mod soft_clock3;
#[path = "../../plugins/soft_gate/src/metadata.rs"]
mod soft_gate;
#[path = "../../plugins/soft_gate_mono/src/metadata.rs"]
mod soft_gate_mono;
#[path = "../../plugins/spatialize_dither/src/metadata.rs"]
mod spatialize_dither;
#[path = "../../plugins/spiral/src/metadata.rs"]
mod spiral;
#[path = "../../plugins/spiral2/src/metadata.rs"]
mod spiral2;
#[path = "../../plugins/spiral3/src/metadata.rs"]
mod spiral3;
#[path = "../../plugins/square_root/src/metadata.rs"]
mod square_root;
#[path = "../../plugins/srsly/src/metadata.rs"]
mod srsly;
#[path = "../../plugins/srsly2/src/metadata.rs"]
mod srsly2;
#[path = "../../plugins/srsly3/src/metadata.rs"]
mod srsly3;
#[path = "../../plugins/star_child/src/metadata.rs"]
mod star_child;
#[path = "../../plugins/star_child2/src/metadata.rs"]
mod star_child2;
#[path = "../../plugins/stereo_chorus/src/metadata.rs"]
mod stereo_chorus;
#[path = "../../plugins/stereo_doubler/src/metadata.rs"]
mod stereo_doubler;
#[path = "../../plugins/stereo_ensemble/src/metadata.rs"]
mod stereo_ensemble;
#[path = "../../plugins/stereo_fx/src/metadata.rs"]
mod stereo_fx;
#[path = "../../plugins/stone_fire_comp/src/metadata.rs"]
mod stone_fire_comp;
#[path = "../../plugins/stonefire/src/metadata.rs"]
mod stonefire;
#[path = "../../plugins/studio_tan/src/metadata.rs"]
mod studio_tan;
#[path = "../../plugins/sub_tight/src/metadata.rs"]
mod sub_tight;
#[path = "../../plugins/subs_only/src/metadata.rs"]
mod subs_only;
#[path = "../../plugins/surge/src/metadata.rs"]
mod surge;
#[path = "../../plugins/surge_mono/src/metadata.rs"]
mod surge_mono;
#[path = "../../plugins/surge_tide/src/metadata.rs"]
mod surge_tide;
#[path = "../../plugins/surge_tide_mono/src/metadata.rs"]
mod surge_tide_mono;
#[path = "../../plugins/suzan/src/metadata.rs"]
mod suzan;
#[path = "../../plugins/sweet_wide/src/metadata.rs"]
mod sweet_wide;
#[path = "../../plugins/sweeten/src/metadata.rs"]
mod sweeten;
#[path = "../../plugins/swell/src/metadata.rs"]
mod swell;
#[path = "../../plugins/take_care/src/metadata.rs"]
mod take_care;
#[path = "../../plugins/tape/src/metadata.rs"]
mod tape;
#[path = "../../plugins/tape_bias/src/metadata.rs"]
mod tape_bias;
#[path = "../../plugins/tape_delay/src/metadata.rs"]
mod tape_delay;
#[path = "../../plugins/tape_delay2/src/metadata.rs"]
mod tape_delay2;
#[path = "../../plugins/tape_dither/src/metadata.rs"]
mod tape_dither;
#[path = "../../plugins/tape_dust/src/metadata.rs"]
mod tape_dust;
#[path = "../../plugins/tape_dust_fix/src/metadata.rs"]
mod tape_dust_fix;
#[path = "../../plugins/tape_fat/src/metadata.rs"]
mod tape_fat;
#[path = "../../plugins/tape_hack/src/metadata.rs"]
mod tape_hack;
#[path = "../../plugins/tape_hack2/src/metadata.rs"]
mod tape_hack2;
#[path = "../../plugins/tape_hack3/src/metadata.rs"]
mod tape_hack3;
#[path = "../../plugins/texturize/src/metadata.rs"]
mod texturize;
#[path = "../../plugins/texturize_ms/src/metadata.rs"]
mod texturize_ms;
#[path = "../../plugins/thunder/src/metadata.rs"]
mod thunder;
#[path = "../../plugins/to_tape5/src/metadata.rs"]
mod to_tape5;
#[path = "../../plugins/to_tape6/src/metadata.rs"]
mod to_tape6;
#[path = "../../plugins/to_tape7/src/metadata.rs"]
mod to_tape7;
#[path = "../../plugins/to_tape7_mono/src/metadata.rs"]
mod to_tape7_mono;
#[path = "../../plugins/to_tape8/src/metadata.rs"]
mod to_tape8;
#[path = "../../plugins/to_tape8_mono/src/metadata.rs"]
mod to_tape8_mono;
#[path = "../../plugins/to_tape9/src/metadata.rs"]
mod to_tape9;
#[path = "../../plugins/to_tape9_mono/src/metadata.rs"]
mod to_tape9_mono;
#[path = "../../plugins/to_vinyl4/src/metadata.rs"]
mod to_vinyl4;
#[path = "../../plugins/tone_slant/src/metadata.rs"]
mod tone_slant;
#[path = "../../plugins/tpdf_dither/src/metadata.rs"]
mod tpdf_dither;
#[path = "../../plugins/tpdf_wide/src/metadata.rs"]
mod tpdf_wide;
#[path = "../../plugins/trans_desk/src/metadata.rs"]
mod trans_desk;
#[path = "../../plugins/tremo_square/src/metadata.rs"]
mod tremo_square;
#[path = "../../plugins/tremolo/src/metadata.rs"]
mod tremolo;
#[path = "../../plugins/trianglizer/src/metadata.rs"]
mod trianglizer;
#[path = "../../plugins/triple_spread/src/metadata.rs"]
mod triple_spread;
#[path = "../../plugins/tube/src/metadata.rs"]
mod tube;
#[path = "../../plugins/tube2/src/metadata.rs"]
mod tube2;
#[path = "../../plugins/tube_desk/src/metadata.rs"]
mod tube_desk;
#[path = "../../plugins/u_law_decode/src/metadata.rs"]
mod u_law_decode;
#[path = "../../plugins/u_law_encode/src/metadata.rs"]
mod u_law_encode;
#[path = "../../plugins/ultralight/src/metadata.rs"]
mod ultralight;
#[path = "../../plugins/ultralight2/src/metadata.rs"]
mod ultralight2;
#[path = "../../plugins/ultralight3/src/metadata.rs"]
mod ultralight3;
#[path = "../../plugins/ultrason_x/src/metadata.rs"]
mod ultrason_x;
#[path = "../../plugins/ultrasonic/src/metadata.rs"]
mod ultrasonic;
#[path = "../../plugins/ultrasonic_lite/src/metadata.rs"]
mod ultrasonic_lite;
#[path = "../../plugins/ultrasonic_med/src/metadata.rs"]
mod ultrasonic_med;
#[path = "../../plugins/un_box/src/metadata.rs"]
mod un_box;
#[path = "../../plugins/vari_mu/src/metadata.rs"]
mod vari_mu;
#[path = "../../plugins/verb_sevens/src/metadata.rs"]
mod verb_sevens;
#[path = "../../plugins/verb_sixes/src/metadata.rs"]
mod verb_sixes;
#[path = "../../plugins/verb_thic/src/metadata.rs"]
mod verb_thic;
#[path = "../../plugins/verb_tiny/src/metadata.rs"]
mod verb_tiny;
#[path = "../../plugins/verbity/src/metadata.rs"]
mod verbity;
#[path = "../../plugins/verbity2/src/metadata.rs"]
mod verbity2;
#[path = "../../plugins/vibrato/src/metadata.rs"]
mod vibrato;
#[path = "../../plugins/vinyl_dither/src/metadata.rs"]
mod vinyl_dither;
#[path = "../../plugins/voice_of_the_starship/src/metadata.rs"]
mod voice_of_the_starship;
#[path = "../../plugins/voice_trick/src/metadata.rs"]
mod voice_trick;
#[path = "../../plugins/weave/src/metadata.rs"]
mod weave;
#[path = "../../plugins/weight/src/metadata.rs"]
mod weight;
#[path = "../../plugins/wider/src/metadata.rs"]
mod wider;
#[path = "../../plugins/wolfbot/src/metadata.rs"]
mod wolfbot;
#[path = "../../plugins/wooden_box/src/metadata.rs"]
mod wooden_box;
#[path = "../../plugins/wooden_chest/src/metadata.rs"]
mod wooden_chest;
#[path = "../../plugins/x2_buss/src/metadata.rs"]
mod x2_buss;
#[path = "../../plugins/x_bandpass/src/metadata.rs"]
mod x_bandpass;
#[path = "../../plugins/x_highpass/src/metadata.rs"]
mod x_highpass;
#[path = "../../plugins/x_lowpass/src/metadata.rs"]
mod x_lowpass;
#[path = "../../plugins/x_notch/src/metadata.rs"]
mod x_notch;
#[path = "../../plugins/x_region/src/metadata.rs"]
mod x_region;
#[path = "../../plugins/y_bandpass/src/metadata.rs"]
mod y_bandpass;
#[path = "../../plugins/y_highpass/src/metadata.rs"]
mod y_highpass;
#[path = "../../plugins/y_lowpass/src/metadata.rs"]
mod y_lowpass;
#[path = "../../plugins/y_not_bandpass/src/metadata.rs"]
mod y_not_bandpass;
#[path = "../../plugins/y_not_highpass/src/metadata.rs"]
mod y_not_highpass;
#[path = "../../plugins/y_not_lowpass/src/metadata.rs"]
mod y_not_lowpass;
#[path = "../../plugins/y_not_notch/src/metadata.rs"]
mod y_not_notch;
#[path = "../../plugins/y_notch/src/metadata.rs"]
mod y_notch;
#[path = "../../plugins/z_acid_lowpass/src/metadata.rs"]
mod z_acid_lowpass;
#[path = "../../plugins/z_bandpass/src/metadata.rs"]
mod z_bandpass;
#[path = "../../plugins/z_bandpass2/src/metadata.rs"]
mod z_bandpass2;
#[path = "../../plugins/z_highpass/src/metadata.rs"]
mod z_highpass;
#[path = "../../plugins/z_highpass2/src/metadata.rs"]
mod z_highpass2;
#[path = "../../plugins/z_lowpass/src/metadata.rs"]
mod z_lowpass;
#[path = "../../plugins/z_lowpass2/src/metadata.rs"]
mod z_lowpass2;
#[path = "../../plugins/z_notch/src/metadata.rs"]
mod z_notch;
#[path = "../../plugins/z_notch2/src/metadata.rs"]
mod z_notch2;
#[path = "../../plugins/z_output_stage/src/metadata.rs"]
mod z_output_stage;
#[path = "../../plugins/z_region/src/metadata.rs"]
mod z_region;
#[path = "../../plugins/z_region2/src/metadata.rs"]
mod z_region2;
#[path = "../../plugins/zoom/src/metadata.rs"]
mod zoom;
/// Effect crate directory names in stable catalog order.
#[doc(hidden)]
pub static MODULES: &[&str] = &[
    "ad_clip7",
    "ad_clip8",
    "ad_clip9",
    "adt",
    "a_quick_voice_clip",
    "acceleration",
    "acceleration2",
    "air",
    "air2",
    "air3",
    "air4",
    "angle_eq",
    "angle_filter",
    "apicolypse",
    "atmosphere_buss",
    "atmosphere_channel",
    "aura",
    "auto_pan",
    "aver_matrix",
    "average",
    "balanced",
    "bass_amp",
    "bass_drive",
    "bass_kit",
    "baxandall",
    "baxandall2",
    "baxandall3",
    "beam",
    "bez_eq",
    "bez_eq2",
    "bez_eq3",
    "bez_eq4",
    "bezi_comp",
    "bezi_comp_mono",
    "big_amp",
    "biquad",
    "biquad2",
    "biquad_double",
    "biquad_hi_lo",
    "biquad_non_lin",
    "biquad_one_half",
    "biquad_plus",
    "biquad_stack",
    "biquad_stereo",
    "biquad_triple",
    "bit_dual_pan",
    "bit_glitter",
    "bit_shift_gain",
    "bit_shift_pan",
    "bite",
    "block_party",
    "brass_rider",
    "bright_ambience",
    "bright_ambience2",
    "bright_ambience3",
    "build_atpdf",
    "buss_colors4",
    "butter_comp",
    "butter_comp2",
    "c5_raw_buss",
    "c5_raw_channel",
    "c_strip",
    "c_strip2",
    "cabs",
    "cabs2",
    "calibre",
    "cans",
    "cans_aw",
    "capacitor",
    "capacitor2",
    "chamber",
    "chamber2",
    "channel4",
    "channel5",
    "channel6",
    "channel7",
    "channel8",
    "channel9",
    "channel_x",
    "chimey_deluxe",
    "chimey_guitar",
    "chimey_guitar2",
    "chorus",
    "chorus_ensemble",
    "chrome_oxide",
    "cider",
    "clear_coat",
    "clip_only",
    "clip_only2",
    "clip_only3",
    "clip_softly",
    "cloud_coat",
    "coils",
    "coils2",
    "cojones",
    "compresaturator",
    "console0_buss",
    "console0_channel",
    "console4_buss",
    "console4_channel",
    "console5_buss",
    "console5_channel",
    "console5_dark_ch",
    "console6_buss",
    "console6_channel",
    "console7_buss",
    "console7_cascade",
    "console7_channel",
    "console7_crunch",
    "console8_buss_hype",
    "console8_buss_in",
    "console8_buss_out",
    "console8_channel_hype",
    "console8_channel_in",
    "console8_channel_out",
    "console8_lite_buss",
    "console8_lite_channel",
    "console8_sub_hype",
    "console8_sub_in",
    "console8_sub_out",
    "console9_buss",
    "console9_buss_mono",
    "console9_channel",
    "console9_channel_mono",
    "console_h_buss",
    "console_h_channel",
    "console_h_pre",
    "console_la_buss",
    "console_la_channel",
    "console_mc_buss",
    "console_mc_channel",
    "console_md_buss",
    "console_md_channel",
    "console_r",
    "console_r_mono",
    "console_x2_buss",
    "console_x2_channel",
    "console_x2_pre",
    "console_x3",
    "console_x3_mono",
    "console_x_buss",
    "console_x_channel",
    "console_x_pre",
    "content_hide_d",
    "cream_coat",
    "creature",
    "crick_bass",
    "crunch_coat",
    "crunchy_groove_wear",
    "crystal",
    "dc_voltage",
    "dark",
    "dark_noise",
    "dattorro",
    "de_bess",
    "de_bez",
    "de_crackle",
    "de_ess",
    "de_hiss",
    "de_noise",
    "de_rez",
    "de_rez2",
    "de_rez3",
    "de_rez4",
    "de_rez5",
    "deckwrecka",
    "density",
    "density2",
    "density3",
    "desk",
    "desk4",
    "digital_black",
    "dirt",
    "discontapeity",
    "discontinuity",
    "disintegrate",
    "distance",
    "distance2",
    "distance3",
    "distortion",
    "dither_float",
    "dither_me_diskers",
    "dither_me_timbers",
    "ditherbox",
    "donut",
    "double_paul",
    "doublelay",
    "drive",
    "drum_slam",
    "dub_center",
    "dub_plate",
    "dub_plate2",
    "dub_sub",
    "dub_sub2",
    "dubly",
    "dubly2",
    "dubly3",
    "dust_bunny",
    "dynamics",
    "dynamics2",
    "dynamics2_mono",
    "dynamics3",
    "dynamics3_mono",
    "dynamics4",
    "dynamics4_mono",
    "dynamics_mono",
    "dyno",
    "eq",
    "echojam",
    "ed_is_dim",
    "edge",
    "elation",
    "electro_hat",
    "elliptical",
    "energy",
    "energy2",
    "ensemble",
    "every_console",
    "every_slew",
    "every_trim",
    "exciter",
    "facet",
    "fast_distance",
    "fast_distance2",
    "fat_eq",
    "fathom_five",
    "final_clip",
    "fire_amp",
    "flipity",
    "floor",
    "flutter",
    "flutter2",
    "focus",
    "fracture",
    "fracture2",
    "from_tape",
    "galactic",
    "galactic2",
    "galactic3",
    "galactic_vibe",
    "gatelinked",
    "gatelope",
    "glitch_shifter",
    "golden_slew",
    "golem",
    "grind_amp",
    "gringer",
    "groove_wear",
    "guitar_conditioner",
    "hard_vacuum",
    "herme_trim",
    "hermepass",
    "high_gloss_dither",
    "high_impact",
    "highpass",
    "highpass2",
    "hip_crush",
    "holt",
    "holt2",
    "hombre",
    "huge",
    "hull",
    "hull2",
    "hype",
    "hypersoft",
    "hyperson_x",
    "hypersonic",
    "infinity",
    "infinity2",
    "inflamer",
    "infrasonic",
    "interstage",
    "iron_oxide5",
    "iron_oxide_classic",
    "iron_oxide_classic2",
    "isolator",
    "isolator2",
    "isolator3",
    "kalman",
    "lr_convolve",
    "lr_convolve2",
    "lr_convolve3",
    "lr_flip_timer",
    "lead_amp",
    "lefto_mono",
    "lil_amp",
    "logical4",
    "longhand",
    "loud",
    "lowpass",
    "lowpass2",
    "luxor",
    "ms_flip_timer",
    "mv",
    "mv2",
    "mack_eq",
    "mackity",
    "mastering",
    "mastering2",
    "mastering_mono",
    "matrix_verb",
    "melt",
    "meltdown",
    "mid_amp",
    "mid_bump",
    "mid_side",
    "mo_noam",
    "mojo",
    "monitoring",
    "monitoring2",
    "monitoring3",
    "multi_band_distortion",
    "nc_seventeen",
    "naturalize_dither",
    "neverland",
    "nikola",
    "node_dither",
    "noise",
    "nonlinear_space",
    "not_just_another_cd",
    "not_just_another_dither",
    "one_corner_clip",
    "orbit_kick",
    "orbit_kick_mono",
    "overheads",
    "pd_buss",
    "pd_channel",
    "pafnuty",
    "pafnuty2",
    "parametric",
    "paul_dither",
    "paul_wide",
    "peaks_only",
    "pear",
    "pear2",
    "pear_eq",
    "pear_lite_eq",
    "phase_nudge",
    "pitch_delay",
    "pitch_nasty",
    "platinum_slew",
    "pocket_verbs",
    "pockey",
    "pockey2",
    "podcast",
    "podcast_deluxe",
    "point",
    "pointy_deluxe",
    "pointy_deluxe2",
    "pointy_guitar",
    "pop",
    "pop2",
    "pop3",
    "pop3_mono",
    "power_sag",
    "power_sag2",
    "precious",
    "preponderant",
    "pressure4",
    "pressure4_mono",
    "pressure5",
    "pressure6",
    "pressure6_mono",
    "prime_fir",
    "punchy_deluxe",
    "punchy_deluxe2",
    "punchy_guitar",
    "purest_air",
    "purest_console2_buss",
    "purest_console2_channel",
    "purest_console3_buss",
    "purest_console3_channel",
    "purest_console4",
    "purest_console4_buss",
    "purest_console4_channel",
    "purest_console4_mono",
    "purest_console_buss",
    "purest_console_channel",
    "purest_drive",
    "purest_dual_pan",
    "purest_echo",
    "purest_fade",
    "purest_gain",
    "purest_saturation",
    "purest_squish",
    "purest_warm",
    "purest_warm2",
    "purest_warm3",
    "pyewacket",
    "pyewacket_mono",
    "raw_glitters",
    "raw_timbers",
    "recurve",
    "remap",
    "res_eq",
    "res_eq2",
    "retro_bass",
    "reverb",
    "righteous4",
    "righto_mono",
    "ring_modulator",
    "ring_modulator_mono",
    "sample_delay",
    "sample_undelay",
    "shape",
    "short_buss",
    "side_dull",
    "sidepass",
    "silhouette",
    "silken",
    "sinew",
    "single_ended_triode",
    "slew",
    "slew2",
    "slew3",
    "slew4",
    "slew_only",
    "slew_sonic",
    "smooth",
    "smooth_eq",
    "smooth_eq2",
    "smooth_eq3",
    "soft_clock",
    "soft_clock2",
    "soft_clock3",
    "soft_gate",
    "soft_gate_mono",
    "spatialize_dither",
    "spiral",
    "spiral2",
    "spiral3",
    "square_root",
    "srsly",
    "srsly2",
    "srsly3",
    "star_child",
    "star_child2",
    "stereo_chorus",
    "stereo_doubler",
    "stereo_ensemble",
    "stereo_fx",
    "stone_fire_comp",
    "stonefire",
    "studio_tan",
    "sub_tight",
    "subs_only",
    "surge",
    "surge_mono",
    "surge_tide",
    "surge_tide_mono",
    "suzan",
    "sweet_wide",
    "sweeten",
    "swell",
    "tpdf_dither",
    "tpdf_wide",
    "take_care",
    "tape",
    "tape_bias",
    "tape_delay",
    "tape_delay2",
    "tape_dither",
    "tape_dust",
    "tape_dust_fix",
    "tape_fat",
    "tape_hack",
    "tape_hack2",
    "tape_hack3",
    "texturize",
    "texturize_ms",
    "thunder",
    "to_tape5",
    "to_tape6",
    "to_tape7",
    "to_tape7_mono",
    "to_tape8",
    "to_tape8_mono",
    "to_tape9",
    "to_tape9_mono",
    "to_vinyl4",
    "tone_slant",
    "trans_desk",
    "tremo_square",
    "tremolo",
    "trianglizer",
    "triple_spread",
    "tube",
    "tube2",
    "tube_desk",
    "ultralight",
    "ultralight2",
    "ultralight3",
    "ultrason_x",
    "ultrasonic",
    "ultrasonic_lite",
    "ultrasonic_med",
    "un_box",
    "vari_mu",
    "verb_sevens",
    "verb_sixes",
    "verb_thic",
    "verb_tiny",
    "verbity",
    "verbity2",
    "vibrato",
    "vinyl_dither",
    "voice_of_the_starship",
    "voice_trick",
    "weave",
    "weight",
    "wider",
    "wolfbot",
    "wooden_box",
    "wooden_chest",
    "x2_buss",
    "x_bandpass",
    "x_highpass",
    "x_lowpass",
    "x_notch",
    "x_region",
    "y_bandpass",
    "y_highpass",
    "y_lowpass",
    "y_not_bandpass",
    "y_not_highpass",
    "y_not_lowpass",
    "y_not_notch",
    "y_notch",
    "z_acid_lowpass",
    "z_bandpass",
    "z_bandpass2",
    "z_highpass",
    "z_highpass2",
    "z_lowpass",
    "z_lowpass2",
    "z_notch",
    "z_notch2",
    "z_output_stage",
    "z_region",
    "z_region2",
    "zoom",
    "curve",
    "curvemono",
    "k_alien_spaceship",
    "k_beyond",
    "k_cathedral",
    "k_cathedral2",
    "k_cathedral3",
    "k_cathedral4",
    "k_cathedral5",
    "k_chamber_ar",
    "k_cosmos",
    "k_cyber_city",
    "k_guitar_hall",
    "k_guitar_hall2",
    "k_plate140",
    "k_plate240",
    "k_plate_a",
    "k_plate_b",
    "k_plate_c",
    "k_plate_d",
    "k_rockstar",
    "k_rockstar2",
    "k_station",
    "k_wood_room",
    "u_law_decode",
    "u_law_encode",
    "clip_only3_mod",
    "madoggy",
    "slew4_mod",
];

/// Host metadata in the same order as the effect crate directories.
pub static CATALOG: &[Metadata] = &[
    ad_clip7::METADATA,
    ad_clip8::METADATA,
    ad_clip9::METADATA,
    adt::METADATA,
    a_quick_voice_clip::METADATA,
    acceleration::METADATA,
    acceleration2::METADATA,
    air::METADATA,
    air2::METADATA,
    air3::METADATA,
    air4::METADATA,
    angle_eq::METADATA,
    angle_filter::METADATA,
    apicolypse::METADATA,
    atmosphere_buss::METADATA,
    atmosphere_channel::METADATA,
    aura::METADATA,
    auto_pan::METADATA,
    aver_matrix::METADATA,
    average::METADATA,
    balanced::METADATA,
    bass_amp::METADATA,
    bass_drive::METADATA,
    bass_kit::METADATA,
    baxandall::METADATA,
    baxandall2::METADATA,
    baxandall3::METADATA,
    beam::METADATA,
    bez_eq::METADATA,
    bez_eq2::METADATA,
    bez_eq3::METADATA,
    bez_eq4::METADATA,
    bezi_comp::METADATA,
    bezi_comp_mono::METADATA,
    big_amp::METADATA,
    biquad::METADATA,
    biquad2::METADATA,
    biquad_double::METADATA,
    biquad_hi_lo::METADATA,
    biquad_non_lin::METADATA,
    biquad_one_half::METADATA,
    biquad_plus::METADATA,
    biquad_stack::METADATA,
    biquad_stereo::METADATA,
    biquad_triple::METADATA,
    bit_dual_pan::METADATA,
    bit_glitter::METADATA,
    bit_shift_gain::METADATA,
    bit_shift_pan::METADATA,
    bite::METADATA,
    block_party::METADATA,
    brass_rider::METADATA,
    bright_ambience::METADATA,
    bright_ambience2::METADATA,
    bright_ambience3::METADATA,
    build_atpdf::METADATA,
    buss_colors4::METADATA,
    butter_comp::METADATA,
    butter_comp2::METADATA,
    c5_raw_buss::METADATA,
    c5_raw_channel::METADATA,
    c_strip::METADATA,
    c_strip2::METADATA,
    cabs::METADATA,
    cabs2::METADATA,
    calibre::METADATA,
    cans::METADATA,
    cans_aw::METADATA,
    capacitor::METADATA,
    capacitor2::METADATA,
    chamber::METADATA,
    chamber2::METADATA,
    channel4::METADATA,
    channel5::METADATA,
    channel6::METADATA,
    channel7::METADATA,
    channel8::METADATA,
    channel9::METADATA,
    channel_x::METADATA,
    chimey_deluxe::METADATA,
    chimey_guitar::METADATA,
    chimey_guitar2::METADATA,
    chorus::METADATA,
    chorus_ensemble::METADATA,
    chrome_oxide::METADATA,
    cider::METADATA,
    clear_coat::METADATA,
    clip_only::METADATA,
    clip_only2::METADATA,
    clip_only3::METADATA,
    clip_softly::METADATA,
    cloud_coat::METADATA,
    coils::METADATA,
    coils2::METADATA,
    cojones::METADATA,
    compresaturator::METADATA,
    console0_buss::METADATA,
    console0_channel::METADATA,
    console4_buss::METADATA,
    console4_channel::METADATA,
    console5_buss::METADATA,
    console5_channel::METADATA,
    console5_dark_ch::METADATA,
    console6_buss::METADATA,
    console6_channel::METADATA,
    console7_buss::METADATA,
    console7_cascade::METADATA,
    console7_channel::METADATA,
    console7_crunch::METADATA,
    console8_buss_hype::METADATA,
    console8_buss_in::METADATA,
    console8_buss_out::METADATA,
    console8_channel_hype::METADATA,
    console8_channel_in::METADATA,
    console8_channel_out::METADATA,
    console8_lite_buss::METADATA,
    console8_lite_channel::METADATA,
    console8_sub_hype::METADATA,
    console8_sub_in::METADATA,
    console8_sub_out::METADATA,
    console9_buss::METADATA,
    console9_buss_mono::METADATA,
    console9_channel::METADATA,
    console9_channel_mono::METADATA,
    console_h_buss::METADATA,
    console_h_channel::METADATA,
    console_h_pre::METADATA,
    console_la_buss::METADATA,
    console_la_channel::METADATA,
    console_mc_buss::METADATA,
    console_mc_channel::METADATA,
    console_md_buss::METADATA,
    console_md_channel::METADATA,
    console_r::METADATA,
    console_r_mono::METADATA,
    console_x2_buss::METADATA,
    console_x2_channel::METADATA,
    console_x2_pre::METADATA,
    console_x3::METADATA,
    console_x3_mono::METADATA,
    console_x_buss::METADATA,
    console_x_channel::METADATA,
    console_x_pre::METADATA,
    content_hide_d::METADATA,
    cream_coat::METADATA,
    creature::METADATA,
    crick_bass::METADATA,
    crunch_coat::METADATA,
    crunchy_groove_wear::METADATA,
    crystal::METADATA,
    dc_voltage::METADATA,
    dark::METADATA,
    dark_noise::METADATA,
    dattorro::METADATA,
    de_bess::METADATA,
    de_bez::METADATA,
    de_crackle::METADATA,
    de_ess::METADATA,
    de_hiss::METADATA,
    de_noise::METADATA,
    de_rez::METADATA,
    de_rez2::METADATA,
    de_rez3::METADATA,
    de_rez4::METADATA,
    de_rez5::METADATA,
    deckwrecka::METADATA,
    density::METADATA,
    density2::METADATA,
    density3::METADATA,
    desk::METADATA,
    desk4::METADATA,
    digital_black::METADATA,
    dirt::METADATA,
    discontapeity::METADATA,
    discontinuity::METADATA,
    disintegrate::METADATA,
    distance::METADATA,
    distance2::METADATA,
    distance3::METADATA,
    distortion::METADATA,
    dither_float::METADATA,
    dither_me_diskers::METADATA,
    dither_me_timbers::METADATA,
    ditherbox::METADATA,
    donut::METADATA,
    double_paul::METADATA,
    doublelay::METADATA,
    drive::METADATA,
    drum_slam::METADATA,
    dub_center::METADATA,
    dub_plate::METADATA,
    dub_plate2::METADATA,
    dub_sub::METADATA,
    dub_sub2::METADATA,
    dubly::METADATA,
    dubly2::METADATA,
    dubly3::METADATA,
    dust_bunny::METADATA,
    dynamics::METADATA,
    dynamics2::METADATA,
    dynamics2_mono::METADATA,
    dynamics3::METADATA,
    dynamics3_mono::METADATA,
    dynamics4::METADATA,
    dynamics4_mono::METADATA,
    dynamics_mono::METADATA,
    dyno::METADATA,
    eq::METADATA,
    echojam::METADATA,
    ed_is_dim::METADATA,
    edge::METADATA,
    elation::METADATA,
    electro_hat::METADATA,
    elliptical::METADATA,
    energy::METADATA,
    energy2::METADATA,
    ensemble::METADATA,
    every_console::METADATA,
    every_slew::METADATA,
    every_trim::METADATA,
    exciter::METADATA,
    facet::METADATA,
    fast_distance::METADATA,
    fast_distance2::METADATA,
    fat_eq::METADATA,
    fathom_five::METADATA,
    final_clip::METADATA,
    fire_amp::METADATA,
    flipity::METADATA,
    floor::METADATA,
    flutter::METADATA,
    flutter2::METADATA,
    focus::METADATA,
    fracture::METADATA,
    fracture2::METADATA,
    from_tape::METADATA,
    galactic::METADATA,
    galactic2::METADATA,
    galactic3::METADATA,
    galactic_vibe::METADATA,
    gatelinked::METADATA,
    gatelope::METADATA,
    glitch_shifter::METADATA,
    golden_slew::METADATA,
    golem::METADATA,
    grind_amp::METADATA,
    gringer::METADATA,
    groove_wear::METADATA,
    guitar_conditioner::METADATA,
    hard_vacuum::METADATA,
    herme_trim::METADATA,
    hermepass::METADATA,
    high_gloss_dither::METADATA,
    high_impact::METADATA,
    highpass::METADATA,
    highpass2::METADATA,
    hip_crush::METADATA,
    holt::METADATA,
    holt2::METADATA,
    hombre::METADATA,
    huge::METADATA,
    hull::METADATA,
    hull2::METADATA,
    hype::METADATA,
    hypersoft::METADATA,
    hyperson_x::METADATA,
    hypersonic::METADATA,
    infinity::METADATA,
    infinity2::METADATA,
    inflamer::METADATA,
    infrasonic::METADATA,
    interstage::METADATA,
    iron_oxide5::METADATA,
    iron_oxide_classic::METADATA,
    iron_oxide_classic2::METADATA,
    isolator::METADATA,
    isolator2::METADATA,
    isolator3::METADATA,
    kalman::METADATA,
    lr_convolve::METADATA,
    lr_convolve2::METADATA,
    lr_convolve3::METADATA,
    lr_flip_timer::METADATA,
    lead_amp::METADATA,
    lefto_mono::METADATA,
    lil_amp::METADATA,
    logical4::METADATA,
    longhand::METADATA,
    loud::METADATA,
    lowpass::METADATA,
    lowpass2::METADATA,
    luxor::METADATA,
    ms_flip_timer::METADATA,
    mv::METADATA,
    mv2::METADATA,
    mack_eq::METADATA,
    mackity::METADATA,
    mastering::METADATA,
    mastering2::METADATA,
    mastering_mono::METADATA,
    matrix_verb::METADATA,
    melt::METADATA,
    meltdown::METADATA,
    mid_amp::METADATA,
    mid_bump::METADATA,
    mid_side::METADATA,
    mo_noam::METADATA,
    mojo::METADATA,
    monitoring::METADATA,
    monitoring2::METADATA,
    monitoring3::METADATA,
    multi_band_distortion::METADATA,
    nc_seventeen::METADATA,
    naturalize_dither::METADATA,
    neverland::METADATA,
    nikola::METADATA,
    node_dither::METADATA,
    noise::METADATA,
    nonlinear_space::METADATA,
    not_just_another_cd::METADATA,
    not_just_another_dither::METADATA,
    one_corner_clip::METADATA,
    orbit_kick::METADATA,
    orbit_kick_mono::METADATA,
    overheads::METADATA,
    pd_buss::METADATA,
    pd_channel::METADATA,
    pafnuty::METADATA,
    pafnuty2::METADATA,
    parametric::METADATA,
    paul_dither::METADATA,
    paul_wide::METADATA,
    peaks_only::METADATA,
    pear::METADATA,
    pear2::METADATA,
    pear_eq::METADATA,
    pear_lite_eq::METADATA,
    phase_nudge::METADATA,
    pitch_delay::METADATA,
    pitch_nasty::METADATA,
    platinum_slew::METADATA,
    pocket_verbs::METADATA,
    pockey::METADATA,
    pockey2::METADATA,
    podcast::METADATA,
    podcast_deluxe::METADATA,
    point::METADATA,
    pointy_deluxe::METADATA,
    pointy_deluxe2::METADATA,
    pointy_guitar::METADATA,
    pop::METADATA,
    pop2::METADATA,
    pop3::METADATA,
    pop3_mono::METADATA,
    power_sag::METADATA,
    power_sag2::METADATA,
    precious::METADATA,
    preponderant::METADATA,
    pressure4::METADATA,
    pressure4_mono::METADATA,
    pressure5::METADATA,
    pressure6::METADATA,
    pressure6_mono::METADATA,
    prime_fir::METADATA,
    punchy_deluxe::METADATA,
    punchy_deluxe2::METADATA,
    punchy_guitar::METADATA,
    purest_air::METADATA,
    purest_console2_buss::METADATA,
    purest_console2_channel::METADATA,
    purest_console3_buss::METADATA,
    purest_console3_channel::METADATA,
    purest_console4::METADATA,
    purest_console4_buss::METADATA,
    purest_console4_channel::METADATA,
    purest_console4_mono::METADATA,
    purest_console_buss::METADATA,
    purest_console_channel::METADATA,
    purest_drive::METADATA,
    purest_dual_pan::METADATA,
    purest_echo::METADATA,
    purest_fade::METADATA,
    purest_gain::METADATA,
    purest_saturation::METADATA,
    purest_squish::METADATA,
    purest_warm::METADATA,
    purest_warm2::METADATA,
    purest_warm3::METADATA,
    pyewacket::METADATA,
    pyewacket_mono::METADATA,
    raw_glitters::METADATA,
    raw_timbers::METADATA,
    recurve::METADATA,
    remap::METADATA,
    res_eq::METADATA,
    res_eq2::METADATA,
    retro_bass::METADATA,
    reverb::METADATA,
    righteous4::METADATA,
    righto_mono::METADATA,
    ring_modulator::METADATA,
    ring_modulator_mono::METADATA,
    sample_delay::METADATA,
    sample_undelay::METADATA,
    shape::METADATA,
    short_buss::METADATA,
    side_dull::METADATA,
    sidepass::METADATA,
    silhouette::METADATA,
    silken::METADATA,
    sinew::METADATA,
    single_ended_triode::METADATA,
    slew::METADATA,
    slew2::METADATA,
    slew3::METADATA,
    slew4::METADATA,
    slew_only::METADATA,
    slew_sonic::METADATA,
    smooth::METADATA,
    smooth_eq::METADATA,
    smooth_eq2::METADATA,
    smooth_eq3::METADATA,
    soft_clock::METADATA,
    soft_clock2::METADATA,
    soft_clock3::METADATA,
    soft_gate::METADATA,
    soft_gate_mono::METADATA,
    spatialize_dither::METADATA,
    spiral::METADATA,
    spiral2::METADATA,
    spiral3::METADATA,
    square_root::METADATA,
    srsly::METADATA,
    srsly2::METADATA,
    srsly3::METADATA,
    star_child::METADATA,
    star_child2::METADATA,
    stereo_chorus::METADATA,
    stereo_doubler::METADATA,
    stereo_ensemble::METADATA,
    stereo_fx::METADATA,
    stone_fire_comp::METADATA,
    stonefire::METADATA,
    studio_tan::METADATA,
    sub_tight::METADATA,
    subs_only::METADATA,
    surge::METADATA,
    surge_mono::METADATA,
    surge_tide::METADATA,
    surge_tide_mono::METADATA,
    suzan::METADATA,
    sweet_wide::METADATA,
    sweeten::METADATA,
    swell::METADATA,
    tpdf_dither::METADATA,
    tpdf_wide::METADATA,
    take_care::METADATA,
    tape::METADATA,
    tape_bias::METADATA,
    tape_delay::METADATA,
    tape_delay2::METADATA,
    tape_dither::METADATA,
    tape_dust::METADATA,
    tape_dust_fix::METADATA,
    tape_fat::METADATA,
    tape_hack::METADATA,
    tape_hack2::METADATA,
    tape_hack3::METADATA,
    texturize::METADATA,
    texturize_ms::METADATA,
    thunder::METADATA,
    to_tape5::METADATA,
    to_tape6::METADATA,
    to_tape7::METADATA,
    to_tape7_mono::METADATA,
    to_tape8::METADATA,
    to_tape8_mono::METADATA,
    to_tape9::METADATA,
    to_tape9_mono::METADATA,
    to_vinyl4::METADATA,
    tone_slant::METADATA,
    trans_desk::METADATA,
    tremo_square::METADATA,
    tremolo::METADATA,
    trianglizer::METADATA,
    triple_spread::METADATA,
    tube::METADATA,
    tube2::METADATA,
    tube_desk::METADATA,
    ultralight::METADATA,
    ultralight2::METADATA,
    ultralight3::METADATA,
    ultrason_x::METADATA,
    ultrasonic::METADATA,
    ultrasonic_lite::METADATA,
    ultrasonic_med::METADATA,
    un_box::METADATA,
    vari_mu::METADATA,
    verb_sevens::METADATA,
    verb_sixes::METADATA,
    verb_thic::METADATA,
    verb_tiny::METADATA,
    verbity::METADATA,
    verbity2::METADATA,
    vibrato::METADATA,
    vinyl_dither::METADATA,
    voice_of_the_starship::METADATA,
    voice_trick::METADATA,
    weave::METADATA,
    weight::METADATA,
    wider::METADATA,
    wolfbot::METADATA,
    wooden_box::METADATA,
    wooden_chest::METADATA,
    x2_buss::METADATA,
    x_bandpass::METADATA,
    x_highpass::METADATA,
    x_lowpass::METADATA,
    x_notch::METADATA,
    x_region::METADATA,
    y_bandpass::METADATA,
    y_highpass::METADATA,
    y_lowpass::METADATA,
    y_not_bandpass::METADATA,
    y_not_highpass::METADATA,
    y_not_lowpass::METADATA,
    y_not_notch::METADATA,
    y_notch::METADATA,
    z_acid_lowpass::METADATA,
    z_bandpass::METADATA,
    z_bandpass2::METADATA,
    z_highpass::METADATA,
    z_highpass2::METADATA,
    z_lowpass::METADATA,
    z_lowpass2::METADATA,
    z_notch::METADATA,
    z_notch2::METADATA,
    z_output_stage::METADATA,
    z_region::METADATA,
    z_region2::METADATA,
    zoom::METADATA,
    curve::METADATA,
    curvemono::METADATA,
    k_alien_spaceship::METADATA,
    k_beyond::METADATA,
    k_cathedral::METADATA,
    k_cathedral2::METADATA,
    k_cathedral3::METADATA,
    k_cathedral4::METADATA,
    k_cathedral5::METADATA,
    k_chamber_ar::METADATA,
    k_cosmos::METADATA,
    k_cyber_city::METADATA,
    k_guitar_hall::METADATA,
    k_guitar_hall2::METADATA,
    k_plate140::METADATA,
    k_plate240::METADATA,
    k_plate_a::METADATA,
    k_plate_b::METADATA,
    k_plate_c::METADATA,
    k_plate_d::METADATA,
    k_rockstar::METADATA,
    k_rockstar2::METADATA,
    k_station::METADATA,
    k_wood_room::METADATA,
    u_law_decode::METADATA,
    u_law_encode::METADATA,
    clip_only3_mod::METADATA,
    madoggy::METADATA,
    slew4_mod::METADATA,
];

#[cfg(test)]
mod tests {
    use super::{CATALOG, SelectionError, select};

    #[test]
    fn selection_preserves_catalog_order_and_module_pairings() -> Result<(), SelectionError> {
        assert_eq!(select(&[])?.count(), CATALOG.len());
        let names = ["rsSlew4".to_owned(), "PurestGain".to_owned()];
        let selection: Vec<_> = select(&names)?
            .map(|(desc, module)| (desc.name, module))
            .collect();
        assert_eq!(
            selection,
            [("PurestGain", "purest_gain"), ("Slew4", "slew4")]
        );
        Ok(())
    }

    #[test]
    fn selection_rejects_unknown_names_and_alias_duplicates() {
        assert_eq!(
            select(&["slew4".into()]).err(),
            Some(SelectionError::Unknown("slew4".into()))
        );
        assert_eq!(
            select(&["Slew4".into(), "rsSlew4".into()]).err(),
            Some(SelectionError::Duplicate("Slew4"))
        );
    }
}
