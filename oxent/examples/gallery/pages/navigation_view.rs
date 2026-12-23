use crate::common;
use oxent::{
    El, FlexAlign, FlexWrap, FontWeight, NavBadge, NavDisplayMode, NavItem, NavKind, NavPaneMode, NavSlot,
    NavTransitionKind, Ui,
};

const SETTINGS_INDEX: i32 = -2;

const MODE_NAMES: [&str; 5] = ["LeftCompact", "LeftMinimal", "Top", "Left", "Auto"];
const MODE_VALUES: [NavPaneMode; 5] =
    [NavPaneMode::LeftCompact, NavPaneMode::LeftMinimal, NavPaneMode::Top, NavPaneMode::Left, NavPaneMode::Auto];

const SUGGESTIONS: [&str; 2] = ["Documents", "Favorites"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    None,
    Home,
    Documents,
    Specs,
    Drafts,
    Favorites,
    Help,
    Settings,
}

struct Visit {
    page: Page,
    transition: NavTransitionKind,
}

#[derive(Clone, Copy)]
pub enum Toggle {
    HideSettings,
    HideHeader,
    HideToggle,
    NarrowPane,
    FollowFocus,
}

pub struct State {
    history: Vec<Visit>,
    at: usize,
    went_back: bool,
    mode: usize,
    display: i32,
    pane_events: i32,
    docs_loaded: bool,
    docs_expanded: bool,
    toggles: [bool; 5],
}

impl Default for State {
    fn default() -> Self {
        State {
            history: vec![Visit { page: Page::Home, transition: NavTransitionKind::Suppress }],
            at: 0,
            went_back: false,
            mode: 0,
            display: NavDisplayMode::Compact as i32,
            pane_events: 0,
            docs_loaded: false,
            docs_expanded: false,
            toggles: [false; 5],
        }
    }
}

#[derive(Clone)]
pub enum Msg {
    Select(i32),
    PickSettings,
    Back,
    Forward,
    Mode(i32),
    Expand(i32, bool),
    Display(i32),
    PaneEvent,
    Option(Toggle, bool),
}

fn entries(s: &State) -> Vec<(Page, NavItem)> {
    let item = |page: Page, icon: &str| (page, NavItem::new(NavKind::Item, format!("{page:?}")).icon(icon));
    let (docs, docs_item) = item(Page::Documents, "Folder");
    let (favorites, favorites_item) = item(Page::Favorites, "Favorite");
    let mut out = vec![
        (Page::None, NavItem::new(NavKind::Header, "Tools")),
        item(Page::Home, "Home"),
        (docs, docs_item.expanded(s.docs_expanded).unrealized(!s.docs_loaded)),
    ];
    if s.docs_loaded {
        out.push((Page::Specs, NavItem::new(NavKind::Child, "Specs").icon("Document")));
        out.push((Page::Drafts, NavItem::new(NavKind::Child, "Drafts").icon("Edit")));
    }
    out.push((favorites, favorites_item.badge(NavBadge::number(3))));
    out.push((Page::None, NavItem::new(NavKind::FooterHeader, "Info")));
    out.push((Page::Help, NavItem::new(NavKind::Footer, "Help").icon("Help").badge(NavBadge::dot())));
    out
}

fn index_of(s: &State, page: Page) -> i32 {
    if page == Page::Settings {
        return SETTINGS_INDEX;
    }
    entries(s).iter().position(|(p, _)| *p == page).map_or(-1, |i| i as i32)
}

fn page_at(s: &State, index: i32) -> Page {
    if index == SETTINGS_INDEX {
        return Page::Settings;
    }
    usize::try_from(index).ok().and_then(|i| entries(s).get(i).map(|(p, _)| *p)).unwrap_or(Page::None)
}

fn navigate(s: &mut State, page: Page) {
    let current = s.history[s.at].page;
    if page == Page::None || page == current {
        return;
    }
    let transition = oxent::nav_transition(index_of(s, current), index_of(s, page), MODE_VALUES[s.mode]);
    s.history.truncate(s.at + 1);
    s.history.push(Visit { page, transition });
    s.at += 1;
    s.went_back = false;
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(i) => navigate(s, page_at(s, i)),
        Msg::PickSettings => navigate(s, Page::Settings),
        Msg::Back if s.at > 0 => {
            s.history[s.at - 1].transition = s.history[s.at].transition;
            s.at -= 1;
            s.went_back = true;
        }
        Msg::Forward if s.at + 1 < s.history.len() => {
            s.at += 1;
            s.went_back = false;
        }
        Msg::Back | Msg::Forward => {}
        Msg::Mode(i) => {
            if (0..MODE_VALUES.len() as i32).contains(&i) {
                s.mode = i as usize;
            }
        }
        Msg::Expand(i, on) => {
            if page_at(s, i) == Page::Documents {
                s.docs_expanded = on;
                s.docs_loaded |= on;
            }
        }
        Msg::Display(mode) => s.display = mode,
        Msg::PaneEvent => s.pane_events += 1,
        Msg::Option(toggle, on) => s.toggles[toggle as usize] = on,
    }
}

fn is_on(s: &State, toggle: Toggle) -> bool {
    s.toggles[toggle as usize]
}

fn options<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let option = |label: &str, toggle: Toggle| {
        ui.checkbox(label).checked(is_on(s, toggle)).on_change(move |on| Msg::Option(toggle, on))
    };
    ui.row()
        .gap(12)
        .items(FlexAlign::Center)
        .wrap(FlexWrap::Wrap)
        .children((
            ui.combo("Pane display mode").items(MODE_NAMES).sel(s.mode as i32).on_select(Msg::Mode),
            ui.button("Forward").enabled(s.at + 1 < s.history.len()).on_invoke(Msg::Forward),
            option("Hide Settings", Toggle::HideSettings),
            ui.button("Select Settings").on_invoke(Msg::PickSettings),
            option("Hide page header outside Minimal", Toggle::HideHeader),
            option("Hide pane toggle", Toggle::HideToggle),
            option("OpenPaneLength 240", Toggle::NarrowPane),
            option("SelectionFollowsFocus", Toggle::FollowFocus),
        ))
        .into()
}

fn slots<'ui>(ui: &Ui<'ui, Msg>, mode: NavPaneMode) -> [Option<El<'ui, Msg>>; 5] {
    let slot = |key: &str, slot: NavSlot, content: El<'ui, Msg>| ui.navslot().key(key).slot(slot).child(content).into();
    let menu = ui.row().h(48).items(FlexAlign::Center).child(ui.text("Menu").fontsize(14).textwrap(false));
    let footer = ui.text("Pane footer").fontsize(12).margin(12, 4, 12, 4);
    let search = ui.suggest("Find a page").items(SUGGESTIONS).icon("Search");
    let header = ui.text("Page header").fontsize(28).fontweight(FontWeight::SemiBold).margin(16, 8, 16, 0);
    let overlay = ui.text("Navigation preview").fontsize(12).margin(8, 6, 8, 6);
    [
        (mode == NavPaneMode::Top).then(|| slot("pane-header", NavSlot::Header, menu.into())),
        Some(slot("pane-footer", NavSlot::Footer, footer.into())),
        Some(slot("search", NavSlot::Search, search.into())),
        Some(slot("page-header", NavSlot::PageHeader, header.into())),
        Some(slot("content-overlay", NavSlot::ContentOverlay, overlay.into())),
    ]
}

fn body<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let now = &s.history[s.at];
    let display = match s.display {
        d if d == NavDisplayMode::Minimal as i32 => "Minimal",
        d if d == NavDisplayMode::Compact as i32 => "Compact",
        _ => "Expanded",
    };
    let status = format!(
        "DisplayMode: {display} | Pane events: {} | BackStack: {} | ForwardStack: {}",
        s.pane_events,
        s.at,
        s.history.len() - s.at - 1
    );
    ui.frame()
        .key("frame")
        .grow(1)
        .page_key(now.page as i32)
        .transition(now.transition)
        .is_back(s.went_back)
        .child(ui.column().key(now.page as i32).gap(6).padding(16, 12, 16, 12).children((
            ui.text(format!("Selected: {:?}", now.page)).fontsize(14),
            ui.text(status).fontsize(12),
        )))
        .into()
}

fn preview<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let mode = MODE_VALUES[s.mode];
    let nav = ui
        .nav()
        .h(440)
        .items(entries(s).into_iter().map(|(_, item)| item))
        .sel(index_of(s, s.history[s.at].page))
        .display(mode)
        .pane_title("Navigation")
        .settings_visible(!is_on(s, Toggle::HideSettings))
        .always_show_header(!is_on(s, Toggle::HideHeader))
        .showtoggle(!is_on(s, Toggle::HideToggle))
        .followfocus(is_on(s, Toggle::FollowFocus))
        .back_enabled(s.at > 0)
        .on_backrequested(Msg::Back)
        .on_select(Msg::Select)
        .on_expand(Msg::Expand)
        .on_displaychanged(Msg::Display)
        .on_opening(Msg::PaneEvent)
        .on_opened(Msg::PaneEvent)
        .on_closing(Msg::PaneEvent)
        .on_closed(Msg::PaneEvent);
    let nav = if is_on(s, Toggle::NarrowPane) { nav.openlen(240) } else { nav };
    nav.children((slots(ui, mode), body(s, ui))).into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(16)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "NavigationView", "Try the pane modes, Back, and the built-in Settings item."),
            options(s, ui),
            preview(s, ui),
        ))
        .into()
}
