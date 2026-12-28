# ISO PHASE · CHROMA

![ISO PHASE lockup](assets/iso-phase/lockup.svg)

Use uppercase ISO PHASE with one space. CHROMA names the compact player and the 3.1 release. Precision Orbit is its circular seek control. Horizon is the expanded transport. Use the square mark alone at launcher sizes. Keep the gaps clear and give the symbol at least one eighth of its width in surrounding space. Use warm white on near-black, reverse on light surfaces, and reserve the single accent square for the lockup and startup.

## Six vector studies

The [original vectors](assets/iso-phase/concepts/) were compared at 16, 24, 48 and 128 pixels.

| Study | Small-size assessment |
| --- | --- |
| 01 Parallel stripes | Clear rhythm, little distinction from a hatch pattern |
| 02 Brackets | Balanced, central gap narrows at 16 px |
| 03 Offset channels | Strong horizontal flow, narrow interior corners |
| 04 Split tiles | Clear outer edge, uneven visual weight |
| 05 Matrix | Stable grid, reads as a generic layout control |
| 06 Rising bands | Selected for the diagonal path and distinct corner cuts at small sizes |

The symbol uses a 48-unit square inside a 64-unit tile. [Application](assets/iso-phase/app.svg), [transparent](assets/iso-phase/symbol.svg), [black](assets/iso-phase/black.svg), [white](assets/iso-phase/white.svg), [tray](assets/iso-phase/tray.svg), [small](assets/iso-phase/small.svg) and [PNG sizes](assets/iso-phase/png/) share the same geometry. The [startup drawing](src/ui/console/motion.rs) animates the bands natively.

## Compatibility

The live Linux ID is `io.github.ysprinz.IsoPhase`. Keep the existing `signal-frequency` profile, preset key, stored preferences, executable and URI handlers for compatibility. Existing source URLs point to the historical repository. The live installer backs up its previous generated menu entry. A manually pinned legacy shortcut may need to be pinned again. Existing icon choices are preserved.
