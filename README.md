<img src="assets/iso-phase/app.svg" width="88" alt="ISO PHASE logo">

# ISO PHASE 3.1.1 · CHROMA

A native Rust music player for Linux. Browse your library with a compact player on screen, expand it for precise control, or open Studio for synchronized lyrics.

[Download for Linux x86-64](https://github.com/ysprinz/ISO-PHASE/releases/latest) · [Release notes](https://github.com/ysprinz/ISO-PHASE/releases/tag/v3.1.1) · [Report an issue](https://github.com/ysprinz/ISO-PHASE/issues)

![Discover with CHROMA resting above the library](docs/images/discover.webp)

**Precision Orbit** shows playback position on 60 ticks around the play button. Hover the rim to preview a time, drag to seek, or click the center to pause. Hover the artwork or title to expand into **Horizon**. Use **Ctrl+K** to choose Compact, Adaptive or Always expanded.

![Horizon with its full-width seek ruler](docs/images/horizon.webp)

**Studio** keeps synchronized lyrics beside the artwork. Press **L** with a track selected to open it. Use **Settings → Appearance** to change motion, artwork backgrounds and the collapse delay.

![Studio with synchronized lyrics](docs/images/studio.webp)

[Queue](docs/images/queue.webp) · [Small window](docs/images/small.webp) · [Motion settings](MOTION_SYSTEM.md)

Based on [Aeri](https://github.com/grapedjuice/aeri) by grapedjuice and contributors. ISO PHASE retains the original playback engine, provider integrations, library, queue and desktop controls. See [credits and license notices](NOTICE.md).

## Install or update on Linux x86-64

Close the player before changing versions. The build uses GTK 3, WebKitGTK 4.1, ALSA, D-Bus and Mesa. Older distributions may need a [source build](#local-development).

**Already installed through the release installer?** Run this from a terminal:

```sh
~/.local/bin/iso-phase --update
```

Starting with 3.1.1, managed installs check GitHub for a stable update on launch at most once a day. Existing 3.1.0 users need the manual command above once. An update is verified and staged in the background for the next launch. Playback continues during the download. The last installed build stays in place if a download or checksum check fails.

Use **Settings → Updates** or these commands.

```sh
iso-phase --auto-update status
iso-phase --auto-update off
iso-phase --auto-update on
```

**First install or moving from a portable copy?** Download and review the [installer](https://github.com/ysprinz/ISO-PHASE/releases/latest/download/update.sh), then run it as your normal user.

```sh
curl -fL https://github.com/ysprinz/ISO-PHASE/releases/latest/download/update.sh -o iso-phase-update.sh &&
bash iso-phase-update.sh
```

Open **ISO PHASE** from Applications or run `~/.local/bin/iso-phase`. The installer checks the archive checksum and shared libraries before switching versions. It preserves previous builds in the XDG data directory under `iso-phase-releases` and leaves live launchers and custom entries alone. The release reuses the 2.1 portable profile or the older preview profile when that is the only one present. Set `YTM_DATA_DIR` to choose an existing profile. Profiles are never merged.

**Portable use** — download the [archive](https://github.com/ysprinz/ISO-PHASE/releases/latest/download/iso-phase-linux-x86_64.tar.gz) and [checksums](https://github.com/ysprinz/ISO-PHASE/releases/latest/download/SHA256SUMS) into the same folder. Run `sha256sum -c --ignore-missing SHA256SUMS`, extract the archive and run `./iso-phase` inside it.

**Live checkout** — in an existing clone of the former SIGNAL repository, update the remote once. Run these commands from a clean checkout.

```sh
git remote set-url origin https://github.com/ysprinz/ISO-PHASE.git
git pull --ff-only
```

## Live Linux launcher

Build from the repository root with the [development prerequisites](#local-development), Python 3 and desktop-file-utils. Rerun the installer after pulling launcher changes.

```sh
CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked --config 'profile.dev.package."*".opt-level=0'
./linux/install-iso-phase.sh
gtk-launch io.github.ysprinz.IsoPhase
```

Keep the checkout in place. While ISO PHASE is running, saved changes under `src`, `assets`, `locales` and `site/badge`, or to the Cargo manifests and build script, trigger a locked offline build. New code runs automatically after a successful build. The app waits for playback to pause before closing and reopening. A failed build leaves the previous version running. Only use this mode with source you trust. Live checkouts default to local builds. Opt in with `iso-phase --auto-update on` to stage stable binaries in a separate cache for the next launch. A source edit switches back to the local build. No automated Git pulls or pushes occur.

The launcher and desktop entry are installed for the current user. The log is under `$XDG_CACHE_HOME/signal-frequency/build.log` (normally `~/.cache/signal-frequency/build.log`). Settings live under `$XDG_DATA_HOME/signal-frequency`. The default is software rendering for compatibility with hybrid graphics desktops.

## NVIDIA PRIME offload

Close ISO PHASE before switching renderers. Both Linux launchers support a one-time override:

```sh
iso-phase --nvidia
```

To use the discrete GPU from the desktop icon too, save the preference:

```sh
mkdir -p "${XDG_CONFIG_HOME:-$HOME/.config}/iso-phase"
printf '%s\n' nvidia > "${XDG_CONFIG_HOME:-$HOME/.config}/iso-phase/renderer"
```

Check `nvidia-smi` for `iso-phase` or `ytm-rs`. Offloading can increase battery use. The launcher selects NVIDIA EGL on Wayland and PRIME/GLX on X11. Missing device nodes or an absent NVIDIA EGL manifest trigger software fallback. If the driver starts but the window is black, close it and run `iso-phase --software`. Replace `nvidia` with `software` in the preference command to make that permanent. Use `system` to inherit the desktop renderer. Use `iso-phase --help` for all shortcuts. A launcher flag overrides `ISO_PHASE_GPU`, which overrides the file. Raw Cargo binaries skip the launchers.

## Local development

Use a current stable Rust toolchain and the system development libraries for GTK 3, WebKitGTK 4.1, ALSA, X11, OpenSSL and D-Bus. The tested environment is Fedora 45 x86_64.

On Debian-based systems the build dependencies include

```sh
sudo apt install build-essential pkg-config perl libasound2-dev libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev libdbus-1-dev libssl-dev
```

From this directory run

```sh
export YTM_DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/iso-phase-dev"
cargo build --locked
./target/debug/ytm-rs
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --release --locked
```

The internal executable name remains `ytm-rs`. For a blank window on a hybrid graphics system, try Mesa software rendering with `LIBGL_ALWAYS_SOFTWARE=1` and, where installed, `__EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json`. Software rendering can increase CPU load. A separate profile isolates the session. Avoid running two players with the same desktop integration identifiers.

## Controls

- **Ctrl K** opens commands. Type `CHROMA`, `Adaptive` or `Horizon` to switch player layouts. Type `Studio` to toggle lyrics during playback.
- Select a mood with the pointer or use the arrow keys, Home or End on the focused tuner. Drag and release to snap to a mood.
- Click the artwork or track information to toggle Now Playing. Focus the seek bar and press Left or Right to seek five seconds.
- Drag or scroll on the dial, use Up and Down while focused, or click its center to toggle mute. The More menu also offers a volume slider.
- Hover the cover or title to expand into Horizon. Click the center of Precision Orbit to play or pause. Scrub around its edge to seek. Pin it to keep controls visible. Choose Adaptive, Always expanded or Compact and set the collapse delay in Appearance.
- Use More to reach additional playback controls, including actions that move there at narrow widths. Escape returns from extended controls.
- Toggle artwork backgrounds in **Settings → Appearance**. Choose Fluid, Minimal or Reduced under Motion.
- Profile-dependent library and recommendation features need sign-in. Hosted lyrics and Last.fm integrations that require private build credentials are unavailable by default. No private keys or listening sessions belong in this checkout.

[Brand](BRAND.md) · [Design system](DESIGN_SYSTEM.md) · [Motion](MOTION_SYSTEM.md) · [Changes](CHANGELOG.md) · [Local QA](TESTING.md) · [GPL-3.0-only](LICENSE)
