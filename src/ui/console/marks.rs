//! Original 24-unit marks. The same polylines are supplied as SVG in assets/signal.
use egui::{Color32, Pos2, Stroke, Ui, vec2};
#[derive(Clone, Copy)]
pub(crate) enum Mark {
    Frequency,
    Spectrum,
    Dial,
    Activity,
    Glyph,
    Modes,
    Output,
}
pub(crate) fn draw(ui: &Ui, c: Pos2, size: f32, mark: Mark, color: Color32) {
    let paths: &[&[(u8, u8)]] = match mark {
        Mark::Frequency => &[&[(2, 13), (6, 13), (9, 4), (14, 20), (17, 11), (22, 11)]],
        Mark::Spectrum => &[
            &[(3, 10), (3, 14)],
            &[(7, 6), (7, 18)],
            &[(12, 2), (12, 22)],
            &[(17, 7), (17, 17)],
            &[(21, 10), (21, 14)],
        ],
        Mark::Dial => &[
            &[
                (5, 19),
                (2, 14),
                (3, 8),
                (7, 4),
                (12, 2),
                (17, 4),
                (21, 8),
                (22, 14),
                (19, 19),
            ],
            &[(12, 13), (17, 7)],
        ],
        Mark::Activity => &[
            &[(3, 18), (3, 13)],
            &[(8, 18), (8, 7)],
            &[(13, 18), (13, 10)],
            &[(18, 18), (18, 4)],
            &[(2, 22), (21, 22)],
        ],
        Mark::Glyph => &[
            &[(5, 5), (6, 5)],
            &[(12, 5), (13, 5)],
            &[(19, 5), (20, 5)],
            &[(5, 12), (6, 12)],
            &[(12, 12), (13, 12)],
            &[(19, 12), (20, 12)],
            &[(5, 19), (6, 19)],
            &[(12, 19), (13, 19)],
            &[(19, 19), (20, 19)],
        ],
        Mark::Modes => &[
            &[(3, 4), (21, 4), (21, 20), (3, 20), (3, 4)],
            &[(9, 4), (9, 20)],
            &[(13, 9), (17, 12), (13, 15), (13, 9)],
        ],
        Mark::Output => &[
            &[(2, 16), (2, 4), (22, 4), (22, 16)],
            &[(6, 21), (12, 13), (18, 21), (6, 21)],
        ],
    };
    let scale = size / 24.;
    let stroke = Stroke::new((1.8 * scale).max(1.25), color);
    for path in paths {
        for pair in path.windows(2) {
            let at = |(x, y): (u8, u8)| c + vec2(x as f32 - 12., y as f32 - 12.) * scale;
            ui.painter()
                .line_segment([at(pair[0]), at(pair[1])], stroke);
        }
    }
}
