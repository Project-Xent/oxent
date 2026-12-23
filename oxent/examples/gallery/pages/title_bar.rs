use crate::common;
use oxent::{El, FlexAlign, TitleBarSlot, Ui};

#[derive(Default)]
pub struct State {
    back: i32,
    pane: i32,
    slots: bool,
}

#[derive(Clone)]
pub enum Msg {
    Back,
    Pane,
    Slots,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Back => s.back += 1,
        Msg::Pane => s.pane += 1,
        Msg::Slots => s.slots = !s.slots,
    }
}

fn slots_demo<'ui>(ui: &Ui<'ui, Msg>, visible: bool) -> El<'ui, Msg> {
    let bar = ui.titlebar("FluXent Gallery").subtitle("Preview");
    if !visible {
        return bar.into();
    }
    bar.children((
        ui.navslot().key("left-header").titleslot(TitleBarSlot::LeftHeader).child(ui.text("Left header").fontsize(12)),
        ui.navslot()
            .key("content")
            .titleslot(TitleBarSlot::Content)
            .child(ui.button("Remove slots").on_invoke(Msg::Slots)),
        ui.navslot().key("right-header").titleslot(TitleBarSlot::RightHeader).child(ui.text("Right header").fontsize(12)),
    ))
    .into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "TitleBar",
                "A window title-bar band: an app icon, title and subtitle, plus optional back and pane-toggle buttons. Opt into window integration to make the band drag the window.",
            ),
            common::example(
                ui,
                "Icon, title, subtitle, back and pane-toggle buttons.",
                ui.card().gap(0).items(FlexAlign::Stretch).padding(0, 0, 0, 0).child(
                    ui.titlebar("FluXent Gallery")
                        .subtitle("Preview")
                        .icon("Home")
                        .showback(true)
                        .showtoggle(true)
                        .on_invoke(Msg::Back)
                        .on_toggle(|_| Msg::Pane),
                ),
            ),
            common::example(
                ui,
                "Content, left header, and right header",
                ui.column().gap(8).items(FlexAlign::Stretch).children((
                    ui.button("Toggle title bar slots").on_invoke(Msg::Slots),
                    slots_demo(ui, s.slots),
                )),
            ),
            common::example(
                ui,
                "Button events.",
                common::card(
                    ui,
                    ui.text(format!("Back clicks: {}.  Pane-toggle clicks: {}.", s.back, s.pane)).fontsize(13),
                ),
            ),
        ))
        .into()
}
