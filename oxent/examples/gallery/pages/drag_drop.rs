use crate::common;
use oxent::{DropOperation, El, FlexAlign, Ui};

const LINES: [&str; 4] = [
    "Last drag was cancelled.",
    "Last drag was copied.",
    "Last drag was moved.",
    "Last drag was linked.",
];

pub struct State {
    hover: bool,
    files: bool,
    dropped: String,
    has_drop: bool,
    done: i32,
}

impl Default for State {
    fn default() -> Self {
        State { hover: false, files: false, dropped: String::new(), has_drop: false, done: -1 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Hover(bool),
    Files(String),
    Text(String),
    Done(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Hover(v) => s.hover = v,
        Msg::Files(t) => {
            s.dropped = t;
            s.has_drop = true;
            s.files = true;
        }
        Msg::Text(t) => {
            s.dropped = t;
            s.has_drop = true;
            s.files = false;
        }
        Msg::Done(d) => s.done = d,
    }
}

fn completed(s: &State) -> &'static str {
    match usize::try_from(s.done).ok().and_then(|i| LINES.get(i)) {
        Some(line) => line,
        None => "Drag a card into Explorer, another app, or the target above.",
    }
}

fn source<'ui>(ui: &Ui<'ui, Msg>, label: &str, text: &str, files: &str) -> El<'ui, Msg> {
    ui.column()
        .dragtext(text)
        .dragfiles(files)
        .on_dragcompleted(Msg::Done)
        .child(common::card(ui, ui.text(label).fontsize(14)))
        .into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let prompt = if s.hover { "Release to drop." } else { "Drag files from Explorer or text from another app onto this card." };
    let result = if s.has_drop { s.dropped.as_str() } else { "Nothing dropped yet." };
    let exe = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let target = ui
        .column()
        .drop(DropOperation::Copy)
        .on_draghover(Msg::Hover)
        .on_dropfiles(Msg::Files)
        .on_droptext(Msg::Text)
        .child(ui.card().gap(12).items(FlexAlign::Stretch).children((
            ui.text(prompt).fontsize(14).fontweight(oxent::FontWeight::SemiBold),
            ui.text(if s.files { "Files:" } else { "Text:" }).fontsize(12),
            ui.text(result).fontsize(14),
        )));
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "Drag and drop",
                "OLE drag and drop: drop targets, drag sources, and the system drag image.",
            ),
            common::example(ui, "A drop target that copies files or text.", target),
            common::example(
                ui,
                "Drag sources. The file card offers this gallery's executable.",
                ui.column().gap(12).items(FlexAlign::Start).children((
                    ui.row().gap(12).children((
                        source(ui, "Drag this text", "Hello from Xent", ""),
                        source(ui, "Drag this program file", "", &exe),
                    )),
                    ui.text(completed(s)).fontsize(14),
                )),
            ),
        ))
        .into()
}
