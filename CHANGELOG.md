# Changelog

## 3.1.1 — Discord and automatic updates

- Send ISO PHASE explicitly as the default Discord activity name. Keep custom names, track details, and artwork.
- Check for new stable versions in the background on managed Linux installs. Choose automatic updates in Settings or use `iso-phase --auto-update on|off|status`.
- Pin downloads to a release tag, verify its archive before switching and keep the previous installation available. Live checkouts can opt into a separate release cache.

## 3.1.0 — CHROMA

- Seek with Precision Orbit. Drag around the 60 ticks to preview a timestamp and release to jump. The center button controls playback independently.
- Hover the cover or title to expand the 328 × 60 player into Horizon. Pin it open or choose a fixed layout in Appearance.
- Follow the artwork palette as tracks change. The library now fades beneath the player, with a translucent edge and soft shadow.
- Switch layouts or open Studio from Ctrl+K. The collapsed navigation rail is centered and the sidebar shows one wordmark.
- Use NVIDIA PRIME offloading on supported Linux systems. Both launchers accept `--nvidia`, `--software`, `--system` and `--help`.
- Moved the project, support links and update feed to [ysprinz/ISO-PHASE](https://github.com/ysprinz/ISO-PHASE). Existing profiles keep their original locations.

## 3.0.0 — ISO PHASE · HORIZON

- Introduced the square phase symbol, desktop icons, startup motion and new identity across desktop integrations.
- Replaced the three playback panels with a single full player and a precision seek ruler. Removed hover collapse and mini-player entry points.
- Refined Discover, artwork backgrounds and Studio. Added an artwork switch in Appearance.
- Fixed duplicate header branding and added a checksum-verified Linux update command. The live launcher retains its existing data directory.

## 2.2.0 — Precision in Motion (source)

- Added Fluid, Minimal and Reduced motion profiles, a startup toggle and Linux reduced-motion detection.
- Linked Discover's background to the selected track. Idle Discover samples the feed. The daily sleeve now dissolves on selection changes.
- Refined rail feedback, the frequency needle, card presses, dock metadata, volume, transport and segmented progress. Preserved the three modules and floating window.
- Added Studio with cover-matched color, cached lyric glow, timestamp-driven following, manual scrolling and a compact layout. Provider work stops on leaving Studio.
- Added shared sleeve travel, a single pulse for loading placeholders and shorter menu, queue and toast transitions.
- Retained existing dependencies and license notices.

## 2.1.0 — Refined Frequency

- Retained the three-part floating player. Reduced the standard height to 72 px and added a persistent 56 px compact density, with a secondary menu and access to the extended controls.
- Added a favorite with the existing unlike confirmation path, a hover-only title reveal, morphing transport glyph, compact timestamps, a finer LED seek track and a secondary volume slider. Restored direct queue, lyric and audio output actions to the standard deck.
- Added local variable Space Grotesk, Geist, Geist Mono and Doto with their licenses. Added seven original vector marks with native painting equivalents.
- Rebalanced Discover, reduced banner and heading sizes and added a draggable frequency ruler with keyboard controls. Added descriptive page labels and clearer library, search and retry states.
- Added filtering by title and artist to collection tabs with existing sort order and pinning. Kept playlist editing, selection and row actions.
- Added interruptible motion for the dial, tuner, palette, navigation, density and transport, shared sleeve positioning, queue settling, shorter list entrances and motion-aware loading placeholders.
- Added keyboard paging to the workspace while retaining independent native scrollers. Preserved playback, queue, theme and session services.
- Prioritized upstream credit and license links in Settings → About. Updated source and dependency notices.

## 2.0.0-preview.1

Initial SIGNAL desktop preview with Discover, Studio, Immersive, Lyrics and mini player.
