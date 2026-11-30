use crate::common;
use oxent::{A11y, El, FlexAlign, FlexWrap, Ui};

#[derive(Default)]
pub struct State;

#[derive(Clone)]
pub enum Msg {}

pub fn update(_: &mut State, msg: Msg) {
    match msg {}
}

pub fn view<'ui>(_: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "ToolTip", "Give any element a `tip`; it shows after a short hover."),
            common::example(
                ui,
                "A Button with a ToolTip.",
                common::card(
                    ui,
                    ui.row().gap(8).items(FlexAlign::Center).wrap(FlexWrap::Wrap).children((
                        ui.button("Hover me").tip("A simple ToolTip on a Button"),
                        ui.iconbutton().icon("Save").tip("Icon-only buttons especially need one").a11y(A11y::new().name("Save")),
                    )),
                ),
            ),
        ))
        .into()
}
