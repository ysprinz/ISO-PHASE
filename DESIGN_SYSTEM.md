# SIGNAL v2.1 — Refined Frequency

## Surfaces

The default preset lives in [signal.json](assets/themes/presets/signal.json). Dark pages use #080808 with near-black #111111 hardware. Light pages use warm #F2F1EC with darker controls. Secondary text on dark pages is #A4A4A4. Red #FF3030 marks selection, playback progress, volume and favorite state. Album art retains its own color. Custom accent and installed interface font settings take precedence.

## Type

- Space Grotesk at 680 for large bold headings. Discover tops out at 48 px, release headings at 36 px and the featured title at 32 px. Preserve the theme’s heading tracking.
- Geist at 400, 500, 600 and 700 for interface copy, with 350 and 800 available. The dock uses 14 px titles above 12 px credits.
- Doto at 820 for the wordmark and local clock. The Studio timer retains the hand-drawn matrix.
- Geist Mono at 500 for technical readouts. Playback timestamps use 10.5 px.

The variable TTFs are embedded in the executable. The native font loader supplies weight coordinates, a fallback chain for missing glyphs and the system emoji fallback. No network request is made to load fonts. See [asset licenses](NOTICE.md).

## Components

The loaded deck uses three independently painted surfaces, a 6 px gap, 10 px corners and 1 px internal strokes. Standard height is 72 px with a 48 px cover and 38 px primary action. Compact height is 56 px with a 38 px cover and 30 px action. The right dial radius changes from 25 to 21 px. Compact is automatic below 714 px of available deck width. Below 560 px, during phone playback or with tempo controls open the original adaptive controls take over. The empty state offers search.

The seven [SVG marks](assets/signal/) use a 24-unit view box. Native equivalents in [marks.rs](src/ui/console/marks.rs) draw without SVG decoding in the frame loop. Retain the bundled Lucide glyphs for common actions.

The Discover ruler uses a minimum 86 px step with eight subdivisions. The feature has a maximum sleeve size of 334 px. The index folds when content width is below 980 px. Pickers, playlist actions, library layouts, search and the command palette continue using the native UI.

## Reference notes

- [Radix Slider](https://www.radix-ui.com/primitives/docs/components/slider) and [Base UI Slider](https://base-ui.com/react/components/slider) informed the keyboard and pointer behavior. [Motion](https://motion.dev/docs/spring) informed the comparison of spring responses.
- [Teenage Engineering](https://teenage.engineering/products/tp-7) and [Nothing](https://nothing.tech/) informed physical controls and restrained instrumental type. The [floating dock](https://ui.aceternity.com/components/floating-dock) and [icon button](https://animate-ui.com/docs/primitives/animate-ui/icon-button) studies favored stable target sizes with motion inside the target.
- Reviewed [React Bits](https://reactbits.dev/text-animations/blur-text), [21st](https://21st.dev/), [Magic UI](https://magicui.design/docs/components/animated-list) and [Mobbin](https://mobbin.com/) for entrances and list organization. Avoid blur passes and long per-row stagger. Motion Primitives documentation was unavailable in the v2.1 pass.
- [Lenis](https://lenis.dev/), [ScrollTrigger](https://gsap.com/docs/v3/Plugins/ScrollTrigger/) and [TanStack Virtual](https://tanstack.com/virtual/latest/docs/introduction) were evaluated against egui scrolling. Retain one native scroll owner per viewport and virtualize long rows.

These are design references. No external component code was incorporated.
