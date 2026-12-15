//! Compile-time registry. Effect identities live beside their respective kernels.
use crate::Descriptor;

mod a_quick_voice_clip;
mod acceleration;
mod acceleration2;
mod ad_clip7;
mod ad_clip8;
mod ad_clip9;
mod adt;
mod air;
mod air2;
mod air3;
mod air4;
mod angle_eq;
mod angle_filter;
mod apicolypse;
mod atmosphere_buss;
mod atmosphere_channel;
mod aura;
mod auto_pan;
mod aver_matrix;
mod average;
mod balanced;
mod bass_amp;
mod bass_drive;
mod bass_kit;
mod baxandall;
mod baxandall2;
mod baxandall3;
mod beam;
mod bez_eq;
mod bez_eq2;
mod bez_eq3;
mod bez_eq4;
mod bezi_comp;
mod bezi_comp_mono;
mod big_amp;
mod biquad;
mod biquad2;
mod biquad_double;
mod biquad_hi_lo;
mod biquad_non_lin;
mod biquad_one_half;
mod biquad_plus;
mod biquad_stack;
mod biquad_stereo;
mod biquad_triple;
mod bit_dual_pan;
mod bit_glitter;
mod bit_shift_gain;
mod bit_shift_pan;
mod bite;
mod block_party;
mod brass_rider;
mod bright_ambience;
mod bright_ambience2;
mod bright_ambience3;
mod build_atpdf;
mod buss_colors4;
mod butter_comp;
mod butter_comp2;
mod c5_raw_buss;
mod c5_raw_channel;
mod c_strip;
mod c_strip2;
mod cabs;
mod cabs2;
mod calibre;
mod cans;
mod cans_aw;
mod capacitor;
mod capacitor2;
mod chamber;
mod chamber2;
mod channel4;
mod channel5;
mod channel6;
mod channel7;
mod channel8;
mod channel9;
mod channel_x;
mod chimey_deluxe;
mod chimey_guitar;
mod chimey_guitar2;
mod chorus;
mod chorus_ensemble;
mod chrome_oxide;
mod cider;
mod clear_coat;
mod clip_only;
mod clip_only2;
mod clip_only3;
mod clip_only3_mod;
mod clip_softly;
mod cloud_coat;
mod coils;
mod coils2;
mod cojones;
mod compresaturator;
mod console0_buss;
mod console0_channel;
mod console4_buss;
mod console4_channel;
mod console5_buss;
mod console5_channel;
mod console5_dark_ch;
mod console6_buss;
mod console6_channel;
mod console7_buss;
mod console7_cascade;
mod console7_channel;
mod console7_crunch;
mod console8_buss_hype;
mod console8_buss_in;
mod console8_buss_out;
mod console8_channel_hype;
mod console8_channel_in;
mod console8_channel_out;
mod console8_lite_buss;
mod console8_lite_channel;
mod console8_sub_hype;
mod console8_sub_in;
mod console8_sub_out;
mod console9_buss;
mod console9_buss_mono;
mod console9_channel;
mod console9_channel_mono;
mod console_h_buss;
mod console_h_channel;
mod console_h_pre;
mod console_la_buss;
mod console_la_channel;
mod console_mc_buss;
mod console_mc_channel;
mod console_md_buss;
mod console_md_channel;
mod console_r;
mod console_r_mono;
mod console_x2_buss;
mod console_x2_channel;
mod console_x2_pre;
mod console_x3;
mod console_x3_mono;
mod console_x_buss;
mod console_x_channel;
mod console_x_pre;
mod content_hide_d;
mod cream_coat;
mod creature;
mod crick_bass;
mod crunch_coat;
mod crunchy_groove_wear;
mod crystal;
mod curve;
mod curvemono;
mod dark;
mod dark_noise;
mod dattorro;
mod dc_voltage;
mod de_bess;
mod de_bez;
mod de_crackle;
mod de_ess;
mod de_hiss;
mod de_noise;
mod de_rez;
mod de_rez2;
mod de_rez3;
mod de_rez4;
mod de_rez5;
mod deckwrecka;
mod density;
mod density2;
mod density3;
mod desk;
mod desk4;
mod digital_black;
mod dirt;
mod discontapeity;
mod discontinuity;
mod disintegrate;
mod distance;
mod distance2;
mod distance3;
mod distortion;
mod dither_float;
mod dither_me_diskers;
mod dither_me_timbers;
mod ditherbox;
mod donut;
mod double_paul;
mod doublelay;
mod drive;
mod drum_slam;
mod dub_center;
mod dub_plate;
mod dub_plate2;
mod dub_sub;
mod dub_sub2;
mod dubly;
mod dubly2;
mod dubly3;
mod dust_bunny;
mod dynamics;
mod dynamics2;
mod dynamics2_mono;
mod dynamics3;
mod dynamics3_mono;
mod dynamics4;
mod dynamics4_mono;
mod dynamics_mono;
mod dyno;
mod echojam;
mod ed_is_dim;
mod edge;
mod elation;
mod electro_hat;
mod elliptical;
mod energy;
mod energy2;
mod ensemble;
mod eq;
mod every_console;
mod every_slew;
mod every_trim;
mod exciter;
mod facet;
mod fast_distance;
mod fast_distance2;
mod fat_eq;
mod fathom_five;
mod final_clip;
mod fire_amp;
mod flipity;
mod floor;
mod flutter;
mod flutter2;
mod focus;
mod fracture;
mod fracture2;
mod from_tape;
mod galactic;
mod galactic2;
mod galactic3;
mod galactic_vibe;
mod gatelinked;
mod gatelope;
mod glitch_shifter;
mod golden_slew;
mod golem;
mod grind_amp;
mod gringer;
mod groove_wear;
mod guitar_conditioner;
mod hard_vacuum;
mod herme_trim;
mod hermepass;
mod high_gloss_dither;
mod high_impact;
mod highpass;
mod highpass2;
mod hip_crush;
mod holt;
mod holt2;
mod hombre;
mod huge;
mod hull;
mod hull2;
mod hype;
mod hypersoft;
mod hyperson_x;
mod hypersonic;
mod infinity;
mod infinity2;
mod inflamer;
mod infrasonic;
mod interstage;
mod iron_oxide5;
mod iron_oxide_classic;
mod iron_oxide_classic2;
mod isolator;
mod isolator2;
mod isolator3;
mod k_alien_spaceship;
mod k_beyond;
mod k_cathedral;
mod k_cathedral2;
mod k_cathedral3;
mod k_cathedral4;
mod k_cathedral5;
mod k_chamber_ar;
mod k_cosmos;
mod k_cyber_city;
mod k_guitar_hall;
mod k_guitar_hall2;
mod k_plate140;
mod k_plate240;
mod k_plate_a;
mod k_plate_b;
mod k_plate_c;
mod k_plate_d;
mod k_rockstar;
mod k_rockstar2;
mod k_station;
mod k_wood_room;
mod kalman;
mod lead_amp;
mod lefto_mono;
mod lil_amp;
mod logical4;
mod longhand;
mod loud;
mod lowpass;
mod lowpass2;
mod lr_convolve;
mod lr_convolve2;
mod lr_convolve3;
mod lr_flip_timer;
mod luxor;
mod mack_eq;
mod mackity;
mod madoggy;
mod mastering;
mod mastering2;
mod mastering_mono;
mod matrix_verb;
mod melt;
mod meltdown;
mod mid_amp;
mod mid_bump;
mod mid_side;
mod mo_noam;
mod mojo;
mod monitoring;
mod monitoring2;
mod monitoring3;
mod ms_flip_timer;
mod multi_band_distortion;
mod mv;
mod mv2;
mod naturalize_dither;
mod nc_seventeen;
mod neverland;
mod nikola;
mod node_dither;
mod noise;
mod nonlinear_space;
mod not_just_another_cd;
mod not_just_another_dither;
mod one_corner_clip;
mod orbit_kick;
mod orbit_kick_mono;
mod overheads;
mod pafnuty;
mod pafnuty2;
mod parametric;
mod paul_dither;
mod paul_wide;
mod pd_buss;
mod pd_channel;
mod peaks_only;
mod pear;
mod pear2;
mod pear_eq;
mod pear_lite_eq;
mod phase_nudge;
mod pitch_delay;
mod pitch_nasty;
mod platinum_slew;
mod pocket_verbs;
mod pockey;
mod pockey2;
mod podcast;
mod podcast_deluxe;
mod point;
mod pointy_deluxe;
mod pointy_deluxe2;
mod pointy_guitar;
mod pop;
mod pop2;
mod pop3;
mod pop3_mono;
mod power_sag;
mod power_sag2;
mod precious;
mod preponderant;
mod pressure4;
mod pressure4_mono;
mod pressure5;
mod pressure6;
mod pressure6_mono;
mod prime_fir;
mod punchy_deluxe;
mod punchy_deluxe2;
mod punchy_guitar;
mod purest_air;
mod purest_console2_buss;
mod purest_console2_channel;
mod purest_console3_buss;
mod purest_console3_channel;
mod purest_console4;
mod purest_console4_buss;
mod purest_console4_channel;
mod purest_console4_mono;
mod purest_console_buss;
mod purest_console_channel;
mod purest_drive;
mod purest_dual_pan;
mod purest_echo;
mod purest_fade;
mod purest_gain;
mod purest_saturation;
mod purest_squish;
mod purest_warm;
mod purest_warm2;
mod purest_warm3;
mod pyewacket;
mod pyewacket_mono;
mod raw_glitters;
mod raw_timbers;
mod recurve;
mod remap;
mod res_eq;
mod res_eq2;
mod retro_bass;
mod reverb;
mod righteous4;
mod righto_mono;
mod ring_modulator;
mod ring_modulator_mono;
mod sample_delay;
mod sample_undelay;
mod shape;
mod short_buss;
mod side_dull;
mod sidepass;
mod silhouette;
mod silken;
mod sinew;
mod single_ended_triode;
mod slew;
mod slew2;
mod slew3;
mod slew4;
mod slew4_mod;
mod slew_only;
mod slew_sonic;
mod smooth;
mod smooth_eq;
mod smooth_eq2;
mod smooth_eq3;
mod soft_clock;
mod soft_clock2;
mod soft_clock3;
mod soft_gate;
mod soft_gate_mono;
mod spatialize_dither;
mod spiral;
mod spiral2;
mod spiral3;
mod square_root;
mod srsly;
mod srsly2;
mod srsly3;
mod star_child;
mod star_child2;
mod stereo_chorus;
mod stereo_doubler;
mod stereo_ensemble;
mod stereo_fx;
mod stone_fire_comp;
mod stonefire;
mod studio_tan;
mod sub_tight;
mod subs_only;
mod surge;
mod surge_mono;
mod surge_tide;
mod surge_tide_mono;
mod suzan;
mod sweet_wide;
mod sweeten;
mod swell;
mod take_care;
mod tape;
mod tape_bias;
mod tape_delay;
mod tape_delay2;
mod tape_dither;
mod tape_dust;
mod tape_dust_fix;
mod tape_fat;
mod tape_hack;
mod tape_hack2;
mod tape_hack3;
mod texturize;
mod texturize_ms;
mod thunder;
mod to_tape5;
mod to_tape6;
mod to_tape7;
mod to_tape7_mono;
mod to_tape8;
mod to_tape8_mono;
mod to_tape9;
mod to_tape9_mono;
mod to_vinyl4;
mod tone_slant;
mod tpdf_dither;
mod tpdf_wide;
mod trans_desk;
mod tremo_square;
mod tremolo;
mod trianglizer;
mod triple_spread;
mod tube;
mod tube2;
mod tube_desk;
mod u_law_decode;
mod u_law_encode;
mod ultralight;
mod ultralight2;
mod ultralight3;
mod ultrason_x;
mod ultrasonic;
mod ultrasonic_lite;
mod ultrasonic_med;
mod un_box;
mod vari_mu;
mod verb_sevens;
mod verb_sixes;
mod verb_thic;
mod verb_tiny;
mod verbity;
mod verbity2;
mod vibrato;
mod vinyl_dither;
mod voice_of_the_starship;
mod voice_trick;
mod weave;
mod weight;
mod wider;
mod wolfbot;
mod wooden_box;
mod wooden_chest;
mod x2_buss;
mod x_bandpass;
mod x_highpass;
mod x_lowpass;
mod x_notch;
mod x_region;
mod y_bandpass;
mod y_highpass;
mod y_lowpass;
mod y_not_bandpass;
mod y_not_highpass;
mod y_not_lowpass;
mod y_not_notch;
mod y_notch;
mod z_acid_lowpass;
mod z_bandpass;
mod z_bandpass2;
mod z_highpass;
mod z_highpass2;
mod z_lowpass;
mod z_lowpass2;
mod z_notch;
mod z_notch2;
mod z_output_stage;
mod z_region;
mod z_region2;
mod zoom;

/// Rust source module names in descriptor order for the Mac packager.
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
    // Fork variants follow the upstream catalog to preserve its order.
    "clip_only3_mod",
    "madoggy",
    "slew4_mod",
];

/// All supported effects in stable catalog order.
pub static CATALOG: &[Descriptor] = &[
    ad_clip7::DESCRIPTOR,
    ad_clip8::DESCRIPTOR,
    ad_clip9::DESCRIPTOR,
    adt::DESCRIPTOR,
    a_quick_voice_clip::DESCRIPTOR,
    acceleration::DESCRIPTOR,
    acceleration2::DESCRIPTOR,
    air::DESCRIPTOR,
    air2::DESCRIPTOR,
    air3::DESCRIPTOR,
    air4::DESCRIPTOR,
    angle_eq::DESCRIPTOR,
    angle_filter::DESCRIPTOR,
    apicolypse::DESCRIPTOR,
    atmosphere_buss::DESCRIPTOR,
    atmosphere_channel::DESCRIPTOR,
    aura::DESCRIPTOR,
    auto_pan::DESCRIPTOR,
    aver_matrix::DESCRIPTOR,
    average::DESCRIPTOR,
    balanced::DESCRIPTOR,
    bass_amp::DESCRIPTOR,
    bass_drive::DESCRIPTOR,
    bass_kit::DESCRIPTOR,
    baxandall::DESCRIPTOR,
    baxandall2::DESCRIPTOR,
    baxandall3::DESCRIPTOR,
    beam::DESCRIPTOR,
    bez_eq::DESCRIPTOR,
    bez_eq2::DESCRIPTOR,
    bez_eq3::DESCRIPTOR,
    bez_eq4::DESCRIPTOR,
    bezi_comp::DESCRIPTOR,
    bezi_comp_mono::DESCRIPTOR,
    big_amp::DESCRIPTOR,
    biquad::DESCRIPTOR,
    biquad2::DESCRIPTOR,
    biquad_double::DESCRIPTOR,
    biquad_hi_lo::DESCRIPTOR,
    biquad_non_lin::DESCRIPTOR,
    biquad_one_half::DESCRIPTOR,
    biquad_plus::DESCRIPTOR,
    biquad_stack::DESCRIPTOR,
    biquad_stereo::DESCRIPTOR,
    biquad_triple::DESCRIPTOR,
    bit_dual_pan::DESCRIPTOR,
    bit_glitter::DESCRIPTOR,
    bit_shift_gain::DESCRIPTOR,
    bit_shift_pan::DESCRIPTOR,
    bite::DESCRIPTOR,
    block_party::DESCRIPTOR,
    brass_rider::DESCRIPTOR,
    bright_ambience::DESCRIPTOR,
    bright_ambience2::DESCRIPTOR,
    bright_ambience3::DESCRIPTOR,
    build_atpdf::DESCRIPTOR,
    buss_colors4::DESCRIPTOR,
    butter_comp::DESCRIPTOR,
    butter_comp2::DESCRIPTOR,
    c5_raw_buss::DESCRIPTOR,
    c5_raw_channel::DESCRIPTOR,
    c_strip::DESCRIPTOR,
    c_strip2::DESCRIPTOR,
    cabs::DESCRIPTOR,
    cabs2::DESCRIPTOR,
    calibre::DESCRIPTOR,
    cans::DESCRIPTOR,
    cans_aw::DESCRIPTOR,
    capacitor::DESCRIPTOR,
    capacitor2::DESCRIPTOR,
    chamber::DESCRIPTOR,
    chamber2::DESCRIPTOR,
    channel4::DESCRIPTOR,
    channel5::DESCRIPTOR,
    channel6::DESCRIPTOR,
    channel7::DESCRIPTOR,
    channel8::DESCRIPTOR,
    channel9::DESCRIPTOR,
    channel_x::DESCRIPTOR,
    chimey_deluxe::DESCRIPTOR,
    chimey_guitar::DESCRIPTOR,
    chimey_guitar2::DESCRIPTOR,
    chorus::DESCRIPTOR,
    chorus_ensemble::DESCRIPTOR,
    chrome_oxide::DESCRIPTOR,
    cider::DESCRIPTOR,
    clear_coat::DESCRIPTOR,
    clip_only::DESCRIPTOR,
    clip_only2::DESCRIPTOR,
    clip_only3::DESCRIPTOR,
    clip_softly::DESCRIPTOR,
    cloud_coat::DESCRIPTOR,
    coils::DESCRIPTOR,
    coils2::DESCRIPTOR,
    cojones::DESCRIPTOR,
    compresaturator::DESCRIPTOR,
    console0_buss::DESCRIPTOR,
    console0_channel::DESCRIPTOR,
    console4_buss::DESCRIPTOR,
    console4_channel::DESCRIPTOR,
    console5_buss::DESCRIPTOR,
    console5_channel::DESCRIPTOR,
    console5_dark_ch::DESCRIPTOR,
    console6_buss::DESCRIPTOR,
    console6_channel::DESCRIPTOR,
    console7_buss::DESCRIPTOR,
    console7_cascade::DESCRIPTOR,
    console7_channel::DESCRIPTOR,
    console7_crunch::DESCRIPTOR,
    console8_buss_hype::DESCRIPTOR,
    console8_buss_in::DESCRIPTOR,
    console8_buss_out::DESCRIPTOR,
    console8_channel_hype::DESCRIPTOR,
    console8_channel_in::DESCRIPTOR,
    console8_channel_out::DESCRIPTOR,
    console8_lite_buss::DESCRIPTOR,
    console8_lite_channel::DESCRIPTOR,
    console8_sub_hype::DESCRIPTOR,
    console8_sub_in::DESCRIPTOR,
    console8_sub_out::DESCRIPTOR,
    console9_buss::DESCRIPTOR,
    console9_buss_mono::DESCRIPTOR,
    console9_channel::DESCRIPTOR,
    console9_channel_mono::DESCRIPTOR,
    console_h_buss::DESCRIPTOR,
    console_h_channel::DESCRIPTOR,
    console_h_pre::DESCRIPTOR,
    console_la_buss::DESCRIPTOR,
    console_la_channel::DESCRIPTOR,
    console_mc_buss::DESCRIPTOR,
    console_mc_channel::DESCRIPTOR,
    console_md_buss::DESCRIPTOR,
    console_md_channel::DESCRIPTOR,
    console_r::DESCRIPTOR,
    console_r_mono::DESCRIPTOR,
    console_x2_buss::DESCRIPTOR,
    console_x2_channel::DESCRIPTOR,
    console_x2_pre::DESCRIPTOR,
    console_x3::DESCRIPTOR,
    console_x3_mono::DESCRIPTOR,
    console_x_buss::DESCRIPTOR,
    console_x_channel::DESCRIPTOR,
    console_x_pre::DESCRIPTOR,
    content_hide_d::DESCRIPTOR,
    cream_coat::DESCRIPTOR,
    creature::DESCRIPTOR,
    crick_bass::DESCRIPTOR,
    crunch_coat::DESCRIPTOR,
    crunchy_groove_wear::DESCRIPTOR,
    crystal::DESCRIPTOR,
    dc_voltage::DESCRIPTOR,
    dark::DESCRIPTOR,
    dark_noise::DESCRIPTOR,
    dattorro::DESCRIPTOR,
    de_bess::DESCRIPTOR,
    de_bez::DESCRIPTOR,
    de_crackle::DESCRIPTOR,
    de_ess::DESCRIPTOR,
    de_hiss::DESCRIPTOR,
    de_noise::DESCRIPTOR,
    de_rez::DESCRIPTOR,
    de_rez2::DESCRIPTOR,
    de_rez3::DESCRIPTOR,
    de_rez4::DESCRIPTOR,
    de_rez5::DESCRIPTOR,
    deckwrecka::DESCRIPTOR,
    density::DESCRIPTOR,
    density2::DESCRIPTOR,
    density3::DESCRIPTOR,
    desk::DESCRIPTOR,
    desk4::DESCRIPTOR,
    digital_black::DESCRIPTOR,
    dirt::DESCRIPTOR,
    discontapeity::DESCRIPTOR,
    discontinuity::DESCRIPTOR,
    disintegrate::DESCRIPTOR,
    distance::DESCRIPTOR,
    distance2::DESCRIPTOR,
    distance3::DESCRIPTOR,
    distortion::DESCRIPTOR,
    dither_float::DESCRIPTOR,
    dither_me_diskers::DESCRIPTOR,
    dither_me_timbers::DESCRIPTOR,
    ditherbox::DESCRIPTOR,
    donut::DESCRIPTOR,
    double_paul::DESCRIPTOR,
    doublelay::DESCRIPTOR,
    drive::DESCRIPTOR,
    drum_slam::DESCRIPTOR,
    dub_center::DESCRIPTOR,
    dub_plate::DESCRIPTOR,
    dub_plate2::DESCRIPTOR,
    dub_sub::DESCRIPTOR,
    dub_sub2::DESCRIPTOR,
    dubly::DESCRIPTOR,
    dubly2::DESCRIPTOR,
    dubly3::DESCRIPTOR,
    dust_bunny::DESCRIPTOR,
    dynamics::DESCRIPTOR,
    dynamics2::DESCRIPTOR,
    dynamics2_mono::DESCRIPTOR,
    dynamics3::DESCRIPTOR,
    dynamics3_mono::DESCRIPTOR,
    dynamics4::DESCRIPTOR,
    dynamics4_mono::DESCRIPTOR,
    dynamics_mono::DESCRIPTOR,
    dyno::DESCRIPTOR,
    eq::DESCRIPTOR,
    echojam::DESCRIPTOR,
    ed_is_dim::DESCRIPTOR,
    edge::DESCRIPTOR,
    elation::DESCRIPTOR,
    electro_hat::DESCRIPTOR,
    elliptical::DESCRIPTOR,
    energy::DESCRIPTOR,
    energy2::DESCRIPTOR,
    ensemble::DESCRIPTOR,
    every_console::DESCRIPTOR,
    every_slew::DESCRIPTOR,
    every_trim::DESCRIPTOR,
    exciter::DESCRIPTOR,
    facet::DESCRIPTOR,
    fast_distance::DESCRIPTOR,
    fast_distance2::DESCRIPTOR,
    fat_eq::DESCRIPTOR,
    fathom_five::DESCRIPTOR,
    final_clip::DESCRIPTOR,
    fire_amp::DESCRIPTOR,
    flipity::DESCRIPTOR,
    floor::DESCRIPTOR,
    flutter::DESCRIPTOR,
    flutter2::DESCRIPTOR,
    focus::DESCRIPTOR,
    fracture::DESCRIPTOR,
    fracture2::DESCRIPTOR,
    from_tape::DESCRIPTOR,
    galactic::DESCRIPTOR,
    galactic2::DESCRIPTOR,
    galactic3::DESCRIPTOR,
    galactic_vibe::DESCRIPTOR,
    gatelinked::DESCRIPTOR,
    gatelope::DESCRIPTOR,
    glitch_shifter::DESCRIPTOR,
    golden_slew::DESCRIPTOR,
    golem::DESCRIPTOR,
    grind_amp::DESCRIPTOR,
    gringer::DESCRIPTOR,
    groove_wear::DESCRIPTOR,
    guitar_conditioner::DESCRIPTOR,
    hard_vacuum::DESCRIPTOR,
    herme_trim::DESCRIPTOR,
    hermepass::DESCRIPTOR,
    high_gloss_dither::DESCRIPTOR,
    high_impact::DESCRIPTOR,
    highpass::DESCRIPTOR,
    highpass2::DESCRIPTOR,
    hip_crush::DESCRIPTOR,
    holt::DESCRIPTOR,
    holt2::DESCRIPTOR,
    hombre::DESCRIPTOR,
    huge::DESCRIPTOR,
    hull::DESCRIPTOR,
    hull2::DESCRIPTOR,
    hype::DESCRIPTOR,
    hypersoft::DESCRIPTOR,
    hyperson_x::DESCRIPTOR,
    hypersonic::DESCRIPTOR,
    infinity::DESCRIPTOR,
    infinity2::DESCRIPTOR,
    inflamer::DESCRIPTOR,
    infrasonic::DESCRIPTOR,
    interstage::DESCRIPTOR,
    iron_oxide5::DESCRIPTOR,
    iron_oxide_classic::DESCRIPTOR,
    iron_oxide_classic2::DESCRIPTOR,
    isolator::DESCRIPTOR,
    isolator2::DESCRIPTOR,
    isolator3::DESCRIPTOR,
    kalman::DESCRIPTOR,
    lr_convolve::DESCRIPTOR,
    lr_convolve2::DESCRIPTOR,
    lr_convolve3::DESCRIPTOR,
    lr_flip_timer::DESCRIPTOR,
    lead_amp::DESCRIPTOR,
    lefto_mono::DESCRIPTOR,
    lil_amp::DESCRIPTOR,
    logical4::DESCRIPTOR,
    longhand::DESCRIPTOR,
    loud::DESCRIPTOR,
    lowpass::DESCRIPTOR,
    lowpass2::DESCRIPTOR,
    luxor::DESCRIPTOR,
    ms_flip_timer::DESCRIPTOR,
    mv::DESCRIPTOR,
    mv2::DESCRIPTOR,
    mack_eq::DESCRIPTOR,
    mackity::DESCRIPTOR,
    mastering::DESCRIPTOR,
    mastering2::DESCRIPTOR,
    mastering_mono::DESCRIPTOR,
    matrix_verb::DESCRIPTOR,
    melt::DESCRIPTOR,
    meltdown::DESCRIPTOR,
    mid_amp::DESCRIPTOR,
    mid_bump::DESCRIPTOR,
    mid_side::DESCRIPTOR,
    mo_noam::DESCRIPTOR,
    mojo::DESCRIPTOR,
    monitoring::DESCRIPTOR,
    monitoring2::DESCRIPTOR,
    monitoring3::DESCRIPTOR,
    multi_band_distortion::DESCRIPTOR,
    nc_seventeen::DESCRIPTOR,
    naturalize_dither::DESCRIPTOR,
    neverland::DESCRIPTOR,
    nikola::DESCRIPTOR,
    node_dither::DESCRIPTOR,
    noise::DESCRIPTOR,
    nonlinear_space::DESCRIPTOR,
    not_just_another_cd::DESCRIPTOR,
    not_just_another_dither::DESCRIPTOR,
    one_corner_clip::DESCRIPTOR,
    orbit_kick::DESCRIPTOR,
    orbit_kick_mono::DESCRIPTOR,
    overheads::DESCRIPTOR,
    pd_buss::DESCRIPTOR,
    pd_channel::DESCRIPTOR,
    pafnuty::DESCRIPTOR,
    pafnuty2::DESCRIPTOR,
    parametric::DESCRIPTOR,
    paul_dither::DESCRIPTOR,
    paul_wide::DESCRIPTOR,
    peaks_only::DESCRIPTOR,
    pear::DESCRIPTOR,
    pear2::DESCRIPTOR,
    pear_eq::DESCRIPTOR,
    pear_lite_eq::DESCRIPTOR,
    phase_nudge::DESCRIPTOR,
    pitch_delay::DESCRIPTOR,
    pitch_nasty::DESCRIPTOR,
    platinum_slew::DESCRIPTOR,
    pocket_verbs::DESCRIPTOR,
    pockey::DESCRIPTOR,
    pockey2::DESCRIPTOR,
    podcast::DESCRIPTOR,
    podcast_deluxe::DESCRIPTOR,
    point::DESCRIPTOR,
    pointy_deluxe::DESCRIPTOR,
    pointy_deluxe2::DESCRIPTOR,
    pointy_guitar::DESCRIPTOR,
    pop::DESCRIPTOR,
    pop2::DESCRIPTOR,
    pop3::DESCRIPTOR,
    pop3_mono::DESCRIPTOR,
    power_sag::DESCRIPTOR,
    power_sag2::DESCRIPTOR,
    precious::DESCRIPTOR,
    preponderant::DESCRIPTOR,
    pressure4::DESCRIPTOR,
    pressure4_mono::DESCRIPTOR,
    pressure5::DESCRIPTOR,
    pressure6::DESCRIPTOR,
    pressure6_mono::DESCRIPTOR,
    prime_fir::DESCRIPTOR,
    punchy_deluxe::DESCRIPTOR,
    punchy_deluxe2::DESCRIPTOR,
    punchy_guitar::DESCRIPTOR,
    purest_air::DESCRIPTOR,
    purest_console2_buss::DESCRIPTOR,
    purest_console2_channel::DESCRIPTOR,
    purest_console3_buss::DESCRIPTOR,
    purest_console3_channel::DESCRIPTOR,
    purest_console4::DESCRIPTOR,
    purest_console4_buss::DESCRIPTOR,
    purest_console4_channel::DESCRIPTOR,
    purest_console4_mono::DESCRIPTOR,
    purest_console_buss::DESCRIPTOR,
    purest_console_channel::DESCRIPTOR,
    purest_drive::DESCRIPTOR,
    purest_dual_pan::DESCRIPTOR,
    purest_echo::DESCRIPTOR,
    purest_fade::DESCRIPTOR,
    purest_gain::DESCRIPTOR,
    purest_saturation::DESCRIPTOR,
    purest_squish::DESCRIPTOR,
    purest_warm::DESCRIPTOR,
    purest_warm2::DESCRIPTOR,
    purest_warm3::DESCRIPTOR,
    pyewacket::DESCRIPTOR,
    pyewacket_mono::DESCRIPTOR,
    raw_glitters::DESCRIPTOR,
    raw_timbers::DESCRIPTOR,
    recurve::DESCRIPTOR,
    remap::DESCRIPTOR,
    res_eq::DESCRIPTOR,
    res_eq2::DESCRIPTOR,
    retro_bass::DESCRIPTOR,
    reverb::DESCRIPTOR,
    righteous4::DESCRIPTOR,
    righto_mono::DESCRIPTOR,
    ring_modulator::DESCRIPTOR,
    ring_modulator_mono::DESCRIPTOR,
    sample_delay::DESCRIPTOR,
    sample_undelay::DESCRIPTOR,
    shape::DESCRIPTOR,
    short_buss::DESCRIPTOR,
    side_dull::DESCRIPTOR,
    sidepass::DESCRIPTOR,
    silhouette::DESCRIPTOR,
    silken::DESCRIPTOR,
    sinew::DESCRIPTOR,
    single_ended_triode::DESCRIPTOR,
    slew::DESCRIPTOR,
    slew2::DESCRIPTOR,
    slew3::DESCRIPTOR,
    slew4::DESCRIPTOR,
    slew_only::DESCRIPTOR,
    slew_sonic::DESCRIPTOR,
    smooth::DESCRIPTOR,
    smooth_eq::DESCRIPTOR,
    smooth_eq2::DESCRIPTOR,
    smooth_eq3::DESCRIPTOR,
    soft_clock::DESCRIPTOR,
    soft_clock2::DESCRIPTOR,
    soft_clock3::DESCRIPTOR,
    soft_gate::DESCRIPTOR,
    soft_gate_mono::DESCRIPTOR,
    spatialize_dither::DESCRIPTOR,
    spiral::DESCRIPTOR,
    spiral2::DESCRIPTOR,
    spiral3::DESCRIPTOR,
    square_root::DESCRIPTOR,
    srsly::DESCRIPTOR,
    srsly2::DESCRIPTOR,
    srsly3::DESCRIPTOR,
    star_child::DESCRIPTOR,
    star_child2::DESCRIPTOR,
    stereo_chorus::DESCRIPTOR,
    stereo_doubler::DESCRIPTOR,
    stereo_ensemble::DESCRIPTOR,
    stereo_fx::DESCRIPTOR,
    stone_fire_comp::DESCRIPTOR,
    stonefire::DESCRIPTOR,
    studio_tan::DESCRIPTOR,
    sub_tight::DESCRIPTOR,
    subs_only::DESCRIPTOR,
    surge::DESCRIPTOR,
    surge_mono::DESCRIPTOR,
    surge_tide::DESCRIPTOR,
    surge_tide_mono::DESCRIPTOR,
    suzan::DESCRIPTOR,
    sweet_wide::DESCRIPTOR,
    sweeten::DESCRIPTOR,
    swell::DESCRIPTOR,
    tpdf_dither::DESCRIPTOR,
    tpdf_wide::DESCRIPTOR,
    take_care::DESCRIPTOR,
    tape::DESCRIPTOR,
    tape_bias::DESCRIPTOR,
    tape_delay::DESCRIPTOR,
    tape_delay2::DESCRIPTOR,
    tape_dither::DESCRIPTOR,
    tape_dust::DESCRIPTOR,
    tape_dust_fix::DESCRIPTOR,
    tape_fat::DESCRIPTOR,
    tape_hack::DESCRIPTOR,
    tape_hack2::DESCRIPTOR,
    tape_hack3::DESCRIPTOR,
    texturize::DESCRIPTOR,
    texturize_ms::DESCRIPTOR,
    thunder::DESCRIPTOR,
    to_tape5::DESCRIPTOR,
    to_tape6::DESCRIPTOR,
    to_tape7::DESCRIPTOR,
    to_tape7_mono::DESCRIPTOR,
    to_tape8::DESCRIPTOR,
    to_tape8_mono::DESCRIPTOR,
    to_tape9::DESCRIPTOR,
    to_tape9_mono::DESCRIPTOR,
    to_vinyl4::DESCRIPTOR,
    tone_slant::DESCRIPTOR,
    trans_desk::DESCRIPTOR,
    tremo_square::DESCRIPTOR,
    tremolo::DESCRIPTOR,
    trianglizer::DESCRIPTOR,
    triple_spread::DESCRIPTOR,
    tube::DESCRIPTOR,
    tube2::DESCRIPTOR,
    tube_desk::DESCRIPTOR,
    ultralight::DESCRIPTOR,
    ultralight2::DESCRIPTOR,
    ultralight3::DESCRIPTOR,
    ultrason_x::DESCRIPTOR,
    ultrasonic::DESCRIPTOR,
    ultrasonic_lite::DESCRIPTOR,
    ultrasonic_med::DESCRIPTOR,
    un_box::DESCRIPTOR,
    vari_mu::DESCRIPTOR,
    verb_sevens::DESCRIPTOR,
    verb_sixes::DESCRIPTOR,
    verb_thic::DESCRIPTOR,
    verb_tiny::DESCRIPTOR,
    verbity::DESCRIPTOR,
    verbity2::DESCRIPTOR,
    vibrato::DESCRIPTOR,
    vinyl_dither::DESCRIPTOR,
    voice_of_the_starship::DESCRIPTOR,
    voice_trick::DESCRIPTOR,
    weave::DESCRIPTOR,
    weight::DESCRIPTOR,
    wider::DESCRIPTOR,
    wolfbot::DESCRIPTOR,
    wooden_box::DESCRIPTOR,
    wooden_chest::DESCRIPTOR,
    x2_buss::DESCRIPTOR,
    x_bandpass::DESCRIPTOR,
    x_highpass::DESCRIPTOR,
    x_lowpass::DESCRIPTOR,
    x_notch::DESCRIPTOR,
    x_region::DESCRIPTOR,
    y_bandpass::DESCRIPTOR,
    y_highpass::DESCRIPTOR,
    y_lowpass::DESCRIPTOR,
    y_not_bandpass::DESCRIPTOR,
    y_not_highpass::DESCRIPTOR,
    y_not_lowpass::DESCRIPTOR,
    y_not_notch::DESCRIPTOR,
    y_notch::DESCRIPTOR,
    z_acid_lowpass::DESCRIPTOR,
    z_bandpass::DESCRIPTOR,
    z_bandpass2::DESCRIPTOR,
    z_highpass::DESCRIPTOR,
    z_highpass2::DESCRIPTOR,
    z_lowpass::DESCRIPTOR,
    z_lowpass2::DESCRIPTOR,
    z_notch::DESCRIPTOR,
    z_notch2::DESCRIPTOR,
    z_output_stage::DESCRIPTOR,
    z_region::DESCRIPTOR,
    z_region2::DESCRIPTOR,
    zoom::DESCRIPTOR,
    curve::DESCRIPTOR,
    curvemono::DESCRIPTOR,
    k_alien_spaceship::DESCRIPTOR,
    k_beyond::DESCRIPTOR,
    k_cathedral::DESCRIPTOR,
    k_cathedral2::DESCRIPTOR,
    k_cathedral3::DESCRIPTOR,
    k_cathedral4::DESCRIPTOR,
    k_cathedral5::DESCRIPTOR,
    k_chamber_ar::DESCRIPTOR,
    k_cosmos::DESCRIPTOR,
    k_cyber_city::DESCRIPTOR,
    k_guitar_hall::DESCRIPTOR,
    k_guitar_hall2::DESCRIPTOR,
    k_plate140::DESCRIPTOR,
    k_plate240::DESCRIPTOR,
    k_plate_a::DESCRIPTOR,
    k_plate_b::DESCRIPTOR,
    k_plate_c::DESCRIPTOR,
    k_plate_d::DESCRIPTOR,
    k_rockstar::DESCRIPTOR,
    k_rockstar2::DESCRIPTOR,
    k_station::DESCRIPTOR,
    k_wood_room::DESCRIPTOR,
    u_law_decode::DESCRIPTOR,
    u_law_encode::DESCRIPTOR,
    // Fork variants follow the upstream catalog to preserve its order.
    clip_only3_mod::DESCRIPTOR,
    madoggy::DESCRIPTOR,
    slew4_mod::DESCRIPTOR,
];
