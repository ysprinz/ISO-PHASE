<img src="assets/icon/signal.png" width="116" alt="SIGNAL logo">

# SIGNAL v2.2 — Precision in Motion

A native desktop music player for Linux. Tune Discover by mood, inspect the queue, switch between Artwork, Immersive and Studio, or use the floating mini player.

**Based on [Aeri](https://github.com/grapedjuice/aeri).** Credit to the original developers and contributors. SIGNAL redesigns the interface around Aeri’s playback engine, provider integrations, library, queue and desktop controls. See [credits and license notices](NOTICE.md).

Studio contains synchronized lyrics. Select Fluid, Minimal or Reduced in **Settings → Appearance → Motion**. The changes on this branch are available from source. The downloadable 2.1 build predates them.

## [Download SIGNAL 2.1 for Linux](https://github.com/ysprinz/SIGNAL/releases/tag/v2.1.0)

Download the Linux x86_64 archive and SHA256SUMS to the same folder. Run the following from that folder.

```sh
sha256sum -c SHA256SUMS
tar -xzf signal-2.1.0-linux-x86_64.tar.gz
cd signal-2.1.0-linux-x86_64
./signal
```

The portable build uses system libraries for GTK 3, WebKitGTK 4.1, ALSA, D-Bus and Mesa on Fedora 45. Other distributions may need to build from source. The launcher uses software rendering by default. Try `SIGNAL_GPU=1 ./signal` to use your system graphics settings. The 2.1 profile is separate from the earlier preview.

## SIGNAL · live Linux launcher

The SIGNAL icon combines a vinyl record, a waveform S and a red position marker. The desktop launcher uses a separate data profile and leaves other installed music players alone.

After installing the build dependencies below, run these commands in a trusted checkout with Python 3, ImageMagick and desktop-file-utils installed.

```sh
CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked --config 'profile.dev.package."*".opt-level=0'
./linux/install-signal.sh
gtk-launch io.github.ysprinz.SIGNAL
```

Keep the checkout in place. While SIGNAL is running, saved changes under `src`, `assets`, `locales` and `site/badge`, or to the Cargo manifests and build script, trigger a locked offline build. New code runs automatically after a successful build. The app waits for playback to pause before closing and reopening. A failed build leaves the previous version running. Only use this mode with source you trust. No remote polling or automatic Git pushes occur.

The launcher and desktop entry are installed for the current user. The log is under `$XDG_CACHE_HOME/signal-frequency/build.log` (normally `~/.cache/signal-frequency/build.log`). Settings live under `$XDG_DATA_HOME/signal-frequency`. Override the default software rendering with `SIGNAL_GPU=1`.

## Local development

Use a current stable Rust toolchain and the system development libraries for GTK 3, WebKitGTK 4.1, ALSA, X11, OpenSSL and D-Bus. The tested environment is Fedora 45 x86_64.

On Debian-based systems the build dependencies include

```sh
sudo apt install build-essential pkg-config perl libasound2-dev libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev libdbus-1-dev libssl-dev
```

From this directory run

```sh
export YTM_DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/signal-2.2"
cargo build --locked
./target/debug/ytm-rs
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --release --locked
```

The internal executable name remains `ytm-rs`. For a blank window on a hybrid graphics system, try Mesa software rendering with `LIBGL_ALWAYS_SOFTWARE=1` and, where installed, `__EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json`. Software rendering can increase CPU load. A separate profile isolates the session. Avoid running two players with the same desktop integration identifiers.

## Controls

- **Ctrl K** opens commands. **Ctrl M** opens the mini player.
- Select a mood with the pointer or use the arrow keys, Home or End on the focused tuner. Drag and release to snap to a mood.
- Click the artwork or track information to toggle Now Playing. Focus the seek bar and press Left or Right to seek five seconds.
- Drag or scroll on the dial, use Up and Down while focused, or click its center to toggle mute. The More menu also offers a volume slider.
- Change density from More or Settings → Appearance → Playback dock. More also opens the expanded legacy controls. Use the top handle to return.
- Profile-dependent library and recommendation features need sign-in. Hosted lyrics and Last.fm integrations that require private build credentials are unavailable by default. No private keys or listening sessions belong in this checkout.

[Design system](DESIGN_SYSTEM.md) · [Motion](MOTION_SYSTEM.md) · [Changes](CHANGELOG.md) · [Local QA](TESTING.md) · [GPL-3.0-only](LICENSE)
