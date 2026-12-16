# rsAirwindows for macOS

> [!IMPORTANT]
> 🧪 **rsAirwindows is an experimental, independent Rust port.**
>
> **Chris Johnson is the creative genius behind Airwindows. All credit goes to him.**
> Everything new and interesting about these plug-ins comes from Chris.
> This repository is an exercise in porting his work to Rust.
>
> ❤️ **[Support Chris on Patreon](https://www.patreon.com/airwindows)**
> to help him keep developing and sharing Airwindows.
>
> <ul>
>   <li>🌐 <a href="https://www.airwindows.com/">Airwindows</a></li>
>   <li>🎥 <a href="https://www.youtube.com/user/airwindows">YouTube</a></li>
>   <li>🦋 <a href="https://bsky.app/profile/airwindows.com">Bluesky</a></li>
>   <li>💻 <a href="https://github.com/airwindows">GitHub</a></li>
>   <li>🎵 <a href="https://airwindows.bandcamp.com/">Bandcamp</a></li>
> </ul>

rsAirwindows is a Rust port of Chris Johnson’s [Airwindows](https://github.com/airwindows/airwindows/tree/6d87013e5091dbc907af7d62ab9451c0afb44b6e)
with **570 audio effects** for macOS. It includes the full 567-effect Mac
catalog, [bug fixes](CHANGELOG.md) and [three fork variants](#fork-variants).

Choose the effects you want and build them as Audio Units (AUv2), VST3
plug-ins or both. Each plug-in contains one processor and uses your host’s
controls. The `rs` prefix and separate plug-in IDs let you compare the Rust
and original versions side by side in the same session.

[Browse the plug-in directory](https://robhanlon22.github.io/rsAirwindows/)
to search by sound or control, compare default settings and save a list
of effects to build together.

## Try one effect

You’ll need a Mac with [Xcode Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/)
and [rustup](https://rustup.rs/). The [toolchain file](rust-toolchain.toml)
selects Rust 1.93.1, Clippy and rustfmt. You don’t need a separate copy of
Airwindows or the VST SDK.

### Build

```sh
git clone https://github.com/robhanlon22/rsAirwindows.git
cd rsAirwindows
cargo xtask package both rsPurestGain
```

The packager builds both formats for your Mac’s architecture and puts them
in `dist/`. It signs the bundles locally without notarization. The builds
have been tested on Apple silicon.

### Install

Quit your audio host. In Finder, press **Shift–Command–G** and paste the
destination path for your format. Create the folder if needed, then copy
the whole bundle into it.

| Copy this bundle | Destination |
| --- | --- |
| `dist/au/rsPurestGain.component` | `~/Library/Audio/Plug-Ins/Components/` |
| `dist/vst3/rsPurestGain.vst3` | `~/Library/Audio/Plug-Ins/VST3/` |

Reopen your host and search for **rsPurestGain** under **rsAirwindows**.
Rescan plug-ins if needed.

### Check the level

Insert rsPurestGain on a track playing a steady signal. Leave **Slow Fade**
at its default, set **Gain** to **−6 dB** and toggle bypass. With the effect
on, the output should settle 6 dB below the bypassed level.

## Build more effects

Run `cargo xtask` to list tasks or `cargo xtask package --help` for build options.
Names are case-sensitive. Both `Slew4` and `rsSlew4` work.

| What to build | Command |
| --- | --- |
| One Audio Unit | `cargo xtask package au rsSlew4` |
| One VST3 | `cargo xtask package vst3 rsPocketVerbs` |
| All three variants | `cargo xtask package both rsClipOnly3Mod rsMadoggy rsSlew4Mod` |
| All 570 effects | `cargo xtask package` |

The last two commands build both formats. Each build creates a ZIP per
format in `dist/` with the plug-ins, [installation notes](INSTALL.txt) and
licenses. Use `--out DIR` after the format to choose a different output
directory. For ideas on what to try, browse Chris Johnson’s
[effect notes](what.txt) or read the [Airwindopedia](Airwindopedia.txt).

## Fork variants

These three plug-ins sit alongside their Airwindows counterparts. Start at
a low monitoring level when adding drive.

| Plug-in | Based on | What to try |
| --- | --- | --- |
| [rsClipOnly3Mod](plugins/clip_only3_mod/src/lib.rs) | ClipOnly3 | Play a drum loop and turn on **Moving Ceiling** to lower the clipping threshold on fast transitions. |
| [rsMadoggy](plugins/madoggy/src/lib.rs) | Mackity | Raise **In Trim** and lower **Out Pad** to match levels. Switch from **1202** (default) to **Original** to compare the bass response. |
| [rsSlew4Mod](plugins/slew4_mod/src/lib.rs) | Slew4 | Try this oversampled version on hi-hats. Set **Compres** to 0.5, then to zero to hear the dry signal with the same delay. |

rsMadoggy’s **1202** input approximates the MS1202’s bass response from
the circuit schematic. It hasn’t been measured against hardware. Stop
playback before changing **Oversampling** (default **4×**) so your host
can update delay compensation.

## Session compatibility

Keep the original plug-ins installed for sessions that use them. If you’re
upgrading from an earlier Rust build, check the [upgrade notes](CHANGELOG.md#upgrading-a-session)
for changes to timing, gain and automation.

The [VST3 plug-ins](vst3/README.md#interface-and-state) report an infinite
tail. Set an explicit export end time if your host normally waits for the
tail to finish.

## Verify

All 570 Audio Units passed Apple’s `auval` on Apple silicon. The native
[AU](au/README.md) and [VST3](vst3/README.md) test hosts checked all 570
effects at 44.1, 48, 88.2, 96, 132.3 and 192 kHz. See the [test results and limits](VALIDATION.md)
and [how to compare renders with Airwindows](validation/README.md).

To compare both local bundles with the Rust processor, run
`cargo xtask verify both rsPurestGain` after building it. Omit the name
to verify the full catalog. Verification leaves installed plug-ins alone.

The [local checks](CONTRIBUTING.md#local-checks) run the same tests as
[CI](.github/workflows/rust.yml). The [release checks](CONTRIBUTING.md#release-checks)
also cover long renders, automation and the packaged plug-ins.

## Contributing

Each [plug-in](plugins/) is a Cargo package. To check one processor, run
`cargo check --locked -p rs-purest-gain --lib` from the repository root.
See the [catalog](catalog/src/lib.rs) and the [contributing guide](CONTRIBUTING.md)
to change an effect or add a new one.

[Report an issue](https://github.com/robhanlon22/rsAirwindows/issues) with
the effect name, format, host, macOS version, sample rate and steps to reproduce.

## License

[MIT](LICENSE) · [Third-party notices](THIRD_PARTY.txt)
