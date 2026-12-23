use crate::common;
use oxent::{El, ExpandDirection, FlexAlign, Ui};

#[derive(Default)]
pub struct State {
    expanded: bool,
    checked: bool,
    expanded_up: bool,
    expanding: i32,
    collapsed: i32,
}

#[derive(Clone)]
pub enum Msg {
    Expand(bool),
    Check(bool),
    ExpandUp(bool),
    Expanding,
    Collapsed,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Expand(b) => s.expanded = b,
        Msg::Check(b) => s.checked = b,
        Msg::ExpandUp(b) => s.expanded_up = b,
        Msg::Expanding => s.expanding += 1,
        Msg::Collapsed => s.collapsed += 1,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "Expander", "An Expander shows a header and reveals a content region when toggled."),
            common::example(
                ui,
                "An Expander with interactive content.",
                ui.expander("This Expander is bound to the model").expanded(s.expanded).on_toggle(Msg::Expand).children((
                    ui.text("Anything can live in here — it is a normal container."),
                    ui.checkbox("A checkbox inside the Expander").checked(s.checked).on_change(Msg::Check),
                )),
            ),
            common::example(
                ui,
                "ExpandDirectionUp with separate Expanding / Collapsed events.",
                common::demo(
                    ui,
                    ui.expander("Expands upward above the header")
                        .expanded(s.expanded_up)
                        .direction(ExpandDirection::Up)
                        .on_toggle(Msg::ExpandUp)
                        .on_expanding(Msg::Expanding)
                        .on_collapsed(Msg::Collapsed)
                        .child(ui.text("Upward content panel above the header.")),
                    &format!("Expanding: {} | Collapsed: {}", s.expanding, s.collapsed),
                ),
            ),
        ))
        .into()
}
