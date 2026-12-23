use crate::common;
use oxent::{El, FlexAlign, Ui};

const CITIES: [&str; 38] = [
    "Amsterdam", "Athens", "Auckland", "Bangkok", "Barcelona", "Beijing", "Berlin", "Boston", "Brussels", "Budapest",
    "Cairo", "Chicago", "Dublin", "Helsinki", "Istanbul", "Jakarta", "Lisbon", "London", "Madrid", "Melbourne",
    "Mumbai", "Munich", "Nairobi", "Oslo", "Paris", "Prague", "Rome", "Seattle", "Seoul", "Shanghai", "Singapore",
    "Stockholm", "Sydney", "Tokyo", "Toronto", "Vienna", "Warsaw", "Zurich",
];

#[derive(Default)]
pub struct State {
    text: String,
    query: String,
    submitted: bool,
    open: bool,
}

#[derive(Clone)]
pub enum Msg {
    Text(String),
    Query(String, i32),
    Open(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Text(t) => s.text = t,
        Msg::Query(t, _) => {
            s.query = t;
            s.submitted = true;
        }
        Msg::Open(v) => s.open = v,
    }
}

fn suggestions(query: &str) -> Vec<&'static str> {
    if query.is_empty() {
        return Vec::new();
    }
    let lowered = query.to_lowercase();
    CITIES.iter().copied().filter(|c| c.to_lowercase().starts_with(&lowered)).take(8).collect()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let status = if s.submitted { format!("Submitted: {}", s.query) } else { "Type a city name.".to_owned() };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "AutoSuggestBox",
                "Typing posts the text; the model filters its data; the next frame's suggestions open the list. Down/Up preview, Enter or the query button submit.",
            ),
            common::example(
                ui,
                "Prefix search over city names.",
                ui.column().gap(12).children((
                    ui.suggest("Search cities...")
                        .w(320)
                        .text(&s.text)
                        .items(suggestions(&s.text))
                        .icon("Search")
                        .maxlist(200)
                        .open(s.open)
                        .on_open(Msg::Open)
                        .on_change(Msg::Text)
                        .on_query(Msg::Query),
                    ui.text(status).fontsize(13),
                    ui.text(format!("List open: {}", s.open)).fontsize(13),
                )),
            ),
        ))
        .into()
}
