use crate::common;
use oxent::{El, FlexAlign, Ui};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Align {
    #[default]
    Primary,
    Left,
    Center,
    Right,
}

#[derive(Default)]
pub struct State {
    checked: bool,
    last: Align,
}

#[derive(Clone)]
pub enum Msg {
    Toggle(bool),
    Click,
    Menu(Align),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Toggle(v) => s.checked = v,
        Msg::Click => s.last = Align::Primary,
        Msg::Menu(a) => s.last = a,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let last = match s.last {
        Align::Primary => "(primary click)",
        Align::Left => "Align left",
        Align::Center => "Align center",
        Align::Right => "Align right",
    };
    let state = if s.checked { "On" } else { "Off" };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "ToggleSplitButton",
                "The left zone toggles checked state; the chevron opens a menu of secondary actions.",
            ),
            common::example(
                ui,
                "Toggle + menu split button.",
                common::demo(
                    ui,
                    ui.togglesplit("Bold")
                        .icon("Bold")
                        .checked(s.checked)
                        .on_change(Msg::Toggle)
                        .on_invoke(Msg::Click)
                        .menu((
                            ui.menuitem("Align left").on_invoke(Msg::Menu(Align::Left)),
                            ui.menuitem("Align center").on_invoke(Msg::Menu(Align::Center)),
                            ui.menuitem("Align right").on_invoke(Msg::Menu(Align::Right)),
                        )),
                    &format!("{state} — {last}"),
                ),
            ),
        ))
        .into()
}
