use crate::common;
use oxent::{El, FlexAlign, FontWeight, ListSelMode, SelRange, Ui, selranges_count, selranges_has};
use std::sync::LazyLock;

const FIRST_NAMES: [&str; 12] =
    ["Ada", "Grace", "Alan", "Edsger", "Donald", "Barbara", "John", "Ken", "Dennis", "Bjarne", "Anders", "Lin"];
const LAST_NAMES: [&str; 12] = [
    "Lovelace", "Hopper", "Turing", "Dijkstra", "Knuth", "Liskov", "Backus", "Thompson", "Ritchie", "Stroustrup",
    "Hejlsberg", "Xu",
];
const WORDS: [&str; 22] = [
    "layout", "measures", "every", "realized", "row", "while", "the", "rest", "of", "the", "list", "uses", "an",
    "average", "so", "scrolling", "stays", "smooth", "even", "when", "heights", "vary",
];

static CONTACT_GROUPS: LazyLock<Vec<i32>> =
    LazyLock::new(|| (0..26).map(|i| if i % 9 == 8 { 0 } else { 2 + (i * 7) % 11 }).collect());

fn contact_group(index: i32) -> usize {
    let mut rem = index;
    for (i, size) in CONTACT_GROUPS.iter().enumerate() {
        if rem < *size {
            return i;
        }
        rem -= size;
    }
    25
}

static CONTACT_NAMES: LazyLock<Vec<String>> = LazyLock::new(|| {
    let count = CONTACT_GROUPS.iter().sum::<i32>().min(256);
    (0..count)
        .map(|i| {
            let letter = (b'A' + contact_group(i) as u8) as char;
            format!("{letter}. {} (#{i})", FIRST_NAMES[i as usize % FIRST_NAMES.len()])
        })
        .collect()
});

pub struct State {
    sel: i32,
    multi_lead: i32,
    multi_ranges: Vec<SelRange>,
}

impl Default for State {
    fn default() -> Self {
        State { sel: -1, multi_lead: -1, multi_ranges: Vec::new() }
    }
}

#[derive(Clone)]
pub enum Msg {
    Select(i32),
    Multi(i32),
    MultiRanges(Vec<SelRange>, i32),
    MultiPreset(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(i) => s.sel = i,
        Msg::Multi(i) => s.multi_lead = i,
        Msg::MultiRanges(ranges, lead) => {
            s.multi_ranges = ranges;
            s.multi_lead = lead;
        }
        Msg::MultiPreset(set) => {
            if set {
                s.multi_ranges = vec![SelRange::new(1, 3), SelRange::new(6, 7)];
                s.multi_lead = 6;
            } else {
                s.multi_ranges.clear();
                s.multi_lead = -1;
            }
        }
    }
}

fn list_row<'ui>(ui: &Ui<'ui, Msg>, i: usize) -> El<'ui, Msg> {
    let first = FIRST_NAMES[i % FIRST_NAMES.len()];
    let last = LAST_NAMES[(i / 7) % LAST_NAMES.len()];
    ui.row().gap(12).children((ui.text(i.to_string()).w(64).fontsize(12), ui.text(format!("{first} {last}")))).into()
}

fn note_text(index: usize) -> String {
    let nwords = 3 + (index * 7) % 41;
    let text: Vec<&str> = (0..nwords).map(|i| WORDS[(index + i * 5) % WORDS.len()]).collect();
    format!("{}.", text.join(" "))
}

fn note_row<'ui>(ui: &Ui<'ui, Msg>, i: usize) -> El<'ui, Msg> {
    ui.column()
        .gap(2)
        .py(8)
        .items(FlexAlign::Stretch)
        .children((
            ui.text(format!("Note {i}")).fontweight(FontWeight::SemiBold),
            ui.text(note_text(i)).fontsize(13),
        ))
        .into()
}

fn contact_header<'ui>(ui: &Ui<'ui, Msg>, group: usize) -> El<'ui, Msg> {
    ui.text(((b'A' + group as u8) as char).to_string()).into()
}

fn contact_row<'ui>(ui: &Ui<'ui, Msg>, i: usize) -> El<'ui, Msg> {
    ui.text(&CONTACT_NAMES[i]).into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let status = if s.sel >= 0 { format!("Selected row: {}", s.sel) } else { "Nothing selected yet.".to_owned() };
    let multi_status = if !s.multi_ranges.is_empty() {
        let desc: Vec<String> = s
            .multi_ranges
            .iter()
            .map(|r| if r.first == r.last { format!("{}", r.first) } else { format!("{}..{}", r.first, r.last) })
            .collect();
        format!(
            "Lead: {} | Selected: {} | Ranges: [{}] | contains(2): {}",
            s.multi_lead,
            selranges_count(&s.multi_ranges),
            desc.join(", "),
            selranges_has(&s.multi_ranges, 2),
        )
    } else if s.multi_lead >= 0 {
        format!("Lead: row {} | Selected: 0", s.multi_lead)
    } else {
        "Selection is control-retained; drag or click rows to read intervals.".to_owned()
    };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "ListView",
                "A virtualized list: 100,000 rows, but only the viewport's worth of controls exist. Scrolling recycles rows in place.",
            ),
            common::example(
                ui,
                "Click a row to select it.",
                ui.column().gap(12).items(FlexAlign::Stretch).children((
                    ui.list().h(420).itemh(40).sel(s.sel).on_select(Msg::Select).items(100_000, list_row),
                    ui.text(status).fontsize(13),
                )),
            ),
            common::example(
                ui,
                "SelectionMode Extended: Ctrl+click toggles, Shift+click ranges, Ctrl+A selects all. Drag from the empty area below the rows to box-select; Ctrl inverts, Shift extends.",
                ui.column().gap(12).items(FlexAlign::Stretch).children((
                    ui.list()
                        .h(600)
                        .itemh(40)
                        .mode(ListSelMode::Extended)
                        .rectsel(true)
                        .selranges(&s.multi_ranges)
                        .on_select(Msg::Multi)
                        .on_selectranges(Msg::MultiRanges)
                        .items(12, list_row),
                    ui.row().gap(8).children((
                        ui.button("Select [1..3, 6..7]").on_invoke(Msg::MultiPreset(true)),
                        ui.button("Clear selection").on_invoke(Msg::MultiPreset(false)),
                    )),
                    ui.text(multi_status).fontsize(13),
                )),
            ),
            common::example(
                ui,
                "Variable-height rows: 10,000 notes measured as they are realized; resize the window to rewrap.",
                ui.list().h(360).sel(-1).items(10_000, note_row),
            ),
            common::example(
                ui,
                "Grouped with sticky headers: the current group's header stays pinned until the next one pushes it out.",
                ui.list()
                    .h(360)
                    .sel(-1)
                    .groups(&CONTACT_GROUPS, contact_header)
                    .names(CONTACT_NAMES.iter())
                    .items(0, contact_row),
            ),
            common::example(
                ui,
                "Multi-select without check boxes (NoMultiCheckBox).",
                ui.list().h(160).itemh(36).mode(ListSelMode::Multiple).multicheck(false).items(6, list_row),
            ),
        ))
        .into()
}
