use crate::common;
use oxent::{AppBarMode, El, FlexAlign, LabelPosition, Ui};

const COMMANDS: [&str; 10] = ["Add", "Edit", "Share", "Save", "Delete", "Copy", "Cut", "Paste", "Settings", "Print"];

pub struct State {
    last: i32,
    open: bool,
    fav: bool,
    bold: bool,
}

impl Default for State {
    fn default() -> Self {
        State { last: -1, open: false, fav: false, bold: false }
    }
}

#[derive(Clone)]
pub enum Msg {
    Action(i32),
    Open(bool),
    Fav(bool),
    Bold(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Action(i) => s.last = i,
        Msg::Open(v) => s.open = v,
        Msg::Fav(v) => s.fav = v,
        Msg::Bold(v) => s.bold = v,
    }
}

fn command<'ui>(ui: &Ui<'ui, Msg>, i: usize, secondary: bool, accel: &str) -> El<'ui, Msg> {
    let button = ui.appbarbutton(COMMANDS[i]).icon(COMMANDS[i]).secondary(secondary).on_invoke(Msg::Action(i as i32));
    if accel.is_empty() { button.into() } else { button.accel(accel).into() }
}

fn bar_card<'ui>(ui: &Ui<'ui, Msg>, bar: impl Into<El<'ui, Msg>>, status: &str) -> El<'ui, Msg> {
    ui.card().gap(12).items(FlexAlign::Stretch).children((ui.text(status).fontsize(14), bar.into())).into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let last = usize::try_from(s.last).ok().map_or("Click a command.".to_owned(), |i| format!("You clicked: {}", COMMANDS[i]));
    let labeled = ui.commandbar().open(s.open).on_open(Msg::Open).children((
        command(ui, 0, false, ""),
        command(ui, 1, false, ""),
        command(ui, 2, false, ""),
        ui.appbarsep(),
        ui.appbartoggle("Favorite").icon("Favorite").checked(s.fav).on_change(Msg::Fav),
        command(ui, 8, true, "Ctrl+I"),
        command(ui, 9, true, "Ctrl+P"),
    ));
    let dynamic = ui.commandbar().labels(LabelPosition::Right).dynamic(true).children((
        command(ui, 0, false, ""),
        command(ui, 1, false, ""),
        command(ui, 2, false, ""),
        command(ui, 3, false, ""),
        ui.appbarsep(),
        command(ui, 4, false, ""),
        command(ui, 5, false, ""),
        command(ui, 6, false, ""),
        command(ui, 7, false, ""),
        ui.appbartoggle("Bold").icon("Font").checked(s.bold).secondary(true).on_change(Msg::Bold),
        command(ui, 8, true, "Ctrl+I"),
    ));
    let minimal = ui.commandbar().mode(AppBarMode::Minimal).children((
        command(ui, 0, false, ""),
        command(ui, 1, false, ""),
        command(ui, 9, true, "Ctrl+P"),
    ));
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "CommandBar", "A toolbar for primary commands, with secondary commands in an overflow menu."),
            common::example(
                ui,
                "Labels show when the bar is open; secondary commands go to the overflow menu.",
                bar_card(ui, labeled, &last),
            ),
            common::example(
                ui,
                "Labels on the right with dynamic overflow. Narrow the window to move commands into the menu.",
                bar_card(ui, dynamic, &last),
            ),
            common::example(ui, "Minimal closed display mode.", bar_card(ui, minimal, &last)),
        ))
        .into()
}
