# Source and licenses

SIGNAL is an independent modified distribution of [Aeri](https://github.com/grapedjuice/aeri/tree/8050c35d70dd82dcd9bf7b8ab924bac3d82b1317) by grapedjuice and contributors. The original authors retain their copyrights. See the [original history](https://github.com/grapedjuice/aeri/commits/8050c35d70dd82dcd9bf7b8ab924bac3d82b1317/) for authorship.

On 2026-12-28 the SIGNAL project modified the desktop shell, themes, transport, browsing, audio display, lyrics, mini player, localization, branding, update feed and distribution. The source and modifications are distributed under [GNU GPL version 3 only](LICENSE). Corresponding source for this preview is available at [v2.0.0-preview.1](https://github.com/ysprinz/SIGNAL/tree/v2.0.0-preview.1).

## Acknowledgements

- [egui](https://github.com/emilk/egui) for the interface, [rodio](https://github.com/RustAudio/rodio) and Symphonia for audio.
- Browsing, search and your library come straight from YouTube Music's own web API, the one music.youtube.com uses.
- Signed-in stream URLs are decoded with yt-dlp's [EJS](https://github.com/yt-dlp/ejs) solver running in QuickJS.
- Listen together runs on a small relay built with [workers-rs](https://github.com/cloudflare/workers-rs) on Cloudflare Durable Objects.
- The animated background is based on Kawarp from [Better Lyrics](https://github.com/better-lyrics), and the theme presets are adapted from the Better Lyrics theme store, with credit to each theme's creators.
- Recognize song fingerprints audio with code from [SongRec](https://github.com/marin-m/SongRec) (GPL-3.0).
- Japanese romanization reads lyrics with [Lindera](https://github.com/lindera/lindera) and the IPADIC dictionary, with words from [UniDic](https://clrd.ninjal.ac.jp/unidic/) (BSD license) that IPADIC doesn't have.
- Fonts: Inter, DM Sans, Google Sans Flex, Figtree and Instrument Sans (SIL OFL 1.1). Icons: Lucide.

