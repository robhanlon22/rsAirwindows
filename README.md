# rsAirwindows

Independent Rust port of Chris Johnson’s [Airwindows](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89). All 565 effects in the upstream macOS catalog, as individual plug-ins and a direct Rust DSP library. Thirteen consoles have [custom editors](editor/README.md); the other effects use host controls.

- [Consolidated](https://github.com/robhanlon22/rsAirwindowsConsolidated): one effect per instance, with an integrated browser.
- [Plus](https://github.com/robhanlon22/rsAirwindowsPlus): original effects and independent variants.
- [Meter](https://github.com/robhanlon22/rsMeter): the separate Meter port.

[Manual](https://robhanlon22.github.io/rsAirwindows/) ·
[Get started](https://robhanlon22.github.io/rsAirwindows/start/) ·
[Rust API](https://robhanlon22.github.io/rsAirwindows/api/airwindows_processors/) ·
[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="editor/ConsoleX3-light.png">
  <img alt="ConsoleX3 showing peak and slew above four EQ bands, dynamics, filters, input and fader" src="editor/ConsoleX3.png">
</picture>

## Build

Download `rsAirwindows-N.tar.gz` from the
[latest source release](https://github.com/robhanlon22/rsAirwindows/releases/latest)
and extract it, or clone the repository. `N` is the build number.
A Git checkout or GitHub’s automatic source archive reports build `0`.

Install [rustup](https://rustup.rs/) and the tools for your platform.
[The toolchain file](rust-toolchain.toml) selects Rust 1.101.0.

| Platform | Build tools | Desktop plug-ins |
| --- | --- | --- |
| macOS | [Xcode Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/) | CLAP, VST3, AUv2, AUv3 (14 or later) |
| Windows | Visual Studio Build Tools with **Desktop development with C++** and the Windows SDK | CLAP, VST3 |
| Linux | C compiler and [Linux build dependencies](CONTRIBUTING.md#linux-build-dependencies) | CLAP, VST3, LV2 |

From the workspace root:

```sh
cargo xtask package all rsTapeDelay2
```

Output: `dist/`. Omit the effect name to build the full catalog.
See [format-specific commands](CONTRIBUTING.md#build-a-format)
or [Saved](https://robhanlon22.github.io/rsAirwindows/?category=saved) for a selected build command.

## Install a plug-in

Copy the bundle from `dist/` to the format-specific path in [INSTALL.txt](INSTALL.txt). Plug-in names have the `rs` prefix and vendor **rsAirwindows**.

- [AUv3](https://robhanlon22.github.io/rsAirwindows/start/#auv3) and [LV2](https://robhanlon22.github.io/rsAirwindows/start/#lv2): catalog-wide bundles (individual effect entries).
- [i686](CONTRIBUTING.md#32-bit-hosts): Windows and Linux 32-bit x86 hosts.
- [VCV Rack 2](rack/README.md): separate Apple silicon and x86-64 Linux build.

## Verify and contribute

The [Rust library](processors/README.md) runs the same processors without
a plug-in host. See the [porting notes](PORTING.md) for timing and
control ranges. The [validation record](VALIDATION.md) covers the C++
comparisons. The [unmodified source tests](validation/README.md#compare-intentional-behavior-with-unmodified-upstream)
check specific timing and control responses against the originals.
See [Contributing](CONTRIBUTING.md) for host tests and
[bug reports](https://github.com/robhanlon22/rsAirwindows/issues).

## Credits

Chris Johnson designed the effects and wrote the [Airwindopedia](Airwindopedia.txt)
and [effect summaries](what.txt). Paul Walker brought Airwindows to VCV Rack
and organized the collections used in the manual.

[Airwindows](https://www.airwindows.com/) · [Patreon](https://www.patreon.com/airwindows) ·
[YouTube](https://www.youtube.com/user/airwindows) ·
[Bluesky](https://bsky.app/profile/airwindows.com) ·
[GitHub](https://github.com/airwindows) ·
[Bandcamp](https://airwindows.bandcamp.com/)

[MIT license](LICENSE) · [Credits](PORTING.md#code-and-credits) ·
[Dependency notices](THIRD_PARTY.txt)
