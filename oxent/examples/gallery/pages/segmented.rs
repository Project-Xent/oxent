use crate::common;
use oxent::{El, FlexAlign, ListSelMode, SegmentedStyle, SelRange, Segment, StackDirection, Ui};

const MEDIA: [(&str, &str); 4] = [("All", "List"), ("Music", "MusicNote"), ("Video", "Video"), ("Photos", "Pictures")];
const PERIODS: [&str; 4] = ["Day", "Week", "Month", "Year"];
const STRIPS: usize = 6;

pub struct State {
    selected: [i32; STRIPS],
    ranges: Vec<SelRange>,
}

impl Default for State {
    fn default() -> Self {
        State { selected: [-1, 0, 0, 0, 0, 0], ranges: Vec::new() }
    }
}

#[derive(Clone)]
pub enum Msg {
    Select(usize, i32),
    Ranges(Vec<SelRange>),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(strip, index) => s.selected[strip] = index,
        Msg::Ranges(ranges) => s.ranges = ranges,
    }
}

fn labeled() -> [Segment; 4] {
    MEDIA.map(|(text, icon)| Segment::new(text).icon(icon))
}

fn icons() -> [Segment; 4] {
    MEDIA.map(|(text, icon)| Segment::default().icon(icon).tip(text))
}

fn plain() -> [Segment; 4] {
    PERIODS.map(|text| Segment::new(text).disabled(text == "Year"))
}

fn strip<'ui>(
    s: &'ui State,
    ui: &Ui<'ui, Msg>,
    i: usize,
    caption: &str,
    items: [Segment; 4],
    look: impl FnOnce(oxent::Segmented<'ui, Msg>) -> oxent::Segmented<'ui, Msg>,
) -> El<'ui, Msg> {
    let picked = usize::try_from(s.selected[i]).ok().and_then(|sel| items.get(sel));
    let status = match picked.and_then(|item| item.text.as_ref().or(item.tip.as_ref())) {
        Some(name) => format!("Selected: {name}"),
        None => "Nothing selected yet".to_owned(),
    };
    let control = ui.segmented().items(items).sel(s.selected[i]).on_select(move |index| Msg::Select(i, index));
    common::example(ui, caption, common::demo(ui, look(control), &status))
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let count: i32 = s.ranges.iter().map(|r| r.last - r.first + 1).sum();
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "Segmented", "A compact set of mutually exclusive or combinable options in one strip."),
            strip(s, ui, 0, "Icon and text items; nothing is selected until you pick one.", labeled(), |c| c),
            strip(s, ui, 1, "Icon-only items with tooltips.", icons(), |c| c),
            strip(s, ui, 2, "Text-only items; the last one is disabled.", plain(), |c| c),
            strip(s, ui, 3, "A vertical strip stacks the icon above the text.", labeled(), |c| {
                c.dir(StackDirection::Column)
            }),
            strip(s, ui, 4, "The Pivot style.", plain(), |c| c.style(SegmentedStyle::Pivot)),
            strip(s, ui, 5, "The Button style.", labeled(), |c| c.style(SegmentedStyle::Button)),
            common::example(
                ui,
                "Multiple selection.",
                common::demo(
                    ui,
                    ui.segmented()
                        .items(labeled())
                        .sel(-1)
                        .mode(ListSelMode::Multiple)
                        .selranges(&s.ranges)
                        .on_selectranges(|ranges, _| Msg::Ranges(ranges)),
                    &format!("Selected: {count}"),
                ),
            ),
        ))
        .into()
}
