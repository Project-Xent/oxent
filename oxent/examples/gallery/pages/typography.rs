use crate::common;
use oxent::{A11y, El, FlexAlign, FlexWrap, FontStyle, FontWeight, TextTrim, Ui};

const RAMP: [(&str, f32, bool); 8] = [
    ("Caption — 12", 12.0, false),
    ("Body — 14", 14.0, false),
    ("Body Strong — 14 SemiBold", 14.0, true),
    ("Body Large — 18", 18.0, false),
    ("Subtitle — 20 SemiBold", 20.0, true),
    ("Title — 28 SemiBold", 28.0, true),
    ("Title Large — 40 SemiBold", 40.0, true),
    ("Display — 68 SemiBold", 68.0, true),
];

#[derive(Default)]
pub struct State;

#[derive(Clone)]
pub enum Msg {}

pub fn update(_: &mut State, msg: Msg) {
    match msg {}
}

fn ramp_row<'ui>(ui: &Ui<'ui, Msg>, (label, size, strong): (&str, f32, bool)) -> El<'ui, Msg> {
    let weight = if strong { FontWeight::SemiBold } else { FontWeight::Regular };
    ui.text(label).fontsize(size).fontweight(weight).into()
}

pub fn view<'ui>(_: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let ramp: Vec<El<'ui, Msg>> = RAMP.iter().map(|r| ramp_row(ui, *r)).collect();
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "Typography", "The WinUI 3 type ramp, explicit font_family, and FontIcon."),
            ui.card().gap(10).children(ramp),
            common::example(
                ui,
                "Text with explicit font_family.",
                ui.card().gap(8).children((
                    ui.text("Cascadia Code — Monospace sample").fontfamily("Cascadia Code").fontsize(16),
                    ui.text("Consolas — Fallback monospace sample").fontfamily("Consolas").fontsize(16),
                    ui.text("Georgia — Serif editorial sample").fontfamily("Georgia").fontsize(16),
                )),
            ),
            common::example(
                ui,
                "FontIcon glyphs, sizes, colors, and RTL mirroring.",
                common::card(
                    ui,
                    ui.row().gap(16).items(FlexAlign::Center).wrap(FlexWrap::Wrap).children((
                        ui.fonticon("Home"),
                        ui.fonticon("Settings").a11y(A11y::new().name("Settings icon")),
                        ui.fonticon("Search"),
                        ui.fonticon("Heart").fontsize(28).fg(0xC42B_1CFF),
                        ui.fonticon("Refresh").fontsize(28).fg(0x0078_D4FF),
                        ui.fonticon("\u{E734}").fontsize(24),
                        ui.fonticon("Forward").mirrorrtl(true),
                    )),
                ),
            ),
            common::example(
                ui,
                "Multiline wrapping, truncation, and text selection.",
                ui.card().gap(12).items(FlexAlign::Stretch).children((
                    ui.text(
                        "Project Xent shapes DirectWrite paragraphs across scripts, wrapping cleanly inside responsive containers while preserving line metrics and baseline rhythm.",
                    )
                    .fontsize(14)
                    .textwrap(true),
                    ui.text(
                        "When vertical space is limited, setting max_lines to 2 with word_ellipsis truncates overflowing prose neatly at a word boundary without clipping stacked glyphs or descenders.",
                    )
                    .fontsize(14)
                    .textwrap(true)
                    .maxlines(2)
                    .trim(TextTrim::WordEllipsis),
                    ui.text(
                        "Selectable paragraph:\nDrag with the mouse or use Shift+Arrow keys and Ctrl+C to copy across multiple lines.",
                    )
                    .fontsize(14)
                    .textwrap(true)
                    .selectable(true),
                )),
            ),
            common::example(
                ui,
                "Font style and decorations.",
                ui.card().gap(8).children((
                    ui.text("Italic underlined sample").fontsize(16).fontstyle(FontStyle::Italic).decorations(1),
                    ui.text("Strikethrough sample").fontsize(16).decorations(2),
                )),
            ),
        ))
        .into()
}
