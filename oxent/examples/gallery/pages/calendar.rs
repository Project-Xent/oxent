use crate::common;
use oxent::{CalendarDisplayMode, CalendarMode, Density, El, FlexAlign, Ui};

fn ymd(y: i32, m: i32, d: i32) -> i32 {
    y * 10000 + m * 100 + d
}

const MODES: [(CalendarDisplayMode, &str); 3] =
    [(CalendarDisplayMode::Month, "Month"), (CalendarDisplayMode::Year, "Year"), (CalendarDisplayMode::Decade, "Decade")];

const BLACKOUT: [i32; 2] = [20260412, 20260418];
const DENSITIES: [Density; 2] = [
    Density { date: 20260415, colors: &[0x3B82_F6FF, 0x10B9_81FF, 0xF59E_0BFF] },
    Density { date: 20260420, colors: &[0xEF44_44FF, 0x8B5C_F6FF] },
];

pub struct State {
    date: i32,
    multi: Vec<i32>,
    display: CalendarDisplayMode,
    loaded: (i32, i32),
    loaded_off: Vec<i32>,
}

impl Default for State {
    fn default() -> Self {
        State {
            date: 20261014,
            multi: Vec::new(),
            display: CalendarDisplayMode::Month,
            loaded: (0, 0),
            loaded_off: Vec::new(),
        }
    }
}

#[derive(Clone)]
pub enum Msg {
    Select(i32, bool),
    Multi(i32, bool),
    Preset,
    Clear,
    Display(i32),
    Range(i32, i32),
}

fn blackout_for(first: i32, last: i32) -> Vec<i32> {
    let month = |date: i32| date / 10000 * 12 + date / 100 % 100 - 1;
    (month(first)..=month(last)).flat_map(|m| [5, 15, 25].map(|day| ymd(m / 12, m % 12 + 1, day))).collect()
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(date, true) => s.date = date,
        Msg::Select(date, false) => {
            if s.date == date {
                s.date = 0;
            }
        }
        Msg::Multi(date, selected) => {
            s.multi.retain(|d| *d != date);
            if selected {
                s.multi.push(date);
            }
        }
        Msg::Preset => s.multi = vec![20260410, 20260415, 20260422],
        Msg::Clear => s.multi.clear(),
        Msg::Display(mode) => {
            if let Some((mode, _)) = MODES.iter().find(|(m, _)| *m as i32 == mode) {
                s.display = *mode;
            }
        }
        Msg::Range(first, last) => {
            s.loaded = (first, last);
            s.loaded_off = blackout_for(first, last);
        }
    }
}

fn date_text(date: i32) -> String {
    if date == 0 {
        return "Nothing selected".to_owned();
    }
    format!("Selected: {:04}-{:02}-{:02}", date / 10000, date / 100 % 100, date % 100)
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let multi = format!("{} date{} selected", s.multi.len(), if s.multi.len() == 1 { "" } else { "s" });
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
                "SelectionMode Multiple with controlled SelectedDates.",
                common::demo(
                    ui,
                    ui.column().gap(12).children((
                        ui.row().gap(8).children((
                            ui.button("Select 3 dates").on_invoke(Msg::Preset),
                            ui.button("Clear dates").on_invoke(Msg::Clear),
                        )),
                        ui.calendar().mode(CalendarMode::Multiple).selecteddates(&s.multi).on_date(Msg::Multi),
                    )),
                    &multi,
                ),
            ),
            common::example(
                ui,
                "Controlled DisplayMode, 4 weeks in view, group labels, blackout dates, and density bars.",
                common::demo(
                    ui,
                    ui.column().gap(12).children((
                        ui.row()
                            .gap(8)
                            .children(MODES.map(|(mode, name)| ui.button(name).on_invoke(Msg::Display(mode as i32)))),
                        ui.calendar()
                            .date(ymd(2026, 4, 15))
                            .mindate(ymd(2026, 3, 10))
                            .maxdate(ymd(2026, 7, 20))
                            .weeks(4)
                            .grouplabel(true)
                            .dayofweekformat("{dayofweek.abbreviated}")
                            .display(s.display)
                            .blackoutdates(&BLACKOUT)
                            .densities(&DENSITIES)
                            .on_displaychanged(Msg::Display),
                    )),
                    &format!("DisplayMode: {:?}", s.display),
                ),
            ),
            common::example(
                ui,
                "The visible range is announced before it shows; the 5th, 15th and 25th are blacked out for that range only.",
                common::demo(
                    ui,
                    ui.calendar().date(ymd(2026, 4, 10)).blackoutdates(&s.loaded_off).on_visiblerange(Msg::Range),
                    &format!("Loaded: {:08} to {:08}", s.loaded.0, s.loaded.1),
                ),
            ),
            common::example(ui, "A disabled CalendarView.", common::plain(ui, ui.calendar().enabled(false))),
        ))
        .into()
}
