use crate::common;
use oxent::{El, FlexAlign, Ui};

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
    "December",
];
const SPEEDS: [&str; 5] = ["Slowest", "Slow", "Normal", "Fast", "Fastest"];

pub struct State {
    sel: i32,
}

impl Default for State {
    fn default() -> Self {
        State { sel: 3 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Select(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(i) => s.sel = i,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "LoopingSelector",
                "A LoopingSelector is the wheel the date and time pickers spin. It snaps to whole items, so whichever item comes to rest in the middle is the selection.",
            ),
            common::example(
                ui,
                "A looping wheel. Spinning past either end carries on from the other.",
                common::demo(
                    ui,
                    ui.looping().w(140).h(200).items(MONTHS).sel(s.sel).wrap(true).on_select(Msg::Select),
                    MONTHS[s.sel.rem_euclid(MONTHS.len() as i32) as usize],
                ),
            ),
            common::example(
                ui,
                "Without looping the wheel stops at the first and last item.",
                common::plain(ui, ui.looping().w(140).h(200).items(SPEEDS).sel(2)),
            ),
            common::example(
                ui,
                "A disabled LoopingSelector.",
                common::plain(ui, ui.looping().w(140).h(200).items(MONTHS).sel(0).wrap(true).enabled(false)),
            ),
        ))
        .into()
}
