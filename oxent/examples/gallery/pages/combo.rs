use crate::common;
use oxent::{El, FlexAlign, Ui};

const COLORS: [&str; 4] = ["Blue", "Green", "Red", "Yellow"];
const FONTS: [&str; 28] = [
    "Arial", "Bahnschrift", "Cambria", "Candara", "Comic Sans MS", "Consolas", "Constantia", "Corbel",
    "Courier New", "Ebrima", "Gabriola", "Gadugi", "Georgia", "Impact", "Lucida Console", "MS Gothic",
    "MV Boli", "Marlett", "Segoe Print", "Segoe Script", "Segoe UI", "SimSun", "Sylfaen", "Symbol",
    "Tahoma", "Times New Roman", "Trebuchet MS", "Verdana",
];

pub struct State {
    color: i32,
    font: i32,
    edit: i32,
    submitted: String,
}

impl Default for State {
    fn default() -> Self {
        State { color: -1, font: -1, edit: -1, submitted: String::new() }
    }
}

#[derive(Clone)]
pub enum Msg {
    Color(i32),
    Font(i32),
    Edit(i32),
    Submit(String),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Color(i) => s.color = i,
        Msg::Font(i) => s.font = i,
        Msg::Edit(i) => s.edit = i,
        Msg::Submit(t) => s.submitted = t,
    }
}

fn picked(items: &[&str], i: i32) -> String {
    if i >= 0 { format!("Selected: {}", items[i as usize]) } else { "Nothing selected yet".to_owned() }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let edit_out = if s.edit >= 0 {
        picked(&COLORS, s.edit)
    } else if !s.submitted.is_empty() {
        format!("Submitted: {}", s.submitted)
    } else {
        "Nothing submitted yet".to_owned()
    };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "ComboBox", "Use a ComboBox to let the user pick one item from a drop-down list."),
            common::example(
                ui,
                "A ComboBox with items defined inline.",
                common::demo(
                    ui,
                    ui.combo("Pick a color").items(COLORS).sel(s.color).on_select(Msg::Color),
                    &picked(&COLORS, s.color),
                ),
            ),
            common::example(
                ui,
                "A ComboBox with a long scrolling list.",
                common::demo(
                    ui,
                    ui.combo("Pick a font").items(FONTS).sel(s.font).on_select(Msg::Font),
                    &picked(&FONTS, s.font),
                ),
            ),
            common::example(
                ui,
                "An editable ComboBox: type to highlight a match, press Enter to submit any text.",
                common::demo(
                    ui,
                    ui.combo("Type or pick a color")
                        .items(COLORS)
                        .sel(s.edit)
                        .editable(true)
                        .on_select(Msg::Edit)
                        .on_submit(Msg::Submit),
                    &edit_out,
                ),
            ),
        ))
        .into()
}
