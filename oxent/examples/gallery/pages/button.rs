use crate::common;
use oxent::{A11y, ButtonStyle, ClickMode, El, FlexAlign, FlexWrap, Ui};

#[derive(Default)]
pub struct State {
    clicks: i32,
    presses: i32,
    hovers: i32,
    disabled: bool,
}

#[derive(Clone)]
pub enum Msg {
    Click,
    Press,
    Hover,
    Disable(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Click => s.clicks += 1,
        Msg::Press => s.presses += 1,
        Msg::Hover => s.hovers += 1,
        Msg::Disable(v) => s.disabled = v,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let plural = if s.clicks == 1 { "" } else { "s" };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "Button",
                "The Button control provides a Click event to respond to user input. It posts a message; nothing calls back into your code.",
            ),
            common::example(
                ui,
                "A simple Button with text content.",
                common::demo(
                    ui,
                    (
                        ui.button("Standard button").on_invoke(Msg::Click).enabled(!s.disabled),
                        ui.checkbox("Disable button").checked(s.disabled).on_change(Msg::Disable),
                    ),
                    &format!("Clicked {} time{plural}", s.clicks),
                ),
            ),
            common::example(
                ui,
                "Built-in styles applied to Button.",
                common::card(
                    ui,
                    ui.row().gap(8).items(FlexAlign::Center).wrap(FlexWrap::Wrap).children((
                        ui.button("Accent style button").style(ButtonStyle::Accent),
                        ui.button("Standard style button"),
                        ui.button("Subtle style button").style(ButtonStyle::Subtle),
                        ui.button("Text style button").style(ButtonStyle::Text),
                    )),
                ),
            ),
            common::example(
                ui,
                "A Button with graphical content.",
                common::card(
                    ui,
                    ui.row().gap(8).items(FlexAlign::Center).wrap(FlexWrap::Wrap).children((
                        ui.button("Save").icon("Save"),
                        ui.button("Share").icon("Share"),
                        ui.iconbutton().icon("Mail").a11y(A11y::new().name("Mail")),
                    )),
                ),
            ),
            common::example(
                ui,
                "ClickMode Press / Hover.",
                common::demo(ui, (
                    ui.button("Press mode").clickmode(ClickMode::Press).on_invoke(Msg::Press),
                    ui.button("Hover mode").clickmode(ClickMode::Hover).on_invoke(Msg::Hover),
                ), &format!("Press: {} | Hover: {}", s.presses, s.hovers)),
            ),
        ))
        .into()
}
