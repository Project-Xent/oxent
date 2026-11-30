use crate::common;
use oxent::{El, FlexAlign, Ui};

const ITEMS: [(Option<&str>, &str, bool); 4] = [
    (Some("List"), "All", false),
    (Some("MusicNote"), "Music", false),
    (Some("Video"), "Video", false),
    (Some("Pictures"), "Photos", false),
];

#[derive(Default)]
pub struct State {
    sel: i32,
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

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let status = usize::try_from(s.sel)
        .ok()
        .and_then(|i| ITEMS.get(i))
        .map_or("No filter selected.".to_owned(), |item| format!("Filter: {}", item.1));
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "SelectorBar", "A horizontal strip of pill toggles — one selected item at a time."),
            common::example(
                ui,
                "Icon+text selector items.",
                common::demo(ui, ui.selector().items(&ITEMS).sel(s.sel).on_select(Msg::Select), &status),
            ),
        ))
        .into()
}
