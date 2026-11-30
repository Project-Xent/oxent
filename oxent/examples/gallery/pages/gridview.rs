use crate::common;
use oxent::{El, FlexAlign, FlexJustify, FontWeight, Ui};

const GRID_GROUPS: [i32; 10] = [7, 12, 3, 18, 5, 9, 14, 2, 11, 6];

pub struct State {
    sel: i32,
}

impl Default for State {
    fn default() -> Self {
        State { sel: -1 }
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

fn grid_cell<'ui>(ui: &Ui<'ui, Msg>, i: usize) -> El<'ui, Msg> {
    ui.column()
        .items(FlexAlign::Center)
        .justify(FlexJustify::Center)
        .children((
            ui.text(i.to_string()).fontsize(20).fontweight(FontWeight::SemiBold),
            ui.text(format!("Item {i}")).fontsize(11),
        ))
        .into()
}

fn grid_header<'ui>(ui: &Ui<'ui, Msg>, group: usize) -> El<'ui, Msg> {
    ui.text(format!("Group {}", group + 1)).into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let status =
        if s.sel >= 0 { format!("Selected cell: {}", s.sel) } else { "Nothing selected yet.".to_owned() };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "GridView",
                "The same virtualized items host wrapping cells across auto-fit columns. Arrow keys navigate in 2D; the selection ring is the WinUI accent border.",
            ),
            common::example(
                ui,
                "10,000 uniform cells; columns follow the width.",
                ui.column().gap(12).items(FlexAlign::Stretch).children((
                    ui.gridview()
                        .h(420)
                        .itemh(104)
                        .itemw(152)
                        .sel(s.sel)
                        .on_select(Msg::Select)
                        .items(10_000, grid_cell),
                    ui.text(status).fontsize(13),
                )),
            ),
            common::example(
                ui,
                "Grouped: each group starts a new row under its header; headers stick while the group is in view.",
                ui.gridview()
                    .h(420)
                    .itemh(104)
                    .itemw(152)
                    .sel(-1)
                    .groups(&GRID_GROUPS, grid_header)
                    .items(0, grid_cell),
            ),
        ))
        .into()
}
