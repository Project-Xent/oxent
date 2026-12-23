use crate::common;
use oxent::{DialogButton, El, FlexAlign, Ui};

const RESULTS: [&str; 3] = ["Cancelled", "Deleted", "Archived"];

pub struct State {
    open: bool,
    result: i32,
    primary: bool,
    full: bool,
    lock: bool,
    closings: i32,
}

impl Default for State {
    fn default() -> Self {
        State { open: false, result: -1, primary: true, full: false, lock: false, closings: 0 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Open,
    Result(i32),
    Primary(bool),
    Full(bool),
    Lock(bool),
    Closing,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Open => s.open = true,
        Msg::Result(r) => {
            s.open = false;
            s.result = r;
        }
        Msg::Primary(v) => s.primary = v,
        Msg::Full(v) => s.full = v,
        Msg::Lock(v) => s.lock = v,
        Msg::Closing => s.closings += 1,
    }
}

fn lock_box<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.checkbox("Cancel Closing event").checked(s.lock).on_change(Msg::Lock).into()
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
                "A dialog with Delete / Cancel buttons, enabled toggles, FullSizeDesired, and cancellable Closing.",
                common::demo(
                    ui,
                    ui.column().gap(8).children((
                        ui.button("Show dialog").on_invoke(Msg::Open),
                        ui.checkbox("IsPrimaryButtonEnabled").checked(s.primary).on_change(Msg::Primary),
                        ui.checkbox("FullSizeDesired").checked(s.full).on_change(Msg::Full),
                        lock_box(s, ui),
                    )),
                    &format!("Last result: {result} | Closing events: {}", s.closings),
                ),
            ),
            ui.dialog("Delete file?")
                .open(s.open)
                .primary("Delete")
                .secondary("Archive")
                .close("Cancel")
                .default_button(DialogButton::Close)
                .primary_enabled(s.primary)
                .full_size(s.full)
                .closable(!s.lock)
                .on_closing(Msg::Closing)
                .on_close(Msg::Result)
                .children((
                    ui.text("This file will be permanently removed. This cannot be undone.").fontsize(14),
                    lock_box(s, ui),
                )),
        ))
        .into()
}
