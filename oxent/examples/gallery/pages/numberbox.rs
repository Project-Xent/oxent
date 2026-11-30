use crate::common;
use oxent::{El, FlexAlign, Ui};

pub struct State {
    quantity: f64,
}

impl Default for State {
    fn default() -> Self {
        State { quantity: 1.0 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Quantity(f64),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Quantity(v) => s.quantity = v,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "NumberBox",
                "Use a NumberBox for numeric input with spin buttons, wheel, and keyboard support.",
            ),
            common::example(
                ui,
                "A NumberBox with spin buttons (0–100).",
                common::demo(
                    ui,
                    ui.number().min(0).max(100).step(1).value(s.quantity).on_change(Msg::Quantity),
                    &format!("Quantity: {:.0}", s.quantity),
                ),
            ),
        ))
        .into()
}
