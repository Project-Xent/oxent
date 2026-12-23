use crate::common;
use oxent::{El, FlexAlign, Ui};

#[derive(Default)]
pub struct State {
    on: bool,
    working: bool,
}

#[derive(Clone)]
pub enum Msg {
    Light(bool),
    Work(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Light(v) => s.on = v,
        Msg::Work(v) => s.working = v,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "ToggleSwitch",
                "Use a ToggleSwitch for binary on/off settings that take effect immediately.",
            ),
            common::example(
                ui,
                "A simple ToggleSwitch.",
                common::demo(
                    ui,
                    ui.toggleswitch().checked(s.on).on_change(Msg::Light),
                    if s.on { "The lights are on." } else { "The lights are off." },
                ),
            ),
            common::example(
                ui,
                "A ToggleSwitch with custom Header, OnContent, and OffContent.",
                common::demo(
                    ui,
                    ui.toggleswitch()
                        .checked(s.working)
                        .header("Toggle work")
                        .oncontent("Working")
                        .offcontent("Do work")
                        .on_change(Msg::Work),
                    if s.working { "Working" } else { "Do work" },
                ),
            ),
        ))
        .into()
}
