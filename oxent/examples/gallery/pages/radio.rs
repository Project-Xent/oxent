use crate::common;
use oxent::{El, FlexAlign, Ui};

const OPTIONS: [&str; 3] = ["Option 1", "Option 2", "Option 3"];

#[derive(Default)]
pub struct State {
    picked: usize,
    groups: [usize; 2],
}

#[derive(Clone)]
pub enum Msg {
    Pick(usize, bool),
    Group(usize, usize, bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Pick(i, true) => s.picked = i,
        Msg::Group(group, i, true) => s.groups[group] = i,
        Msg::Pick(..) | Msg::Group(..) => {}
    }
}

fn grouped<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>, group: usize, i: usize) -> El<'ui, Msg> {
    let name = ["A", "B"][group];
    ui.radio(format!("Group {name} - {}", i + 1))
        .groupname(name)
        .checked(s.groups[group] == i)
        .on_change(move |v| Msg::Group(group, i, v))
        .into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let radios: Vec<El<'ui, Msg>> = OPTIONS
        .iter()
        .enumerate()
        .map(|(i, label)| ui.radio(label).checked(s.picked == i).on_change(move |v| Msg::Pick(i, v)).into())
        .collect();
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "RadioButton",
                "RadioButtons present a set of mutually exclusive options — the model holds the index.",
            ),
            common::example(
                ui,
                "A group of RadioButtons.",
                common::demo(
                    ui,
                    ui.column().gap(8).children(radios),
                    &format!("You selected {}", OPTIONS[s.picked]),
                ),
            ),
            common::example(
                ui,
                "Two groups via GroupName in one panel.",
                common::demo(
                    ui,
                    ui.column().gap(8).children([(0, 0), (0, 1), (1, 0), (1, 1)].map(|(group, i)| grouped(s, ui, group, i))),
                    &format!("A: {}, B: {}", s.groups[0], s.groups[1]),
                ),
            ),
        ))
        .into()
}
