//! ToTape9Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{clip, math, tape};

type Processor<T> = airwindows_dsp::ramp::Continuous<tape::Master<T, 9, 9>, 9, 0b101111111>;
airwindows_dsp::plugin!(
    paired,
    Processor<State>,
    metadata::METADATA,
    Processor<State<2>>
);

type State<const C: usize = 1> = tape::Tracks<Channel, C>;

#[derive(Debug, Default)]
struct Channel {
    encoder: tape::Emphasis,
    saturation: tape::Saturation,
    decoder: tape::Emphasis,
    clip: clip::Lookahead,
}

impl tape::MonoTrack<9> for Channel {
    fn render<const C: usize>(
        deck: &mut tape::MonoDeck<C>,
        channels: &mut [Self; C],
        sample_rate: f64,
        params: &[f32; 9],
        mut audio: [&mut [f64]; C],
    ) {
        let &[drive, tilt, shape, transport @ .., output] = params;
        let scale = math::scale(sample_rate);
        let recording = deck.prepare(
            transport,
            drive,
            sample_rate,
            audio.each_ref().map(|a| &a[..]),
        );
        let eq = tape::Tilt::new(drive, tilt, shape, output, scale);
        let limits = clip::SlewLimits::clip_only3((scale as u32).clamp(1, 16));

        for channel in channels.iter_mut() {
            channel.saturation.prepare(scale);
        }
        for i in 0..audio[0].len() {
            let encoded = std::array::from_fn(|ch| {
                let input = deck.input(audio[ch][i]);
                eq.encode(input, &mut channels[ch].encoder)
            });
            let recorded = deck.record(encoded, &recording);
            let frame = std::array::from_fn(|ch| {
                let channel = &mut channels[ch];
                let mut input = recorded[ch];

                input = channel.saturation.hysteresis(input);
                // The mono AU drives the transient filter a second time.
                input *= eq.input_gain();
                input = channel.saturation.saturate(input);
                input += deck.bump(ch, input);

                input = eq.decode(input, &mut channel.decoder);
                channel.clip.slew_clip(input, deck.seed, limits)
            });
            for (samples, value) in audio.iter_mut().zip(deck.output(frame)) {
                samples[i] = value;
            }
        }
    }
}

#[test]
fn mono_drive_matches_the_au_on_both_sides_of_unity() {
    // Pinned MacAU output at 44.1 kHz. Flutter and Head Bump are off.
    // The abrupt polarity change distinguishes the gain after hysteresis
    // from applying the entire gain at the entrance to the encoder.
    for (drive, expected) in [
        (
            0.25,
            [0.0044327052, -0.0159019642, 0.0328242481, 0.0080464976],
        ),
        (0.5, [0.0506229252, -0.208025068, 0.328182012, 0.0791490525]),
        (
            0.75,
            [0.0486056283, -0.438460201, -0.0549886934, 0.536531091],
        ),
    ] {
        let params = [drive, 0.5, 0.5, 0., 0.5, 0.5, 0., 0.14285715, 0.5];
        for single in [false, true] {
            let mut fx = (DESCRIPTOR.activate)(44100.);
            let mut left = [0.125, -0.0625, 0.03125, -0.25, 0.5, 0.125, -0.25];
            let mut right = [0.; 7];
            if single {
                fx.process_f32(44100., &params, &mut left, &mut right);
            } else {
                fx.process(44100., &params, &mut left, &mut right);
            }
            for (i, value) in [1, 4, 5, 6].into_iter().zip(expected) {
                assert!((left[i] - value).abs() < 1e-7, "{drive} {i} {}", left[i]);
            }
        }
    }
}

#[test]
fn bias_and_head_bump_release_after_repeated_short_gaps() {
    let parameters = [0.5, 0.5, 0.5, 0., 0.5, 0.5, 0., 0., 0.5];
    airwindows_validation::checks::tape::assert_tape_release::<airwindows_dsp::Dual<State>, _>(
        parameters,
    );
    airwindows_validation::checks::tape::assert_tape_release::<State<2>, _>(parameters);
}

#[test]
fn wider_averages_do_not_replay_old_audio_after_a_rate_change() {
    airwindows_validation::checks::assert_rate_return::<airwindows_dsp::Dual<State>, _>([
        0.5, 1., 0.5, 0., 0.5, 0.5, 0., 0.5, 0.5,
    ]);
}

#[test]
fn stereo_activation_renders_two_independent_mono_tracks() {
    let separate = airwindows_dsp::Descriptor::mono::<Processor<State>, 9>(metadata::METADATA);
    for rate in [44100., 48000., 47952.048, 96000., 192000.] {
        let mut pair = (DESCRIPTOR.activate)(rate);
        let mut mono = (separate.activate)(rate);
        for single in [false, true] {
            pair.reset();
            mono.reset();
            for block in 0..216 {
                let mut params: [f32; 9] =
                    std::array::from_fn(|i| ((block * 17 + i * 11) % 31) as f32 / 30.);
                if (16..184).contains(&block) {
                    params[5] = 0.5;
                    params[6] = 0.;
                }
                let mut l: [f64; 63] =
                    std::array::from_fn(|i| if i == 0 { 1.5 } else { (i as f64 * 0.31).cos() });
                let mut r = [0.; 63];
                if !(16..189).contains(&block) {
                    r[23] = -0.12;
                }
                let (mut a, mut b) = (l, r);
                if single {
                    pair.process_f32(rate, &params, &mut l, &mut r);
                    mono.process_f32(rate, &params, &mut a, &mut b);
                } else {
                    pair.process(rate, &params, &mut l, &mut r);
                    mono.process(rate, &params, &mut a, &mut b);
                }
                assert_eq!(
                    l.map(f64::to_bits),
                    a.map(f64::to_bits),
                    "left at {rate} block {block}"
                );
                assert_eq!(
                    r.map(f64::to_bits),
                    b.map(f64::to_bits),
                    "right at {rate} block {block}"
                );
            }
        }
    }
}
