use crate::common;
use oxent::{El, FlexAlign, FontWeight, ListSelMode, Ui};

pub struct State {
    invoked: i32,
}

impl Default for State {
    fn default() -> Self {
        State { invoked: -1 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Invoke(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Invoke(i) => s.invoked = i,
    }
}

fn items_cell<'ui>(ui: &Ui<'ui, Msg>, i: usize) -> El<'ui, Msg> {
    ui.card()
        .p(12)
        .items(FlexAlign::Center)
        .children((ui.text(format!("Item {i}")).fontweight(FontWeight::SemiBold), ui.text("Tap to invoke").fontsize(11)))
        .into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let inv = if s.invoked >= 0 { format!("Invoked: {}", s.invoked) } else { "Tap a cell to invoke.".to_owned() };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "ItemsView",
                "ItemsRepeater + layout + ItemContainer chrome. Here: a wrapping flow of 24 cards.",
            ),
            common::example(
                ui,
                "Flow layout with ItemInvoked (no selection chrome).",
                ui.column().gap(12).items(FlexAlign::Stretch).children((
                    ui.itemsview()
                        .h(360)
                        .itemh(96)
                        .itemw(140)
                        .gap(8)
                        .mode(ListSelMode::None)
                        .invoked(true)
                        .on_invoke(Msg::Invoke)
                        .items(24, items_cell),
                    ui.text(inv).fontsize(13),
                )),
            ),
        ))
        .into()
}
