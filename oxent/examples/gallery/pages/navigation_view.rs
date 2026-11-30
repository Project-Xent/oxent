use crate::common;
use oxent::{El, FlexAlign, FlexWrap, FontWeight, NavKind, NavPaneMode, NavSlot, Ui};

const SETTINGS_INDEX: i32 = -2;
const HOME_INDEX: i32 = 1;

const MODE_NAMES: [&str; 5] = ["LeftCompact", "LeftMinimal", "Top", "Left", "Auto"];
const MODE_VALUES: [NavPaneMode; 5] =
    [NavPaneMode::LeftCompact, NavPaneMode::LeftMinimal, NavPaneMode::Top, NavPaneMode::Left, NavPaneMode::Auto];

const DEMO_ITEMS: [(NavKind, Option<&str>, Option<&str>); 6] = [
    (NavKind::Header, None, Some("Tools")),
    (NavKind::Item, Some("Home"), Some("Home")),
    (NavKind::Item, Some("Folder"), Some("Documents")),
    (NavKind::Item, Some("Favorite"), Some("Favorites")),
    (NavKind::FooterHeader, None, Some("Info")),
    (NavKind::Footer, Some("Help"), Some("Help")),
];

const SUGGESTIONS: [&str; 2] = ["Documents", "Favorites"];

pub struct State {
    sel: i32,
    hide_settings: bool,
    mode: i32,
    hide_header: bool,
}

impl Default for State {
    fn default() -> Self {
        State { sel: HOME_INDEX, hide_settings: false, mode: 0, hide_header: false }
    }
}

#[derive(Clone)]
pub enum Msg {
    Select(i32),
    Back,
    HideSettings(bool),
    Mode(i32),
    PickSettings,
    HideHeader(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(i) => s.sel = i,
        Msg::Back => s.sel = HOME_INDEX,
        Msg::HideSettings(v) => s.hide_settings = v,
        Msg::Mode(i) => {
            if (0..MODE_VALUES.len() as i32).contains(&i) {
                s.mode = i;
            }
        }
        Msg::PickSettings => s.sel = SETTINGS_INDEX,
        Msg::HideHeader(v) => s.hide_header = v,
    }
}

fn title(sel: i32) -> &'static str {
    if sel == SETTINGS_INDEX {
        return "Settings";
    }
    usize::try_from(sel).ok().and_then(|i| DEMO_ITEMS.get(i)).and_then(|item| item.2).unwrap_or("None")
}

fn options<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.row()
        .gap(12)
        .items(FlexAlign::Center)
        .wrap(FlexWrap::Wrap)
        .children((
            ui.combo("Pane display mode").items(MODE_NAMES).sel(s.mode).on_select(Msg::Mode),
            ui.checkbox("Hide Settings").checked(s.hide_settings).on_change(Msg::HideSettings),
            ui.button("Select Settings").on_invoke(Msg::PickSettings),
            ui.checkbox("Hide page header outside Minimal").checked(s.hide_header).on_change(Msg::HideHeader),
        ))
        .into()
}

fn pane_header<'ui>(ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.navslot()
        .slot(NavSlot::Header)
        .child(ui.row().h(48).items(FlexAlign::Center).child(ui.text("Menu").fontsize(14).textwrap(false)))
        .into()
}

fn preview<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let mode = MODE_VALUES[s.mode as usize];
    ui.nav()
        .h(440)
        .items(&DEMO_ITEMS)
        .sel(s.sel)
        .display(mode)
        .pane_title("Navigation")
        .settings_visible(!s.hide_settings)
        .always_show_header(!s.hide_header)
        .back_enabled(s.sel != HOME_INDEX)
        .on_backrequested(Msg::Back)
        .on_select(Msg::Select)
        .children((
            (mode == NavPaneMode::Top).then(|| pane_header(ui)),
            ui.navslot().slot(NavSlot::Search).child(ui.suggest("Find a page").items(SUGGESTIONS).icon("Search")),
            ui.navslot().slot(NavSlot::PageHeader).child(
                ui.text("Page header").fontsize(28).fontweight(FontWeight::SemiBold).margin(16, 8, 16, 0),
            ),
            ui.navslot()
                .slot(NavSlot::ContentOverlay)
                .child(ui.text("Navigation preview").fontsize(12).margin(8, 6, 8, 6)),
            ui.column().padding(16, 12, 16, 12).child(ui.text(format!("Selected: {}", title(s.sel))).fontsize(14)),
        ))
        .into()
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
