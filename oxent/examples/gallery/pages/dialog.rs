use crate::common;
use oxent::{DialogButton, El, FlexAlign, Ui};

const RESULTS: [&str; 3] = ["Cancelled", "Deleted", "Secondary"];

pub struct State {
    open: bool,
    result: i32,
}

impl Default for State {
    fn default() -> Self {
        State { open: false, result: -1 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Open,
    Result(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Open => s.open = true,
        Msg::Result(r) => {
            s.open = false;
            s.result = r;
        }
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let result = usize::try_from(s.result).ok().and_then(|i| RESULTS.get(i)).copied().unwrap_or("(none yet)");
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "ContentDialog", "A modal dialog controlled by the model: open while a flag is true."),
            common::example(
                ui,
                "A dialog with Delete / Cancel buttons. Cancel is the default.",
                common::demo(ui, ui.button("Show dialog").on_invoke(Msg::Open), &format!("Last result: {result}")),
            ),
            ui.dialog("Delete file?")
                .open(s.open)
                .primary("Delete")
                .close("Cancel")
                .default_button(DialogButton::Close)
                .w(400)
                .contenth(56)
                .on_close(Msg::Result)
                .child(ui.text("This file will be permanently removed. This cannot be undone.").fontsize(14)),
        ))
        .into()
}
