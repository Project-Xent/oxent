use crate::common;
use oxent::{CalendarMode, El, FlexAlign, Ui};

fn ymd(y: i32, m: i32, d: i32) -> i32 {
    y * 10000 + m * 100 + d
}

pub struct State {
    date: i32,
    multi_count: i32,
}

impl Default for State {
    fn default() -> Self {
        State { date: 20261014, multi_count: 0 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Select(i32, bool),
    Multi(i32, bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(date, true) => s.date = date,
        Msg::Select(date, false) => {
            if s.date == date {
                s.date = 0;
            }
        }
        Msg::Multi(_, selected) => s.multi_count = (s.multi_count + if selected { 1 } else { -1 }).max(0),
    }
}

fn date_text(date: i32) -> String {
    if date == 0 {
        return "Nothing selected".to_owned();
    }
    format!("Selected: {:04}-{:02}-{:02}", date / 10000, date / 100 % 100, date % 100)
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let multi = format!("{} date{} selected", s.multi_count, if s.multi_count == 1 { "" } else { "s" });
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "CalendarView",
                "A month grid that scrolls through MinDate..MaxDate. The header button zooms out to the year and decade views, the arrows page by month, year or decade, and Ctrl+Up / Ctrl+Down switch views from the keyboard.",
            ),
            common::example(
                ui,
                "A CalendarView with single selection (the default).",
                common::demo(
                    ui,
                    ui.calendar().date(s.date).mode(CalendarMode::Single).on_date(Msg::Select),
                    &date_text(s.date),
                ),
            ),
            common::example(
                ui,
                "SelectionMode Multiple: each click toggles a date.",
                common::demo(ui, ui.calendar().mode(CalendarMode::Multiple).on_date(Msg::Multi), &multi),
            ),
            common::example(
                ui,
                "MinDate and MaxDate limit the range; the arrows disable at the ends.",
                common::plain(
                    ui,
                    ui.calendar().date(ymd(2026, 4, 15)).mindate(ymd(2026, 3, 10)).maxdate(ymd(2026, 7, 20)),
                ),
            ),
            common::example(ui, "A disabled CalendarView.", common::plain(ui, ui.calendar().enabled(false))),
        ))
        .into()
}
