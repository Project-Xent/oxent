use crate::common;
use oxent::{El, FlexAlign, Ui};

#[derive(Default)]
pub struct State {
    expanded: bool,
    checked: bool,
}

#[derive(Clone)]
pub enum Msg {
    Expand(bool),
    Check(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Expand(b) => s.expanded = b,
        Msg::Check(b) => s.checked = b,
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
                    ui.checkbox("Even this checkbox from the CheckBox page").checked(s.checked).on_change(Msg::Check),
                )),
            ),
        ))
        .into()
}
