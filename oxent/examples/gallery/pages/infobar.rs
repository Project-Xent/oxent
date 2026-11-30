use crate::common;
use oxent::{El, FlexAlign, InfoBarSeverity, Ui};

const TITLES: [&str; 4] = ["Informational", "Success", "Warning", "Error"];
const SEVERITIES: [InfoBarSeverity; 4] =
    [InfoBarSeverity::Informational, InfoBarSeverity::Success, InfoBarSeverity::Warning, InfoBarSeverity::Error];

pub struct State {
    open: [bool; 4],
}

impl Default for State {
    fn default() -> Self {
        State { open: [true; 4] }
    }
}

#[derive(Clone)]
pub enum Msg {
    Close(usize),
    Reset,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Close(i) => s.open[i] = false,
        Msg::Reset => s.open = [true; 4],
    }
}

fn bar<'ui>(s: &State, ui: &Ui<'ui, Msg>, i: usize) -> Option<El<'ui, Msg>> {
    s.open[i].then(|| {
        ui.infobar(TITLES[i])
            .key(i)
            .message("Essential app message; closable like the real control.")
            .severity(SEVERITIES[i])
            .closable(true)
            .on_close(move |_| Msg::Close(i))
            .into()
    })
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "InfoBar",
                "Use an InfoBar for essential status messages. Closing one just flips a model flag.",
            ),
            common::example(
                ui,
                "One bar per severity; close them, then restore.",
                ui.column().gap(8).items(FlexAlign::Stretch).children((
                    ui.column()
                        .gap(8)
                        .items(FlexAlign::Stretch)
                        .children((bar(s, ui, 0), bar(s, ui, 1), bar(s, ui, 2), bar(s, ui, 3))),
                    ui.button("Restore all info bars").alignself(FlexAlign::Start).on_invoke(Msg::Reset),
                )),
            ),
        ))
        .into()
}
