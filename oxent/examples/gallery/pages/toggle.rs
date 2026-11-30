use crate::common;
use oxent::{El, FlexAlign, Ui};

#[derive(Default)]
pub struct State {
    on: bool,
}

#[derive(Clone)]
pub enum Msg {
    Light(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Light(v) => s.on = v,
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
                    ui.row().gap(12).items(FlexAlign::Center).children((
                        ui.toggleswitch().checked(s.on).on_change(Msg::Light),
                        ui.text(if s.on { "On" } else { "Off" }),
                    )),
                    if s.on { "The lights are on." } else { "The lights are off." },
                ),
            ),
        ))
        .into()
}
