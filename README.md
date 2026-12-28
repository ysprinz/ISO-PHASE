# SIGNAL

A native desktop music player for Linux. Browse YouTube Music by mood, open a record in Studio and switch to timed lyrics without leaving the player.

[Download the Linux preview](https://github.com/ysprinz/SIGNAL/releases/tag/v2.0.0-preview.1) · [Report an issue](https://github.com/ysprinz/SIGNAL/issues) · [License](LICENSE)

![Discover with the mood tuner and daily selection](docs/discover.png)

## Listen your way

- Use **Ctrl K** to search and **Ctrl M** to open the mini player.
- Switch between Studio, Immersive and Lyrics. Select **Up next** to inspect the queue.
- Adjust color, typography and motion in Settings.

![Timed lyric highlighting on a test track](docs/lyrics.png)

## Run the preview

Download the archive and SHA256SUMS from the same release. In the download folder run

```sh
sha256sum -c SHA256SUMS
tar -xzf signal-2.0.0-preview.1-linux-x86_64.tar.gz
cd signal-2.0.0-preview.1-linux-x86_64
./signal
```

This development build targets Fedora 45 x86_64. It uses the system GTK 3, WebKitGTK 4.1, ALSA, D-Bus and Mesa libraries. Sign-in may also require GStreamer good plugins. Other distributions may need a source build.

The launcher uses a separate profile and defaults to Mesa software rendering for compatibility. Set `SIGNAL_GPU=1` to try hardware rendering. No music or accounts are included. Last.fm and hosted lyrics providers requiring private keys are disabled. Live playback and sign-in still need end-to-end testing.

## Build from source

Install a current stable Rust toolchain. On Debian-based systems install the build dependencies with

```sh
sudo apt install build-essential pkg-config perl libasound2-dev libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev libdbus-1-dev
cargo test --locked
cargo build --locked --release
YTM_DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/signal-2-preview" ./target/release/ytm-rs
```

The executable keeps its internal Cargo name for desktop compatibility.

[GPL-3.0-only](LICENSE) · [Source credits and third-party notices](NOTICE.md)
