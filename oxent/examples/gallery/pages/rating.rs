use crate::common;
use oxent::{El, FlexAlign, Ui};

pub struct State {
    value: f64,
    glyph: f64,
}

impl Default for State {
    fn default() -> Self {
        State { value: -1.0, glyph: -1.0 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Rate(f64, i32),
    Glyph(f64, i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Rate(v, _) => s.value = v,
        Msg::Glyph(v, _) => s.glyph = v,
    }
}

fn rated(value: f64) -> String {
    if value >= 0.0 { format!("Value: {value:.0}") } else { "Unset (-1). Click a star to rate.".to_owned() }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "RatingControl",
                "A star strip: hovering previews the prospective rating under the pointer, a click commits, and re-clicking the current rating clears it back to unset (-1).",
            ),
            common::example(
                ui,
                "An interactive RatingControl with a caption.",
                common::demo(
                    ui,
                    ui.rating().value(s.value).clear(true).text("Your rating").on_rating(Msg::Rate),
                    &rated(s.value),
                ),
            ),
            common::example(
                ui,
                "Read-only, displaying a fractional average as a partial fill.",
                common::demo(ui, ui.rating().value(3.5).readonly(true).text("154 ratings"), "Value: 3.5"),
            ),
            common::example(
                ui,
                "Custom ItemInfo glyphs.",
                common::demo(
                    ui,
                    ui.rating().value(s.glyph).clear(true).glyph("\u{EB52}").unsetglyph("\u{EB51}").on_rating(Msg::Glyph),
                    &rated(s.glyph),
                ),
            ),
        ))
        .into()
}
