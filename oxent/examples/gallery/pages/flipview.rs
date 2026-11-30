use crate::common;
use oxent::{El, FlexAlign, FlexJustify, FontWeight, PipsNavVis, Ui};

const TITLES: [&str; 5] = ["Sunrise", "Forest", "Ocean", "Dunes", "Aurora"];

#[derive(Default)]
pub struct State {
    page: i32,
}

#[derive(Clone)]
pub enum Msg {
    Select(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(i) => s.page = i,
    }
}

fn flip_page<'ui>(ui: &Ui<'ui, Msg>, i: usize) -> El<'ui, Msg> {
    ui.card()
        .items(FlexAlign::Center)
        .justify(FlexJustify::Center)
        .children((
            ui.text(TITLES[i]).fontsize(32).fontweight(FontWeight::SemiBold),
            ui.text(format!("Page {} of 5", i + 1)).fontsize(13),
        ))
        .into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let pages: Vec<El<'ui, Msg>> = (0..5).map(|i| flip_page(ui, i)).collect();
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "FlipView",
                "One page at a time: hover for the nav arrows, use the wheel or arrow keys, or drive it from the PipsPager below — both post the same message.",
            ),
            common::example(
                ui,
                "FlipView + PipsPager sharing one selected index.",
                ui.column().gap(12).items(FlexAlign::Center).children((
                    ui.flip().w(560).h(300).sel(s.page).on_select(Msg::Select).children(pages),
                    ui.pips().nitem(5).sel(s.page).nav(PipsNavVis::OnHover).on_select(Msg::Select),
                )),
            ),
        ))
        .into()
}
