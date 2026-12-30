# ISO PHASE validation

## 3.1.1 · Linux updates

Run `bash linux/test-updater.sh` for isolated installer and launcher checks. The test supplies a local release feed, simulates a version change and checks the daily limit, disabled updates, downgrade protection, failure recovery and live source selection. The deliberate checksum failure must leave the current version unchanged.

Run `cargo test --locked discord::tests` for the activity payload tests. These check the outgoing data, including custom names. The actual display also depends on the Discord client.

## 3.1.0 · CHROMA

The 3.1.0 Linux x86-64 release was built offline with the committed lockfile. The optimized build was exercised at 1440 × 900 and 760 × 540 on an isolated Weston desktop with a muted test profile. Screenshots in the README show this build with illustrative data. The checks covered Discover, sidebar expansion, CHROMA, Horizon, the queue, Studio and window resizing.

Build the archive from the checkout root with these release settings:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_OPT_LEVEL=1 cargo build --release --locked
bash linux/package.sh
(cd target/dist && sha256sum -c SHA256SUMS)
```

## 3.0.0 · HORIZON

Locked development and optimized Linux x86-64 builds completed. The full suite passed 2,348 tests with 55 ignored. Tested on Fedora 45 using Weston and Mesa software rendering. The desktop launcher was checked on Hyprland with a 1440 × 900 floating window and ISO PHASE MPRIS identity.

The optimized build was checked at 1440 × 900 and 760 × 480. The sidebar and rail each show a single wordmark. Tests exercised the queue, seek drag, volume, Studio lyrics and settings with isolated profiles and a muted fixture. The new images are captures of those sessions. Track and lyric test data are illustrative.

## Before and after

One paired run per view, using the same release flags and Wayland buffer attachment timings. Numbers include resizing, startup and idle intervals. Lower gaps are preferable. System load and cache state can affect these results.

| View | Version | Median gap ms | p95 ms | CPU seconds | Peak MiB |
| --- | --- | ---: | ---: | ---: | ---: |
| Discover | 2.2 | 27.65 | 49.17 | 27.16 | 224.3 |
| Discover | 3.0 | 25.07 | 45.70 | 19.43 | 225.3 |
| Studio | 2.2 | 17.24 | 32.16 | 24.18 | 208.3 |
| Studio | 3.0 | 17.29 | 30.51 | 25.08 | 208.3 |

Studio median intervals were similar and CPU time increased slightly. The Discover wheel interval median went from 35.28 to 28.92 ms. Software rendering did not sustain 60 FPS. The combined seek, volume and Studio transition run measured 18.34 ms median and 43.83 ms p95. These results do not predict hardware GPU performance.

## Build and limitations

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_OPT_LEVEL=1 cargo build --release --locked
bash linux/package.sh
```

The prebuilt archive targets modern x86-64 Linux. Other platforms, real high-DPI displays, signed-in services and speaker output were not independently validated for this release. Streaming integrations depend on provider availability. The installer verifies checksums from the same GitHub release and does not provide independent signature verification.

## Historical validation for 2.2

## Performance comparison

The baseline was the working 2.2 tree with the existing Studio, cover background and lyric glow, immediately before the motion work. Both native binaries used the same locked dependencies and Linux release flags as the distributed 2.1 build, shown below. The comparison was made before a final change to the profile dropdown in Settings. That control is outside the measured views.

Fedora Linux, a headless Weston compositor, Mesa llvmpipe software rendering, a muted local fixture and an initial 1440 × 900 window. Each build followed the same scripted wheel, navigation, resize, lyric scroll and track change sequence. Wayland client tracing recorded successive buffer attachments on the main surface. CPU adds process user and system seconds. Memory is peak resident MiB. First buffer is relative to the first Wayland message.

| Run | Median gap ms | p95 gap ms | Gaps over 16.67 ms | First buffer ms | CPU s | Peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Discover before | 33.16 | 48.50 | 211 / 217 | 1006 | 16.05 | 232.9 |
| Discover after | 32.57 | 45.45 | 228 / 249 | 210 | 18.53 | 232.7 |
| Studio before | 18.22 | 30.31 | 354 / 453 | 152 | 18.96 | 208.2 |
| Studio after | 16.94 | 24.25 | 292 / 499 | 146 | 21.89 | 214.8 |

In the wheel interval between 1.85 and 4.2 seconds, Discover's median gap was 35.75 ms before and 35.87 ms after. The 95th percentile fell from 52.79 to 45.74 ms. The longest full-run gap increased from 82.99 to 164.58 ms. In Studio the longest gap fell from 46.57 to 42.35 ms. Both new runs submitted more frames and consumed more aggregate CPU time.

These single runs include startup, deliberate idle periods, compositor pacing and other workstation activity during compilation and tests. They show neither a sustained 60 Hz result nor a reliable startup speedup. Buffer submissions cannot establish physical dropped frames, GPU utilization, or separate UI and compositor costs. Hardware acceleration, minimized power consumption and physical high-refresh displays remain unmeasured. The Linux launcher retains its existing compatibility setting.

## Functional coverage

The locked development and optimized Linux builds completed. After routing the animation selector through the themed menu, the rebuilt suite finished in 76.23 seconds with 2,348 passed, 0 failed and 55 ignored. The final selector was also checked in the live development build.

- Verified native rendering at 1440 × 900 and compact sizes, short startup, track-dependent Home artwork, category dragging, daily selection, Studio and synchronized line follow.
- Exercised volume and seek dragging, timestamp preview, changing tracks, rail navigation, queue reordering, settings search and scrolling a synthetic 10,000-entry local downloads library.
- Checked queue order and the matching active row after a drag. Tested media used a local silent fixture with synthetic metadata. The test did not validate external provider availability or physical audio output.
- The regression suite includes session cancellation, seek and timestamp boundaries, manual scrolling, compact layouts, spring convergence, easing bounds, profile mapping and settings import validation. Local mock servers need loopback permission.
- No changes to dependency versions. The internal package version is 2.2.0.

- Verified a saved Minimal profile, a live Fluid to Reduced change and a GTK reduced-motion override in separate test profiles.

## Previous validation for v2.1


This document covers source validation for version 2.1. Screenshots and development binaries remain local. The optimized Linux executable launched successfully and rendered Discover under Weston. The published 2.0 preview is a separate build.

## Build and test environment

Fedora 45 x86_64, Rust 2024, egui, headless Weston and Mesa software rendering. Development checks used locked, offline dependencies with debug symbols off and unoptimized dependency code for the cached development profile. The development build passed. Clippy with all targets and warnings as errors passed, including type checking. No standalone cargo check was needed.

The compiled regression suite completed in 61.86 seconds with 2,353 passed, zero failed and 55 ignored. This includes the new frame-rate independence test at 30, 60, 120 and 144 simulated steps per second. The test measures mathematical convergence, not display refresh. The last changes after the test executable was compiled gave the tuner a stable ID and added an opt-in focus flag for scripted debug sessions. These changes were covered by a new development build, Clippy and the focused interaction check.

## Rendered checks

The local review folder contains screenshots from the native player, including earlier passes where the control layout stayed the same. Main review sizes were 800×640, 1250×800, 1280×820 and 1920×1080. The large frame was explicitly sized. A 1.5× egui zoom run captured 1770×1140 pixels. The test did not use the physical window manager's maximize action.

| Area | What was checked |
| --- | --- |
| Discover | Dark and light, clock, title, artwork, real provider metadata, folded index, long titles, shelves and wheel scrolling |
| Tuner | Drag to Relax, release, then Right Arrow to Feel good with a corresponding change in recommendations |
| Navigation | Page Down and Page Up moved content while the rail and player stayed fixed. Captured command palette |
| Search and collections | Search for jazz, album, artist and playlist from provider metadata. Corrected route labels and reduced artist heading size after visual review |
| Library | Signed-out explanation with sign-in and downloads actions |
| Player | Standard and compact modules at both tested widths, overflow menu, artwork click to open Studio, dial drag to 52%, center click to mute, Immersive, queue and lyrics |
| Settings | General, Appearance, density switch, About and license links |
| Loading and scrolling | Scripted line-wheel input, point-based swipe phases, keyboard paging and viewport changes |

The headless session has no physical keyboard seat. With YTM_SCRIPT_FOCUS=1 in debug scripting, egui receives a focused window and still performs normal internal focus checks. This let the scripted arrow key reach the selected station. No focus override occurs in ordinary use.

The loaded player uses an isolated paused fixture with synthetic metadata and original lyric timings. Its intentionally unavailable track ID generates a provider warning. No fixture was added to production code, and no protected music was fetched for testing. The test compositor also logs a clipboard fallback and a C-locale warning. Live authentication, account writes, playlist edits, continuous playback, lyric alignment against live audio, physical media keys, hardware acceleration and physical mouse or trackpad behavior remain unverified. The app does not expose a reliable buffered time range. The dock shows a buffering indicator and never guesses a buffered percentage.

## Before and after

Three interleaved pairs of development builds used the same settings profile, 1280×820 viewport, software rendering and six-second scripted wheel and swipe sequence. GNU time recorded the application process. Compilers were also active during part of the measurements. The sample is too small and noisy for a general performance claim.

| Version | Wall seconds | CPU seconds, user plus system | Peak RSS KiB |
| --- | --- | --- | --- |
| 2.0 preview | 6.42, 6.54, 6.47 | 15.91, 12.14, 13.04 | 277500, 276264, 275884 |
| 2.1 local | 6.46, 6.54, 6.47 | 13.91, 13.34, 11.88 | 272844, 271592, 273808 |

Median wall time was 6.47 seconds in both versions. Median peak RSS fell 3,420 KiB and median CPU time rose 0.30 seconds. The timed exit dominates wall time. There is no measured FPS, latency or startup improvement. A hardware frame-time trace and sustained large-library playback session are still needed.

## Remaining work

Verify signed-in filtering, smart shuffle, queue reorder under live playback and playlist mutations. Test real input hardware on Fedora and additional Linux environments. Review narrow and translated layouts with users. The new English strings use the existing fallback mechanism until translated. The existing mini-player runtime is retained. No additional standalone window or dependencies were added.

The Linux release uses the following resource-conscious Cargo settings after two interrupted concurrent builds. The final isolated build completed with optimizations and no LTO.

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_OPT_LEVEL=1 cargo build --locked --release -j 2
```

## CHROMA and NVIDIA PRIME

The 328 × 60 CHROMA revision passed 2,353 Rust tests with 55 ignored. A scripted 1440 × 900 session exercised radial seeking, play/pause, a track change, Horizon expansion, sidebar toggling and resizing. With software rendering on headless Weston, the median interval between buffer submissions in one optimized run was 35.93 ms compared with 37.42 ms in the earlier build. This measures the scripted workload, including idle periods.

On Hyprland, a separate PRIME check used a GeForce RTX 3050 Laptop GPU with driver 620.85.02. Both the optimized and debug windows displayed content. The live player reported NVIDIA OpenGL and appeared in `nvidia-smi`. This verifies device selection and visible output, not sustained frame rate. With NVIDIA device nodes unavailable, the launcher selected Mesa software rendering. To reproduce, use the [renderer settings](README.md#nvidia-prime-offload) and check the live launcher's `player.log` for the latest `gl:` line after each restart.
