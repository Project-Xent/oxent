use crate::common;
use oxent::{A11y, El, FlexAlign, FlexWrap, FlyoutPlacement, FontWeight, Ui};

#[derive(Default)]
pub struct State {
    events: i32,
}

#[derive(Clone)]
pub enum Msg {
    Tip,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Tip => s.events += 1,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "ToolTip", "Give any element a `tip`; it shows after a short hover."),
            common::example(
                ui,
                "A Button with a ToolTip.",
                common::card(
                    ui,
                    ui.row().gap(8).items(FlexAlign::Center).wrap(FlexWrap::Wrap).children((
                        ui.button("Hover me").tip("A simple ToolTip on a Button"),
                        ui.iconbutton().icon("Save").tip("Icon-only buttons especially need one").a11y(A11y::new().name("Save")),
                    )),
                ),
            ),
            common::example(
                ui,
                "ToolTip with custom Placement, Offset, TargetID, and Opened/Closed events.",
                common::demo(
                    ui,
                    ui.row().gap(12).items(FlexAlign::Center).children((
                        ui.button("Hover (points to target)").popup(
                            ui.tooltip()
                                .text("Below the pointer, or below [Anchor] on keyboard focus")
                                .placement(FlyoutPlacement::Bottom)
                                .offsetx(12)
                                .offsety(6)
                                .targetid("tip-anchor")
                                .on_opened(Msg::Tip)
                                .on_closed(Msg::Tip),
                        ),
                        ui.text("[Anchor]").fontweight(FontWeight::SemiBold).a11y(A11y::new().id("tip-anchor")),
                    )),
                    &format!("Opened/Closed events: {}", s.events),
                ),
            ),
        ))
        .into()
}
