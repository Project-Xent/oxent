use crate::common;
use oxent::{ButtonStyle, El, FlexAlign, FontWeight, SettingsAlign, SettingsSlot, Ui};

const THEMES: [&str; 3] = ["Light", "Dark", "Use system setting"];
const NARROW: [i32; 3] = [560, 420, 260];

pub struct State {
    on: [bool; 5],
    theme: i32,
    clicks: [i32; 4],
    expanded: bool,
    checked: bool,
}

impl Default for State {
    fn default() -> Self {
        State { on: [true; 5], theme: 2, clicks: [0; 4], expanded: true, checked: false }
    }
}

#[derive(Clone)]
pub enum Msg {
    Switch(usize, bool),
    Theme(i32),
    Click(usize),
    Expand(bool),
    Check(bool),
    Reset,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Switch(slot, on) => s.on[slot] = on,
        Msg::Theme(i) => s.theme = i,
        Msg::Click(slot) => s.clicks[slot] += 1,
        Msg::Expand(v) => s.expanded = v,
        Msg::Check(v) => s.checked = v,
        Msg::Reset => {
            s.clicks[2] = 0;
            s.clicks[3] = 0;
            s.checked = false;
        }
    }
}

fn section<'ui>(ui: &Ui<'ui, Msg>, title: &str) -> El<'ui, Msg> {
    ui.text(title).fontsize(14).fontweight(FontWeight::SemiBold).ml(1).mt(30).mb(6).into()
}

fn toggle<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>, slot: usize) -> El<'ui, Msg> {
    ui.toggleswitch().checked(s.on[slot]).on_change(move |on| Msg::Switch(slot, on)).into()
}

fn clicked(s: &State, slot: usize) -> String {
    format!("Clicked {} times.", s.clicks[slot])
}

fn expander<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.settingsexpander("SettingsExpander")
        .icon("\u{E91B}")
        .description("The header keeps its own control; the items are revealed below it.")
        .expanded(s.expanded)
        .on_toggle(Msg::Expand)
        .children((
            ui.navslot()
                .key("content")
                .settingsslot(SettingsSlot::HeaderContent)
                .child(ui.button("Reset").style(ButtonStyle::Accent).on_invoke(Msg::Reset)),
            ui.settingscard("A basic SettingsCard within a SettingsExpander")
                .description(clicked(s, 2))
                .child(ui.button("Button").on_invoke(Msg::Click(2))),
            ui.settingscard("Item can be clicked too")
                .description(format!("The whole row is one button. {}", clicked(s, 3)))
                .clickable(true)
                .on_invoke(Msg::Click(3)),
            ui.settingscard("")
                .align(SettingsAlign::Left)
                .child(ui.checkbox("Left-aligned content").checked(s.checked).on_change(Msg::Check)),
        ))
        .into()
}

fn narrow<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>, i: usize) -> El<'ui, Msg> {
    ui.settingscard(format!("{} px wide", NARROW[i]))
        .icon("\u{E701}")
        .w(NARROW[i])
        .description("Below 476 the content wraps; below 286 the icon hides.")
        .child(toggle(s, ui, 2 + i))
        .into()
}

fn cards<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> [El<'ui, Msg>; 5] {
    [
        ui.settingscard("Toggle card")
            .icon("\u{E716}")
            .description("A card that hosts a ToggleSwitch.")
            .child(toggle(s, ui, 0))
            .into(),
        ui.settingscard("App theme")
            .icon("\u{E799}")
            .description("A card that hosts a ComboBox.")
            .child(ui.combo("").items(THEMES).sel(s.theme).on_select(Msg::Theme))
            .into(),
        ui.settingscard("Clickable card")
            .icon("\u{E768}")
            .description(clicked(s, 0))
            .clickable(true)
            .on_invoke(Msg::Click(0))
            .into(),
        ui.settingscard("Clickable card without the action icon")
            .icon("\u{E72E}")
            .description(clicked(s, 1))
            .clickable(true)
            .actionvisible(false)
            .on_invoke(Msg::Click(1))
            .into(),
        ui.settingscard("Disabled card")
            .icon("\u{E701}")
            .description("Its content is disabled with it.")
            .enabled(false)
            .child(toggle(s, ui, 1))
            .into(),
    ]
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(4)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "SettingsCard & SettingsExpander",
                "Rows for a settings page, with a header and a control.",
            ),
            section(ui, "Cards"),
            cards(s, ui),
            section(ui, "Expander"),
            expander(s, ui),
            section(ui, "Narrow widths"),
            [0, 1, 2].map(|i| narrow(s, ui, i)),
        ))
        .into()
}
