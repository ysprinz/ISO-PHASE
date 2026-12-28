# Local validation · SIGNAL v2.1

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
