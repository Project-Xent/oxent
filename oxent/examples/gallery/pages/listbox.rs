use crate::common;
use oxent::{El, FlexAlign, FlexWrap, Ui};

const FONTS: [&str; 10] =
    ["Arial", "Calibri", "Cambria", "Consolas", "Courier New", "Georgia", "Segoe UI", "Tahoma", "Times New Roman", "Verdana"];

pub struct State {
    sel: i32,
}

impl Default for State {
    fn default() -> Self {
        State { sel: -1 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Select(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(i) => s.sel = i,
    }
}

fn listbox_row<'ui>(ui: &Ui<'ui, Msg>, i: usize) -> El<'ui, Msg> {
    ui.text(FONTS[i]).into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let status = usize::try_from(s.sel).ok().map_or("Pick a font.".to_owned(), |i| format!("Font: {}", FONTS[i]));
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "ListBox", "The bordered list surface with accent-filled selection."),
            common::example(
                ui,
                "Selection fills the row with the accent at WinUI's 0.6/0.8/0.9 opacities.",
                ui.row().gap(16).wrap(FlexWrap::Wrap).children((
                    ui.listbox().w(260).h(320).itemh(40).sel(s.sel).on_select(Msg::Select).items(FONTS.len(), listbox_row),
                    ui.text(status).fontsize(13),
                )),
            ),
        ))
        .into()
}
