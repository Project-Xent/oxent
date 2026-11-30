use crate::common;
use oxent::{El, FlexAlign, Ui};

const CRUMBS: [&str; 4] = ["Home", "Documents", "Projects", "FluXent"];

pub struct State {
    clicked: i32,
}

impl Default for State {
    fn default() -> Self {
        State { clicked: -1 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Click(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Click(i) => s.clicked = i,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let folders: Vec<String> = (1..=150).map(|i| format!("Folder {i}")).collect();
    let status = if s.clicked >= 0 {
        format!("Last clicked segment: {}", s.clicked + 1)
    } else {
        "Click a crumb to navigate.".to_owned()
    };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "BreadcrumbBar",
                "Shows the path to the current location. Every crumb posts ItemClicked.",
            ),
            common::example(
                ui,
                "A four-segment breadcrumb.",
                common::plain(ui, ui.breadcrumb().items(CRUMBS).on_click(Msg::Click)),
            ),
            common::example(
                ui,
                "A path with 150 segments. Open the ellipsis to scroll through the hidden folders.",
                common::plain(ui, ui.breadcrumb().w(300).items(&folders).on_click(Msg::Click)),
            ),
            ui.text(status).fontsize(13),
        ))
        .into()
}
