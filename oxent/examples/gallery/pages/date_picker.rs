use crate::common;
use oxent::{El, FlexAlign, FlexWrap, Ui};

pub struct State {
    date: i32,
}

impl Default for State {
    fn default() -> Self {
        State { date: 20261012 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Pick(i32),
    Clear,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Pick(d) => s.date = d,
        Msg::Clear => s.date = 0,
    }
}

fn date_text(date: i32) -> String {
    if date == 0 {
        return "(no date)".to_owned();
    }
    format!("Picked: {:04}-{:02}-{:02}", date / 10000, date / 100 % 100, date % 100)
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "DatePicker",
                "A button that shows the date in the system locale's order. It opens a flyout of looping selectors, and the date is only committed when the check button (or Enter) accepts it.",
            ),
            common::example(
                ui,
                "A DatePicker with nullable SelectedDate. Clear resets it to empty placeholders.",
                common::demo(
                    ui,
                    ui.row().gap(12).items(FlexAlign::End).children((
                        ui.datepicker().header("Pick a date").date(s.date).on_value(Msg::Pick),
                        ui.button("Clear date").on_invoke(Msg::Clear),
                    )),
                    &date_text(s.date),
                ),
            ),
            common::example(
                ui,
                "Column visibility, custom format templates, and CalendarIdentifier.",
                common::plain(
                    ui,
                    ui.row().gap(16).wrap(FlexWrap::Wrap).children((
                        ui.datepicker()
                            .header("Card expiry (Month / Year)")
                            .date(20280901)
                            .dayvisible(false)
                            .monthformat("{month.abbreviated}")
                            .yearformat("{year.full}"),
                        ui.datepicker().header("JapaneseCalendar").date(20260501).calendarid("JapaneseCalendar"),
                    )),
                ),
            ),
            common::example(
                ui,
                "With no date each column shows its name.",
                common::plain(ui, ui.datepicker().header("Birthday")),
            ),
            common::example(
                ui,
                "Years are limited to a range with MinYear and MaxYear.",
                common::plain(ui, ui.datepicker().header("2024 to 2030").date(20270615).minyear(2024).maxyear(2030)),
            ),
            common::example(
                ui,
                "A disabled DatePicker.",
                common::plain(ui, ui.datepicker().header("Disabled").date(20261012).enabled(false)),
            ),
        ))
        .into()
}
