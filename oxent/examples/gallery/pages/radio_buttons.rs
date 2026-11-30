use crate::common;
use oxent::{El, FlexAlign, Ui};

const ITEMS: [&str; 3] = ["Option A", "Option B", "Option C"];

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
    let status = usize::try_from(s.sel).ok().and_then(|i| ITEMS.get(i)).copied().unwrap_or("Nothing selected");
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "RadioButtons",
                "A grouped set of mutually exclusive radio options — one control, one selection index.",
            ),
            common::example(
                ui,
                "A RadioButtons group with a header.",
                common::demo(
                    ui,
                    ui.radiogroup().sel(s.sel).on_select(Msg::Select).header("Background").items(ITEMS),
                    &format!("Selected: {status}"),
                ),
            ),
        ))
        .into()
}
