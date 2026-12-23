use crate::common;
use oxent::{El, FlexAlign, PagerButtonVis, PagerDisplayMode, Ui};

#[derive(Default)]
pub struct State {
    page: i32,
    number: i32,
    combo: i32,
}

#[derive(Clone)]
pub enum Msg {
    Select(i32),
    Number(i32),
    Combo(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(i) => s.page = i,
        Msg::Number(i) => s.number = i,
        Msg::Combo(i) => s.combo = i,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "PagerControl",
                "A numeric/arrow pager (distinct from the dot PipsPager): First/Previous/Next/Last buttons around a number panel with ellipses, a NumberBox, or a ComboBox.",
            ),
            common::example(
                ui,
                "Number panel (32 pages) with First/Last buttons.",
                ui.card().gap(12).items(FlexAlign::Start).children((
                    ui.pager()
                        .nitem(32)
                        .sel(s.page)
                        .display(PagerDisplayMode::ButtonPanel)
                        .first(PagerButtonVis::Visible)
                        .last(PagerButtonVis::Visible)
                        .on_select(Msg::Select),
                    ui.text(format!("Page {} of 32", s.page + 1)).fontsize(13),
                )),
            ),
            common::example(
                ui,
                "NumberBox display.",
                ui.pager().nitem(32).sel(s.number).display(PagerDisplayMode::NumberBox).on_select(Msg::Number),
            ),
            common::example(
                ui,
                "ComboBox display.",
                ui.pager().nitem(32).sel(s.combo).display(PagerDisplayMode::ComboBox).on_select(Msg::Combo),
            ),
        ))
        .into()
}
