use crate::common;
use oxent::{El, FlexAlign, StackDirection, Ui};

pub struct State {
    v: f64,
    h: f64,
}

impl Default for State {
    fn default() -> Self {
        State { v: 200.0, h: 0.0 }
    }
}

#[derive(Clone)]
pub enum Msg {
    V(f64),
    H(f64),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::V(x) => s.v = x,
        Msg::H(x) => s.h = x,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "ScrollBar",
                "A ScrollBar reports where the user asked to scroll to; it moves nothing on its own. ViewportSize is in the same units as the range and decides how much of the track the thumb covers.",
            ),
            common::example(
                ui,
                "A vertical ScrollBar over a range of 1000 with a viewport of 200.",
                common::demo(
                    ui,
                    ui.scrollbar().h(200).max(1000).value(s.v).viewport(200).on_change(Msg::V),
                    &format!("{:.0}", s.v),
                ),
            ),
            common::example(
                ui,
                "A horizontal ScrollBar. Page steps come from LargeChange, the line buttons from SmallChange.",
                common::demo(
                    ui,
                    ui.scrollbar()
                        .w(300)
                        .dir(StackDirection::Row)
                        .max(500)
                        .value(s.h)
                        .viewport(100)
                        .smallchange(5)
                        .largechange(100)
                        .on_change(Msg::H),
                    &format!("{:.0}", s.h),
                ),
            ),
            common::example(
                ui,
                "A disabled ScrollBar.",
                common::plain(ui, ui.scrollbar().h(200).max(1000).value(300).viewport(200).enabled(false)),
            ),
        ))
        .into()
}
