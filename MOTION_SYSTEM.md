# Interaction and motion

[Motion constants and spring integration](src/ui/console/motion.rs) use nominal seconds. The spring uses the closed-form critically damped solution with velocity retained when retargeting. The 6.64 coefficient puts the response near 99% at the stated duration. Stable frame time is capped at 50 ms. Resting controls stop requesting redraws.

| Interaction | Nominal time | Behavior |
| --- | ---: | --- |
| Press | 90 ms | Inset the painted face within a fixed target |
| Hover | 140 ms | Raise icon contrast and reveal hover background |
| State | 180 ms | Morph the play glyph, fill a favorite, rotate the dial or move the tuner |
| Layout | 240 ms | Settle navigation, density, command palette and queue rows |
| Page | 260 ms | Fade and lift the page once |
| Queue | 300 ms | Slide the drawer |
| Expanded player | 400 ms | Interpolate the sleeve with the existing sheet clock |

The existing theme speed and intensity remain active. Animation Off and zero motion suppress the new positional springs. The existing cover fade waits briefly for artwork and handles rapid changes. A hovered, truncated title moves once after 850 ms and stops at the end. Playback time comes directly from the player clock. The seek line does not start a new tween for every position sample. The volume number follows input immediately while the pointer settles.

Scrolling keeps egui’s wheel smoothing, trackpad impulses, native scrollbar dragging and page-specific IDs. Page Up and Page Down request a native scroll with a line of overlap when the workspace has no competing focus. Queue and lyrics retain separate viewports. Queue animation moves painted shapes without changing row metrics. The shelf cascade stops staggering after five steps. Cover slots retain their size while art loads. The spectrum reads the audio meter and is disabled when the window is hidden or the playback view is inactive.
