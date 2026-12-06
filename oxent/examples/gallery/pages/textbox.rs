use crate::common;
use oxent::{El, FlexAlign, Ui};

const READONLY_LOG: &str = "\
Build log (read-only scrollable)
[1/4] Configure llvm-mingw C23 target
[2/4] Compile xent-core DirectWrite backend
[3/4] Verify WinUI TextBox top alignment
[4/4] Package 60fps composition assets
Done: 0 warnings, 0 errors.";

#[derive(Default)]
pub struct State {
    name: String,
    password: String,
    notes: String,
}

#[derive(Clone)]
pub enum Msg {
    Name(String),
    Password(String),
    Notes(String),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Name(t) => s.name = t,
        Msg::Password(t) => s.password = t,
        Msg::Notes(t) => s.notes = t,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let chars = s.password.chars().count();
    let note_chars = s.notes.chars().count();
    let note_lines = if s.notes.is_empty() { 0 } else { 1 + s.notes.bytes().filter(|&b| b == b'\n').count() };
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
            common::example(
                ui,
                "A multiline TextBox.",
                common::demo(
                    ui,
                    ui.textbox("Enter notes (Enter inserts a newline)")
                        .w(380)
                        .h(120)
                        .text(&s.notes)
                        .multiline(true)
                        .on_change(Msg::Notes),
                    &format!(
                        "{note_chars} character{}, {note_lines} line{}",
                        if note_chars == 1 { "" } else { "s" },
                        if note_lines == 1 { "" } else { "s" },
                    ),
                ),
            ),
            common::example(
                ui,
                "A read-only multiline TextBox.",
                common::demo(
                    ui,
                    ui.textbox("").w(380).h(96).text(READONLY_LOG).multiline(true).readonly(true),
                    "Scrollable read-only log",
                ),
            ),
        ))
        .into()
}
