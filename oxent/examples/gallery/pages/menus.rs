use crate::common;
use oxent::{El, FlexAlign, FlyoutPlacement, LightDismissOverlay, MenuItemKind, Ui};

const CHOICES: [&str; 10] = [
    "(nothing yet)", "Send email", "Open calendar", "Print", "File > New", "File > Open...", "File > Exit",
    "Edit > Undo", "Edit > Redo", "Help > About",
];

#[derive(Default)]
pub struct State {
    choice: usize,
    drop: usize,
    repeats: i32,
    wrap: bool,
    zoom: i32,
    flyout_open: bool,
    flyout_events: i32,
}

#[derive(Clone)]
pub enum Msg {
    Menu(usize),
    Drop(usize),
    Wrap(bool),
    Zoom(i32),
    Flyout(bool),
    FlyoutEvent,
    Repeat,
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Menu(i) => s.choice = i,
        Msg::Drop(i) => s.drop = i,
        Msg::Wrap(v) => s.wrap = v,
        Msg::Zoom(i) => s.zoom = i,
        Msg::Flyout(open) => {
            s.flyout_open = open;
            s.flyout_events += i32::from(open);
        }
        Msg::FlyoutEvent => s.flyout_events += 1,
        Msg::Repeat => s.repeats += 1,
    }
}

fn item<'ui>(ui: &Ui<'ui, Msg>, i: usize, icon: &str, accel: &str) -> El<'ui, Msg> {
    let full = CHOICES[i];
    let label = full.split_once(" > ").map_or(full, |(_, rest)| rest);
    ui.menuitem(label).icon(icon).accel(accel).on_invoke(Msg::Menu(i)).into()
}

fn entry<'ui>(ui: &Ui<'ui, Msg>, i: usize, icon: &str) -> El<'ui, Msg> {
    ui.menuitem(CHOICES[i]).icon(icon).on_invoke(Msg::Drop(i)).into()
}

fn view_menu<'ui>(s: &State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let zooms = [0, 1, 2].map(|i| {
        ui.menuitem(format!("{}%", 100 + i * 25))
            .menukind(MenuItemKind::Radio)
            .groupname("zoom")
            .checked(s.zoom == i)
            .on_invoke(Msg::Zoom(i))
    });
    let wrap = ui
        .menuitem("Word Wrap")
        .accel("Alt+Z")
        .menukind(MenuItemKind::Toggle)
        .checked(s.wrap)
        .on_invoke(Msg::Wrap(!s.wrap));
    ui.menufly().text("View").children((wrap, ui.menusep(), zooms)).into()
}

fn flyout<'ui>(s: &State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.flyout()
        .open(s.flyout_open)
        .placement(FlyoutPlacement::Right)
        .overlaymode(LightDismissOverlay::On)
        .on_opening(Msg::FlyoutEvent)
        .on_opened(Msg::Flyout(true))
        .on_closing(Msg::FlyoutEvent)
        .on_closed(Msg::Flyout(false))
        .children((
            ui.text("Arbitrary controls inside a Flyout.").fontsize(13),
            ui.button("Dismiss").on_invoke(Msg::Flyout(false)),
        ))
        .into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let plural = if s.repeats == 1 { "" } else { "s" };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "Menus & links",
                "MenuBar and DropDownButton open flyout menus; RepeatButton fires while held; HyperlinkButton opens a URL.",
            ),
            common::example(
                ui,
                "A MenuBar with File / Edit / Help menus.",
                ui.card().gap(12).items(FlexAlign::Stretch).children((
                    ui.menubar().children((
                        ui.menufly().text("File").children((
                            item(ui, 4, "", "Ctrl+N"),
                            item(ui, 5, "", "Ctrl+O"),
                            ui.menusep(),
                            item(ui, 6, "", ""),
                        )),
                        ui.menufly()
                            .text("Edit")
                            .children((item(ui, 7, "Undo", "Ctrl+Z"), item(ui, 8, "Redo", "Ctrl+Y"))),
                        view_menu(s, ui),
                        ui.menufly().text("Help").child(item(ui, 9, "", "")),
                    )),
                    ui.text(format!(
                        "Last choice: {} | Wrap: {} | Zoom: {}%",
                        CHOICES[s.choice],
                        if s.wrap { "On" } else { "Off" },
                        100 + s.zoom * 25
                    ))
                    .fontsize(13),
                )),
            ),
            common::example(
                ui,
                "A DropDownButton with a menu.",
                common::demo(
                    ui,
                    ui.dropdown("Actions").menu((
                        entry(ui, 1, "Mail"),
                        entry(ui, 2, "Forward"),
                        ui.menusep(),
                        entry(ui, 3, "Print"),
                    )),
                    &format!("Last choice: {}", CHOICES[s.drop]),
                ),
            ),
            common::example(
                ui,
                "A custom Flyout with LightDismissOverlayMode and lifecycle events.",
                common::demo(
                    ui,
                    ui.button("Open Flyout").popup(flyout(s, ui)),
                    &format!(
                        "Flyout open: {} | Events: {}",
                        if s.flyout_open { "yes" } else { "no" },
                        s.flyout_events
                    ),
                ),
            ),
            common::example(
                ui,
                "A RepeatButton keeps firing while pressed.",
                common::demo(
                    ui,
                    ui.row().gap(8).items(FlexAlign::Center).children((
                        ui.repeat("Click and hold").on_invoke(Msg::Repeat),
                        ui.repeat("Slow repeat").delay(800).interval(300).on_invoke(Msg::Repeat),
                    )),
                    &format!("Fired {} time{plural}", s.repeats),
                ),
            ),
            common::example(
                ui,
                "A HyperlinkButton opens the project page.",
                common::card(ui, ui.link("FluXent on GitHub").url("https://github.com/Project-Xent")),
            ),
        ))
        .into()
}
