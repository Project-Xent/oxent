use crate::common;
use oxent::{A11y, BadgeMode, El, FlexAlign, FlexWrap, Ui};

pub struct State {
    value: i32,
}

impl Default for State {
    fn default() -> Self {
        State { value: 5 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Delta(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Delta(d) => s.value = (s.value + d).max(0),
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "InfoBadge",
                "InfoBadges are non-intrusive notification indicators: dot, number, or icon.",
            ),
            common::example(
                ui,
                "Dot, numeric, and icon badges sharing one counter.",
                common::demo(
                    ui,
                    ui.row().gap(24).items(FlexAlign::Center).wrap(FlexWrap::Wrap).children((
                        ui.badge(),
                        ui.badge().badgemode(BadgeMode::Number).value(s.value),
                        ui.badge().badgemode(BadgeMode::Icon).icon("Mail"),
                        ui.iconbutton().icon("Add").on_invoke(Msg::Delta(1)).a11y(A11y::new().name("Add")),
                        ui.iconbutton().icon("Minus").on_invoke(Msg::Delta(-1)).a11y(A11y::new().name("Minus")),
                    )),
                    &format!("Badge value: {}", s.value),
                ),
            ),
        ))
        .into()
}
