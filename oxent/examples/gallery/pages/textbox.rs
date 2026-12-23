use crate::common;
use oxent::{El, FlexAlign, Ui};

const READONLY_LOG: &str = "\
Build log (read-only scrollable)
[1/4] Configure llvm-mingw C23 target
[2/4] Compile xent-core DirectWrite backend
[3/4] Verify WinUI TextBox top alignment
[4/4] Package 60fps composition assets
Done: 0 warnings, 0 errors.";

pub struct State {
    name: String,
    password: String,
    notes: String,
    sel_text: String,
    sel_start: i32,
    sel_length: i32,
    pastes: i32,
    sel_push: u32,
}

impl Default for State {
    fn default() -> Self {
        State {
            name: String::new(),
            password: String::new(),
            notes: String::new(),
            sel_text: "Hello Xent TextBox".to_owned(),
            sel_start: 0,
            sel_length: 0,
            pastes: 0,
            sel_push: 0,
        }
    }
}

#[derive(Clone)]
pub enum Msg {
    Name(String),
    Password(String),
    Notes(String),
    SelText(String),
    Selection(i32, i32),
    SelectFive,
    Paste,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Name(t) => s.name = t,
        Msg::Password(t) => s.password = t,
        Msg::Notes(t) => s.notes = t,
        Msg::SelText(t) => s.sel_text = t,
        Msg::Selection(start, length) => {
            s.sel_start = start;
            s.sel_length = length;
        }
        Msg::SelectFive => {
            s.sel_start = 0;
            s.sel_length = 5;
            s.sel_push += 1;
        }
        Msg::Paste => s.pastes += 1,
    }
}

pub fn leave(s: &mut State) {
    s.sel_push = 0;
}

fn selection_box<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let input = ui
        .textbox("Select or paste here")
        .w(340)
        .text(&s.sel_text)
        .selstart(s.sel_start)
        .sellength(s.sel_length)
        .on_change(Msg::SelText)
        .on_selection(|start, length| Msg::Selection(start as i32, length as i32))
        .on_paste(|_| Msg::Paste);
    if s.sel_push == 0 { input.into() } else { input.focus(s.sel_push).into() }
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
            common::example(
                ui,
                "Controlled selection and paste notification.",
                common::demo(
                    ui,
                    ui.column().gap(8).items(FlexAlign::Start).children((
                        selection_box(s, ui),
                        ui.button("Select first 5").on_invoke(Msg::SelectFive),
                    )),
                    &format!("Selection: {}, {} | Pastes: {}", s.sel_start, s.sel_length, s.pastes),
                ),
            ),
        ))
        .into()
}
