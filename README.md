# rsAirwindows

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
> - 🌐 [Official site](https://www.airwindows.com/)
> - 🎥 [YouTube](https://www.youtube.com/user/airwindows)
> - 🦋 [Bluesky](https://bsky.app/profile/airwindows.com)
> - 💻 [GitHub](https://github.com/airwindows)
> - 🎵 [Bandcamp](https://airwindows.bandcamp.com/)

rsAirwindows is a Rust port of Chris Johnson’s [Airwindows](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89)
with **568 audio effects** for macOS, Windows and Linux. It includes the full 565-effect Mac
catalog, [bug fixes](CHANGELOG.md) and [three fork variants](#fork-variants).

Build **CLAP** and **VST3** on all three platforms, plus **LV2** on Linux and
**AUv2** and **AUv3** on macOS. The [VCV Rack 2 package](rack/README.md) supports
Apple silicon and x86-64 Linux. Each effect has its own host entry.
The `rs` prefix and
separate plug-in IDs let you compare the Rust and original versions side by
side in the same session.

[Thirteen consoles](editor/README.md) have resizable GPUI editors. ConsoleX,
H, X2 and X3 show Chris’s signal displays. ConsoleR has a control panel
without a meter. All 568 processors expose their controls to the host.

[Browse the plug-in directory](https://robhanlon22.github.io/rsAirwindows/)
to search by sound or control, compare default settings and save a list
of effects to build together. The same manual covers
[Consolidated](https://robhanlon22.github.io/rsAirwindows/consolidated/),
which puts the catalog in one plug-in, and
[rsMeter](https://robhanlon22.github.io/rsAirwindows/meter/), which measures
live audio and WAV files. Each project publishes its own releases.

Each verified push to `main` gets a numbered [source release](https://github.com/robhanlon22/rsAirwindows/releases).
Choose the attached `rsAirwindows-*.tar.gz` to build with its release number.
Higher numbers mean newer builds. Check the notes for changes to sound,
sessions and the Rust API.

The plug-ins support sample rates from 44.1 to 192 kHz.

Rust applications can [link processors directly](processors/README.md).
Select any subset of the 568 processors with Cargo features. Each has a clean
graph mode that removes incidental noise and keeps the processor’s own sound.
Query sample rates, seeds, independent controls and dry settings at setup.

## Try one effect

Install [rustup](https://rustup.rs/), Git and a native linker. Use
[Xcode Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/)
on macOS, Visual Studio Build Tools with **Desktop development with C++**
on Windows, or your distribution’s C build tools on Linux (for example,
`build-essential` on Ubuntu). The [toolchain file](rust-toolchain.toml)
selects Rust 1.101.0. No separate Airwindows checkout or plug-in SDK is needed.

### Build

```sh
git clone https://github.com/robhanlon22/rsAirwindows.git
cd rsAirwindows
cargo xtask package all rsPurestGain
```

This builds the individual plug-ins for the current machine in `dist/`.
To build just CLAP, use `cargo xtask package clap rsPurestGain`.

### Install

Quit your host. Copy `dist/clap/rsPurestGain.clap`, `dist/vst3/rsPurestGain.vst3`
or `dist/au/rsPurestGain.component` to the matching folder below. Create it
if needed. Copy the whole bundle when the plug-in is a directory.

| Platform | CLAP | VST3 |
| --- | --- | --- |
| macOS | `~/Library/Audio/Plug-Ins/CLAP/` | `~/Library/Audio/Plug-Ins/VST3/` |
| Windows | `%LOCALAPPDATA%\Programs\Common\CLAP\` | `%LOCALAPPDATA%\Programs\Common\VST3\` |
| Linux | `~/.clap/` | `~/.vst3/` |

On macOS, AUv2 components go in `~/Library/Audio/Plug-Ins/Components/`. Mac
bundles are signed locally without notarization.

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
| One CLAP | `cargo xtask package clap rsSlew4` |
| One AUv2 component (Mac) | `cargo xtask package au rsSlew4` |
| AUv3 app with all 568 entries (Mac) | `cargo xtask package auv3` |
| All 568 LV2 effects (Linux) | `cargo xtask package lv2` |
| All 568 VCV Rack modules | `cargo xtask package rack` |
| One VST3 | `cargo xtask package vst3 rsPocketVerbs` |
| All three variants | `cargo xtask package all rsClipOnly3Mod rsMadoggy rsSlew4Mod` |
| All 568 effects | `cargo xtask package` |

The last two commands select the per-effect formats. On macOS, `both`
selects AUv2 and VST3. Each of those builds creates a ZIP per format in
`dist/` with the plug-ins, [installation notes](INSTALL.txt) and licenses.
Use `--out DIR` after the format to choose a different output
directory. For ideas on what to try, browse Chris Johnson’s
[effect notes](what.txt) or read the [Airwindopedia](Airwindopedia.txt).

### Install the LV2 catalog

Run `cargo xtask package lv2` on Linux. Copy the entire
`dist/lv2/rsAirwindows.lv2` folder into `~/.lv2/` and rescan. Your host
lists each effect separately. The 13 console editors need an X11 parent
and access to the running instance. Hosts can also show the control ports.

For a 32-bit host, [set up the i686 target](#build-for-a-32-bit-x86-host)
and run `cargo xtask package lv2 --i686`. Use the bundle under
`dist/i686/lv2/`. See [LV2 verification](VALIDATION.md#lv2-on-linux)
for discovery and host tests.

### Install the AUv3 catalog

On macOS 14 or later, run `cargo xtask package auv3`. Move
`dist/auv3/rsAirwindows.app` to Applications and open it once. Leave it
there and rescan Audio Units in your host. It registers all 568 effects
separately. AUv2 and AUv3 have different IDs. Use the preset for the
format you loaded.

### Build the Rack modules

Use a matching [Rack 2 SDK](https://vcvrack.com/manual/Building) on
macOS arm64 or Linux x64. Set `RACK_DIR` to the unpacked SDK and run
`cargo xtask package rack`, then `cargo xtask verify rack`. The
[Rack guide](https://robhanlon22.github.io/rsAirwindows/rack/) shows where
to put the `.vcvplugin` from `dist/`, how to patch a first module and how
to control each parameter with CV.

### Build for a 32-bit x86 host

Use `--i686` for a 32-bit Windows or Linux **host process**. CLAP and VST3
accept both single and double precision audio. LV2 uses single precision. On Windows, install
the Visual Studio x86 C++ tools and run `rustup target add i686-pc-windows-msvc`.
On x86-64 Linux, install a multilib linker (Ubuntu uses `gcc-multilib`)
and run `rustup target add i686-unknown-linux-gnu`. Linux console editors
also need 32-bit X11, xkbcommon and graphics libraries.

```sh
cargo xtask package all --i686 rsPurestGain
cargo xtask verify all --i686 rsPurestGain
```

Find the CLAP and VST3 builds under `dist/i686/`. Choose the architecture
your host loads. If you use both widths, keep the two builds in separate
scan folders. The plug-in names and IDs are identical.

## Fork variants

These three plug-ins sit alongside their Airwindows counterparts. Start at
a low monitoring level when adding drive.

| Plug-in | Based on | What to try |
| --- | --- | --- |
| [rsClipOnly3Mod](plugins/clip_only3_mod/src/lib.rs) | ClipOnly3 | Play a drum loop and turn on **Moving Ceiling** to lower the clipping threshold on fast transitions. |
| [rsMadoggy](plugins/madoggy/src/lib.rs) | Mackity | Raise **Input Trim** and lower **Output Pad** to match levels. Switch **Input Circuit** from **1202** (default) to **Mackity** to compare the bass response. |
| [rsSlew4Mod](plugins/slew4_mod/src/lib.rs) | Slew4 | Try this oversampled version on hi-hats. Set **Slew Reduction** to 50%, then to zero to hear the dry signal with the same delay. |

rsMadoggy’s **1202** input approximates the MS1202’s bass response from
the circuit schematic. It hasn’t been measured against hardware. Stop
playback before changing **Oversampling** (default **4×**) so your host
can update delay compensation.

## Controls and rendering

The [manual](https://robhanlon22.github.io/rsAirwindows/) shows the names,
defaults and units reported by each plug-in. A percentage describes control
travel unless the control specifies a different reference. A bipolar
percentage reads 0% at the center. A gain of 0 dB is unity and −∞ dB is silence.

Each effect has a [design-rate record](validation/design-rates.csv) explaining
its tuning, timing and comparison with Airwindows. Enable delay compensation.
Some effects convert part or all of their signal to a fixed rate. That can
add latency, limit the wet signal’s bandwidth and increase CPU use.

[AU](au/README.md) and [VST3](vst3/README.md#interface-and-state) report a
tail bound for nine effects. The remaining VST3s report an infinite tail.
If your host waits for silence, choose an explicit export end time.

## Verify

The native
[AUv2](au/README.md), [VST3](vst3/README.md) and [CLAP](clap/README.md) checks
compare the plug-ins with their Rust processors at 44.1, 48, 88.2, 96, 132.3 and 192 kHz. See the [test results and limits](VALIDATION.md)
and [how to compare renders with Airwindows](validation/README.md).

To compare each local format with the Rust processor, run
`cargo xtask verify all rsPurestGain` after building it. Omit the name
to verify all per-effect builds. For the AUv3 app, run
`cargo xtask verify auv3` before moving it. Verification leaves installed
plug-ins alone.

The [local checks](CONTRIBUTING.md#local-checks) run the same tests as
[CI](.github/workflows/rust.yml). The [full catalog checks](CONTRIBUTING.md#full-catalog-checks)
also cover long renders, automation and the packaged plug-ins.

## Contributing

Each [plug-in](plugins/) is a Cargo package. To check one processor, run
`cargo check --locked -p rs-purest-gain --lib` from the repository root.
See the [catalog](catalog/src/lib.rs) and the [contributing guide](CONTRIBUTING.md)
to change an effect or add a new one.

[Report an issue](https://github.com/robhanlon22/rsAirwindows/issues) with
the effect name, format, host, operating system, sample rate and steps to reproduce.

## License

[MIT](LICENSE) · [Third-party notices](THIRD_PARTY.txt)
