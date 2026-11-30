use crate::common;
use oxent::{El, FlexAlign, Ui};

#[derive(Default)]
pub struct State {
    busy: bool,
    count: i32,
}

#[derive(Clone)]
pub enum Msg {
    Refresh,
    Done,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Refresh => {
            s.busy = true;
            s.count += 1;
        }
        Msg::Done => s.busy = false,
    }
}

fn refresh_row<'ui>(ui: &Ui<'ui, Msg>, i: usize) -> El<'ui, Msg> {
    ui.text(format!("Row {i}")).into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let state = if s.busy { "Refreshing…" } else { "Idle" };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "PullToRefresh",
                "A RefreshContainer wrapping scrollable content. Pull from the top edge to refresh.",
            ),
            common::example(
                ui,
                "List inside a top-edge pull container.",
                ui.column().gap(12).items(FlexAlign::Stretch).children((
                    ui.refresh()
                        .h(360)
                        .refreshing(s.busy)
                        .on_refresh(|_| Msg::Refresh)
                        .child(ui.list().grow(1).itemh(40).items(40, refresh_row)),
                    ui.text(format!("Refresh count: {}. {state}", s.count)).fontsize(13),
                    ui.button("End refresh").on_invoke(Msg::Done).enabled(s.busy),
                )),
            ),
        ))
        .into()
}
