# ISO PHASE — HORIZON motion

Open **Settings → Appearance → Motion → Animation profile**. The profile applies immediately and persists with the local settings. The startup wordmark has its own switch.

| Profile | Behavior |
| --- | --- |
| Fluid | Default. Includes page movement, sleeve travel, lyric glow, loading pulse and optional audio meters. |
| Minimal | Retains shorter control feedback and follow scrolling. Skips entrances, decorative rotation, lyric glow, animated placeholders and spectrum work. |
| Reduced | Switches state immediately, disables movement and disables wheel smoothing. Playback and manual seeking continue to use the audio clock. |

Animation speed Off and zero motion amount override the profile. Linux checks GTK 3 and 4 configuration, KDE's animation duration factor and GNOME's enable-animations setting on a background thread at launch. A desktop request for reduced motion overrides the saved choice. A change to a system setting is read on the next launch. An unavailable preference leaves the local choice in effect.

## CHROMA and Precision Orbit

[Horizon](src/ui/console/horizon.rs) rests at 328 × 60 logical pixels. After 100 ms of hover intent, the shared transport grows into an 84 px player. A critically damped spring retains velocity through reversals with nominal 260 ms opening and 220 ms closing times. Pointer departure starts a configurable 500 ms delay. Pinning, keyboard focus, dragging a control or opening the queue holds the player open. Escape releases it. Hovering or dragging the ruler previews the timestamp immediately. The ruler draws its ticks in a single mesh. A click or release commits the seek. Leaving the ruler restores the playback position. Compact mode requires explicit activation. Always expanded keeps the complete transport visible.

[Precision Orbit](assets/iso-phase/precision-orbit.svg) has 60 radial strokes at six-degree intervals. At startup of the first orbit, Rust reads the endpoints once. One mesh shows completed and remaining ticks. The marker uses the continuous playhead angle starting at noon. The artwork analysis supplies two colors for the surface and a light tint for completed ticks. CHROMA caches 24 palettes and blends from the currently visible colors over 400 ms. The cover uses the existing 180 ms transition.

Hover the track details to expand. The orbit area deliberately holds the compact layout steady for pointer input. Drag around its outside edge to preview and release to seek. Center presses toggle playback. The progress display reads the existing player clock during ordinary frames. No independent tick timers run.

At launch the bands slide into alignment, the wordmark appears, and a small accent square lights before the layer fades. The startup animation skips hidden windows, restored Now Playing and motion profiles without decorative effects.

## Navigation and frame pacing

The sidebar uses a 260 ms spring. Navigation labels keep their final text layout while the panel clips them. The rail and sidebar take turns drawing the brand. Both sides of the queue drawer use the same eased progress. During transitions the app lets the display drive frame timing and restores the idle limiter when movement settles. Reduced motion remains available.

## Timing

[Motion primitives](src/ui/console/motion.rs) supply nominal seconds. The theme's existing speed and fade multipliers still affect egui widgets. The preset springs use time to 99% settlement and a closed-form critically damped response. They keep velocity across reversals and cap integration steps at 50 ms. Snappy drives the dial, Precision drives the needle, and Fluid moves the rail marker. Resting springs stop requesting frames.

| Interaction | Nominal duration |
| --- | ---: |
| Immediate menu highlight | 60 ms |
| Press | 80 ms |
| Hover and focus | 120 ms |
| Icon and seek preview | 140 ms |
| Toggle, menu and notification | 160 ms |
| Small layout change, metadata and sleeve dissolve | 180 ms |
| Page | 200 ms |
| Drawer | 240 ms |
| Shared sleeve and Discover background | 300 ms |
| Studio sheet | 320 ms |
| Optional startup | 400 ms |

The cubic Bézier presets use Standard (0.2, 0, 0, 1), Enter (0.16, 1, 0.3, 1), Exit (0.4, 0, 1, 1) and Emphasized (0.22, 1, 0.36, 1). The implementation solves for the time coordinate before sampling the output. It is used on short surface transitions. The initial wordmark is a paint layer with no hit target. Clicking, scrolling or pressing a key dismisses it.

## Rendering and input

ISO PHASE uses Rust, eframe and egui. The Linux launcher selects Mesa software rendering by default for compatibility. Set `SIGNAL_GPU=1` to use the system's graphics selection. The player is an immediate-mode application. Each requested frame visits the visible interface. Its cost depends on the number of visible rows and glyphs, texture uploads and the graphics driver.

- A single native scroll area owns each page. Page-specific identities preserve offsets. Native wheel input, existing optional smoothing and dragging share the same event path.
- Discover decodes and lightly softens one cover on a worker. A replacement receiver prevents late artwork after a skip. A single textured mesh fades the sleeve into the page. The fallback is a random feed cover when the queue has no usable thumbnail.
- The daily selection and dock share a bounded cover stack. Image completion wakes the UI. A deadline permits a placeholder if the next image never arrives. Stable covers skip alpha-vector calculation.
- Horizon uses one continuous surface with responsive control spacing. Button feedback changes the painted face. The precision ruler shares seek logic with the standard timeline. Pointer input sets the seek preview and volume immediately. The audio engine remains authoritative.
- The sleeve moves from the dock into the sheet and between listening modes. A mode change during flight starts at the currently displayed position. Resizing retargets the destination without restarting the animation.
- Studio owns a cancellable provider session. A line boundary changes the highlighted index. Visible lines and a small overscan region receive layout. Glow uses cached masks with animated opacity. Following stops on manual input and resumes with Live lyrics. Instrumental and untimed material use the provider's actual capabilities.
- Queue rows use stable hit rectangles and painted offsets. The active track and row grip remain interactive. Popups retain egui focus handling. Toast timing is independent of the command that triggered it.
- Real meters use the existing audio analysis service. Offscreen, paused, minimized, compact Studio and low-motion states suppress analysis. The matrix loading pattern is decorative.

## References and attribution

[Motion](https://motion.dev/docs/react-transitions) informed the separation between springs and time-based transitions. [MDN](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API) illustrates the shared-element concept. [Cubic Bézier](https://cubic-bezier.com/) describes the timing controls. The React component collections and browser animation tools target other runtimes. No third-party animation code, artwork, fonts, assets or runtime dependencies were added. Existing licenses and upstream attribution are in [NOTICE.md](NOTICE.md). See [validation](TESTING.md) for measurements and limits.
