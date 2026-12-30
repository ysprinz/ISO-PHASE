# Source and licenses

ISO PHASE is an independent modified distribution of [Aeri](https://github.com/grapedjuice/aeri/tree/8050c35d70dd82dcd9bf7b8ab924bac3d82b1317) by grapedjuice and contributors. The original authors retain their copyrights. See the [original history](https://github.com/grapedjuice/aeri/commits/8050c35d70dd82dcd9bf7b8ab924bac3d82b1317/) for authorship.

On 2026-12-28 the SIGNAL project modified the desktop shell, themes, transport, browsing, audio display, lyrics, mini player, localization, branding, update feed and distribution. The source and modifications are distributed under [GNU GPL version 3 only](LICENSE). The [v2.1.0 tag](https://github.com/ysprinz/ISO-PHASE/tree/v2.1.0) contains the matching source, build files and launcher.

On 2026-12-28 SIGNAL v2.2 modified motion preferences, rendering, Studio, lyrics lookup and caching, controls, settings and documentation. The v2.1.0 tag corresponds to the earlier downloadable archive.

[Matching source for ISO PHASE 3.0.0](https://github.com/ysprinz/ISO-PHASE/tree/v3.0.0) includes the build instructions and packaging scripts.

On 2026-12-28 ISO PHASE 3.1.0 added CHROMA, Precision Orbit, layout commands and Linux graphics options. [Corresponding source and build scripts](https://github.com/ysprinz/ISO-PHASE/tree/v3.1.0).

## Upstream attribution

Based on Aeri. Credit to the original developers and contributors. The checkout at commit 8050c35d70dd82dcd9bf7b8ab924bac3d82b1317 records contributions by grapedjuice, Suko, René, Burak Çayır, Pelotrio, Helbet Mathias and many others. The source history linked above is authoritative for individual contributions. The upstream Cargo manifest identifies GPL-3.0-only. The root license and the 12 additional upstream license files were compared byte for byte against that revision.

On 2026-12-28 SIGNAL v2.1 changed the display typography, browser, transport controls, density preference, settings attribution, icon artwork, animation and scroll behavior. The player backend is derived from Aeri. Keep the license and notices with copies. For redistribution, review GPL sections 4–6, preserve dates and modification notices and provide the matching complete corresponding source and applicable installation information. This local build carries no warranty.

## Local assets

The four variable fonts are unmodified TrueType files from Google Fonts. Each is distributed under the SIL Open Font License 1.1.

| Family | Upstream | Notice |
| --- | --- | --- |
| Space Grotesk | [Space Grotesk Project Authors](https://github.com/google/fonts/tree/main/ofl/spacegrotesk) | [OFL](assets/fonts/LICENSE-spacegrotesk.txt) |
| Geist | [Geist Project Authors](https://github.com/google/fonts/tree/main/ofl/geist) | [OFL](assets/fonts/LICENSE-geist.txt) |
| Geist Mono | [Geist Project Authors](https://github.com/google/fonts/tree/main/ofl/geistmono) | [OFL](assets/fonts/LICENSE-geistmono.txt) |
| Doto | [Doto Project Authors](https://github.com/google/fonts/tree/main/ofl/doto) | [OFL](assets/fonts/LICENSE-doto.txt) |

The seven SIGNAL SVG marks and equivalent native polylines are original additions. The inherited Lucide subset retains [its notice](assets/fonts/LICENSE-lucide.txt). The existing [fonts](assets/fonts/), [UniDic](assets/japanese/LICENSE-unidic.txt), [OpenSSL](linux/LICENSE-openssl.txt), [epaint](vendor/epaint/), [souvlaki](vendor/souvlaki/) and [winit](vendor/winit/) notices remain in place. Cargo.lock records dependency versions. No third-party UI kit or animation library was imported for v2.1.

## Acknowledgements

- [egui](https://github.com/emilk/egui) for the interface, [rodio](https://github.com/RustAudio/rodio) and Symphonia for audio.
- Browsing, search and your library come straight from YouTube Music's own web API, the one music.youtube.com uses.
- Signed-in stream URLs are decoded with yt-dlp's [EJS](https://github.com/yt-dlp/ejs) solver running in QuickJS.
- Listen together runs on a small relay built with [workers-rs](https://github.com/cloudflare/workers-rs) on Cloudflare Durable Objects.
- The animated background is based on Kawarp from [Better Lyrics](https://github.com/better-lyrics), and the theme presets are adapted from the Better Lyrics theme store, with credit to each theme's creators.
- Recognize song fingerprints audio with code from [SongRec](https://github.com/marin-m/SongRec) (GPL-3.0).
- Japanese romanization reads lyrics with [Lindera](https://github.com/lindera/lindera) and the IPADIC dictionary, with words from [UniDic](https://clrd.ninjal.ac.jp/unidic/) (BSD license) that IPADIC doesn't have.
- Fonts: Inter, DM Sans, Google Sans Flex, Figtree and Instrument Sans (SIL OFL 1.1). Icons: Lucide.


On 2026-12-28 ISO PHASE v3.0 changed the visual identity, player layout, desktop integrations, startup and appearance preferences. The new application mark, six studies and lockup are original vector drawings included under the project license. Earlier release names above identify historical changes.

ISO PHASE 3.1.1 changes the Discord activity defaults and the Linux release and live update launchers. The original Aeri credits and license terms remain in effect.
