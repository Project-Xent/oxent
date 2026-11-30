use crate::gallery_pages::{ALIASES, ENTRIES, Page};
use oxent::{El, FlexAlign, FlexJustify, FlexWrap, FontWeight, Kids, NavKind, Ui};

pub const SEARCH_LIMIT: usize = 8;

pub type NavItem = (NavKind, Option<&'static str>, Option<&'static str>);

pub fn nav_items() -> Vec<NavItem> {
    ENTRIES.iter().map(|e| (e.kind, e.icon, e.label)).collect()
}

pub fn label(page: Page) -> &'static str {
    ENTRIES[page as usize].label.unwrap_or("")
}

pub fn blurb(page: Page) -> &'static str {
    ENTRIES[page as usize].blurb
}

pub fn is_category(page: Page) -> bool {
    format!("{page:?}").starts_with("Cat")
}

pub fn header<'ui, M: 'static>(ui: &Ui<'ui, M>, title: &str, text: &str) -> El<'ui, M> {
    ui.column()
        .gap(8)
        .children((ui.text(title).fontsize(28).fontweight(FontWeight::SemiBold), ui.text(text).fontsize(13)))
        .into()
}

pub fn example<'ui, M: 'static>(ui: &Ui<'ui, M>, caption: &str, content: impl Into<El<'ui, M>>) -> El<'ui, M> {
    ui.column().gap(8).items(FlexAlign::Stretch).children((ui.text(caption).fontsize(14), content.into())).into()
}

pub fn output<'ui, M: 'static>(ui: &Ui<'ui, M>, value: &str) -> El<'ui, M> {
    ui.column()
        .gap(4)
        .w(260)
        .children((ui.text("Output:").fontsize(12).fontweight(FontWeight::SemiBold), ui.text(value).fontsize(14)))
        .into()
}

pub fn card<'ui, M: 'static>(ui: &Ui<'ui, M>, kids: impl Kids<'ui, M>) -> El<'ui, M> {
    ui.card().children(kids).into()
}

pub fn demo<'ui, M: 'static>(ui: &Ui<'ui, M>, controls: impl Kids<'ui, M>, out: &str) -> El<'ui, M> {
    demo_with(ui, controls, Some(out))
}

pub fn plain<'ui, M: 'static>(ui: &Ui<'ui, M>, controls: impl Kids<'ui, M>) -> El<'ui, M> {
    demo_with(ui, controls, None)
}

fn demo_with<'ui, M: 'static>(ui: &Ui<'ui, M>, controls: impl Kids<'ui, M>, out: Option<&str>) -> El<'ui, M> {
    let items = ui.row().gap(16).items(FlexAlign::Center).wrap(FlexWrap::Wrap).children(controls);
    ui.card()
        .items(FlexAlign::Stretch)
        .fill(true)
        .children(
            ui.row()
                .gap(16)
                .items(FlexAlign::Center)
                .justify(FlexJustify::SpaceBetween)
                .fill(true)
                .wrap(FlexWrap::Wrap)
                .children((items, out.map(|o| output(ui, o)))),
        )
        .into()
}

pub fn category<'ui, M: 'static>(ui: &Ui<'ui, M>, page: Page) -> El<'ui, M> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            header(ui, label(page), blurb(page)),
            ui.text("Expand this group in the navigation pane to pick a control.").fontsize(13),
        ))
        .into()
}

fn key(text: &str) -> String {
    text.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect()
}

fn rank_of(query: &str, text: &str) -> u8 {
    let k = key(text);
    match k.find(query) {
        None => 0,
        Some(0) if k == query => 3,
        Some(0) => 2,
        Some(_) => 1,
    }
}

fn rank(query: &str, page: Page) -> u8 {
    let aliases = ALIASES.iter().filter(|(p, _)| *p == page).map(|(_, a)| rank_of(query, a));
    aliases.chain(std::iter::once(rank_of(query, label(page)))).max().unwrap_or(0)
}

pub fn search(query: &str) -> Vec<&'static str> {
    let k = key(query);
    let mut out = Vec::new();
    if k.is_empty() {
        return out;
    }
    for want in [3, 2, 1] {
        for entry in ENTRIES.iter().filter(|e| e.label.is_some()) {
            if out.len() == SEARCH_LIMIT {
                return out;
            }
            if rank(&k, entry.page) == want {
                out.extend(entry.label);
            }
        }
    }
    out
}

pub fn find(query: &str) -> Option<Page> {
    let k = key(query);
    if k.is_empty() {
        return None;
    }
    let mut found = None;
    let mut ambiguous = false;
    for entry in ENTRIES.iter().filter(|e| e.label.is_some()) {
        match rank(&k, entry.page) {
            3 => return Some(entry.page),
            0 => {}
            _ => {
                ambiguous = ambiguous || found.is_some();
                found = Some(entry.page);
            }
        }
    }
    if ambiguous { None } else { found }
}
