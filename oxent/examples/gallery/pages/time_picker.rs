use crate::common;
use oxent::{Clock, El, FlexAlign, Ui};

pub struct State {
    t12: i32,
    t24: i32,
}

impl Default for State {
    fn default() -> Self {
        State { t12: 14 * 60 + 30, t24: 9 * 60 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Pick12(i32),
    Pick24(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Pick12(t) => s.t12 = t,
        Msg::Pick24(t) => s.t24 = t,
    }
}

fn time_text(minutes: i32) -> String {
    format!("Picked: {:02}:{:02}", minutes / 60, minutes % 60)
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "TimePicker",
                "Like the DatePicker, a button over a flyout of looping selectors. The clock follows the system unless the control says 12 or 24 hours, and the minutes step by the minute increment.",
            ),
            common::example(
                ui,
                "A 12-hour TimePicker.",
                common::demo(
                    ui,
                    ui.timepicker().header("Alarm").time(s.t12).clock(Clock::H12).on_value(Msg::Pick12),
                    &time_text(s.t12),
                ),
            ),
            common::example(
                ui,
                "A 24-hour clock with a 15 minute increment.",
                common::demo(
                    ui,
                    ui.timepicker().header("Departure").time(s.t24).clock(Clock::H24).step(15).on_value(Msg::Pick24),
                    &time_text(s.t24),
                ),
            ),
            common::example(
                ui,
                "With no time each column shows its name.",
                common::plain(ui, ui.timepicker().header("Reminder")),
            ),
            common::example(
                ui,
                "A disabled TimePicker.",
                common::plain(ui, ui.timepicker().header("Disabled").time(8 * 60).enabled(false)),
            ),
        ))
        .into()
}
