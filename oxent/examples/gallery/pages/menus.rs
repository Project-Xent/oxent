use crate::common;
use oxent::{El, FlexAlign, Ui};

const CHOICES: [&str; 10] = [
    "(nothing yet)", "Send email", "Open calendar", "Print", "File > New", "File > Open...", "File > Exit",
    "Edit > Undo", "Edit > Redo", "Help > About",
];

#[derive(Default)]
pub struct State {
    choice: usize,
    repeats: i32,
}

#[derive(Clone)]
pub enum Msg {
    Menu(usize),
    Repeat,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Menu(i) => s.choice = i,
        Msg::Repeat => s.repeats += 1,
    }
}

fn item<'ui>(ui: &Ui<'ui, Msg>, i: usize, icon: &str) -> El<'ui, Msg> {
    let full = CHOICES[i];
    let label = full.split_once(" > ").map_or(full, |(_, rest)| rest);
    ui.menuitem(label).icon(icon).on_invoke(Msg::Menu(i)).into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let plural = if s.repeats == 1 { "" } else { "s" };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "Menus & links",
                "MenuBar and DropDownButton open flyout menus; RepeatButton fires while held; HyperlinkButton opens a URL.",
            ),
            common::example(
                ui,
                "A MenuBar with File / Edit / Help menus.",
                ui.card().items(FlexAlign::Stretch).child(ui.menubar().children((
                    ui.menufly().text("File").children((item(ui, 4, ""), item(ui, 5, ""), ui.menusep(), item(ui, 6, ""))),
                    ui.menufly().text("Edit").children((item(ui, 7, "Undo"), item(ui, 8, "Redo"))),
                    ui.menufly().text("Help").child(item(ui, 9, "")),
                ))),
            ),
            common::example(
                ui,
                "A DropDownButton with a menu.",
                common::demo(
                    ui,
                    ui.dropdown("Actions").menu((
                        ui.menuitem(CHOICES[1]).icon("Mail").on_invoke(Msg::Menu(1)),
                        ui.menuitem(CHOICES[2]).icon("Forward").on_invoke(Msg::Menu(2)),
                        ui.menusep(),
                        ui.menuitem(CHOICES[3]).icon("Print").on_invoke(Msg::Menu(3)),
                    )),
                    &format!("Last choice: {}", CHOICES[s.choice]),
                ),
            ),
            common::example(
                ui,
                "A RepeatButton keeps firing while pressed.",
                common::demo(
                    ui,
                    ui.repeat("Click and hold").on_invoke(Msg::Repeat),
                    &format!("Fired {} time{plural}", s.repeats),
                ),
            ),
            common::example(
                ui,
                "A HyperlinkButton opens the project page.",
                common::card(ui, ui.link("FluXent on GitHub").url("https://github.com/Project-Xent")),
            ),
        ))
        .into()
}
