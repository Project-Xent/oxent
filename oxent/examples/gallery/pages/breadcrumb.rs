use crate::common;
use oxent::{El, FlexAlign, Ui};

const CRUMBS: [&str; 4] = ["Home", "Documents", "Projects", "FluXent"];

pub struct State {
    clicked: i32,
    deep: i32,
}

impl Default for State {
    fn default() -> Self {
        State { clicked: -1, deep: -1 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Click(i32),
    Deep(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Click(i) => s.clicked = i,
        Msg::Deep(i) => s.deep = i,
    }
}

fn crumb_text(items: &[impl AsRef<str>], clicked: i32) -> String {
    match usize::try_from(clicked) {
        Ok(i) => format!("Clicked: {}", items[i].as_ref()),
        Err(_) => "Click a crumb to navigate.".to_owned(),
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let folders: Vec<String> = (1..=150).map(|i| format!("Folder {i}")).collect();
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
                common::demo(ui, ui.breadcrumb().items(CRUMBS).on_click(Msg::Click), &crumb_text(&CRUMBS, s.clicked)),
            ),
            common::example(
                ui,
                "A path with 150 segments. Open the ellipsis to scroll through the hidden folders.",
                common::demo(
                    ui,
                    ui.breadcrumb().w(300).items(&folders).on_click(Msg::Deep),
                    &crumb_text(&folders, s.deep),
                ),
            ),
        ))
        .into()
}
