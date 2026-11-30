use crate::common;
use oxent::{El, FlexAlign, Ui};

const CHECKED: i32 = 1;
const INDETERMINATE: i32 = 2;

pub struct State {
    two: bool,
    three: i32,
    enabled: bool,
}

impl Default for State {
    fn default() -> Self {
        State { two: false, three: INDETERMINATE, enabled: false }
    }
}

#[derive(Clone)]
pub enum Msg {
    Two(bool),
    Three(i32),
    Enabled(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Two(v) => s.two = v,
        Msg::Three(v) => s.three = v,
        Msg::Enabled(v) => s.enabled = v,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let three = match s.three {
        CHECKED => "Checked",
        INDETERMINATE => "Indeterminate",
        _ => "Unchecked",
    };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "CheckBox", "CheckBox controls let the user select a combination of binary options."),
            common::example(
                ui,
                "A 2-state CheckBox.",
                common::demo(
                    ui,
                    ui.checkbox("Two-state CheckBox").checked(s.two).on_change(Msg::Two),
                    if s.two { "Checked" } else { "Unchecked" },
                ),
            ),
            common::example(
                ui,
                "A 3-state CheckBox: a click cycles unchecked, checked, indeterminate.",
                common::demo(
                    ui,
                    ui.checkbox("Three-state CheckBox")
                        .checked(s.three == CHECKED)
                        .indeterminate(s.three == INDETERMINATE)
                        .threestate(true)
                        .on_state(Msg::Three),
                    three,
                ),
            ),
            common::example(
                ui,
                "CheckBoxes can be disabled.",
                common::card(
                    ui,
                    (
                        ui.checkbox("Enabled option").checked(s.enabled).on_change(Msg::Enabled),
                        ui.checkbox("Disabled option").enabled(false),
                        ui.checkbox("Disabled and checked").checked(true).enabled(false),
                    ),
                ),
            ),
        ))
        .into()
}
