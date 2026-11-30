use crate::common;
use oxent::{El, FlexAlign, Ui};

#[derive(Default)]
pub struct State {
    name: String,
    password: String,
}

#[derive(Clone)]
pub enum Msg {
    Name(String),
    Password(String),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Name(t) => s.name = t,
        Msg::Password(t) => s.password = t,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let chars = s.password.chars().count();
    let hello = if s.name.is_empty() { "Waiting for input…".to_owned() } else { format!("Hello, {}!", s.name) };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "TextBox",
                "A TextBox posts its content on every edit; the model decides what to keep.",
            ),
            common::example(
                ui,
                "A simple TextBox.",
                common::demo(
                    ui,
                    ui.textbox("Enter your name").w(300).text(&s.name).on_change(Msg::Name),
                    &hello,
                ),
            ),
            common::example(
                ui,
                "A PasswordBox hides what you type.",
                common::demo(
                    ui,
                    ui.password("Enter a password").w(300).text(&s.password).on_change(Msg::Password),
                    &format!("{chars} character{}", if chars == 1 { "" } else { "s" }),
                ),
            ),
        ))
        .into()
}
