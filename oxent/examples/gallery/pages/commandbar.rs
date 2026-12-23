use crate::common;
use oxent::{AppBarMode, DynamicOverflowAction, El, FlexAlign, FontWeight, LabelPosition, Ui};

const COMMANDS: [&str; 10] = ["Add", "Edit", "Share", "Save", "Delete", "Copy", "Cut", "Paste", "Settings", "Print"];
const SHARE_TARGETS: [(&str, &str); 3] = [("Email", "Mail"), ("Copy link", "Link"), ("Nearby share", "Share")];

pub struct State {
    last: i32,
    open: bool,
    fav: bool,
    bold: bool,
    stage: &'static str,
    stages: i32,
    overflow: i32,
    overflows: i32,
    share: i32,
    filter: String,
}

impl Default for State {
    fn default() -> Self {
        State {
            last: -1,
            open: false,
            fav: false,
            bold: false,
            stage: "Closed",
            stages: 0,
            overflow: -1,
            overflows: 0,
            share: -1,
            filter: String::new(),
        }
    }
}

#[derive(Clone)]
pub enum Msg {
    Action(i32),
    Open(bool),
    Fav(bool),
    Bold(bool),
    Stage(&'static str),
    Overflow(i32),
    Share(i32),
    Filter(String),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Action(i) => s.last = i,
        Msg::Open(v) => s.open = v,
        Msg::Fav(v) => s.fav = v,
        Msg::Bold(v) => s.bold = v,
        Msg::Stage(name) => {
            s.stage = name;
            s.stages += 1;
        }
        Msg::Overflow(action) => {
            s.overflow = action;
            s.overflows += 1;
        }
        Msg::Share(i) => s.share = i,
        Msg::Filter(t) => s.filter = t,
    }
}

fn command<'ui>(ui: &Ui<'ui, Msg>, i: usize, secondary: bool, accel: &str) -> El<'ui, Msg> {
    let button = ui.appbarbutton(COMMANDS[i]).icon(COMMANDS[i]).secondary(secondary).on_invoke(Msg::Action(i as i32));
    if accel.is_empty() { button.into() } else { button.accel(accel).into() }
}

fn share_button<'ui>(ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let mut i = -1;
    let items = SHARE_TARGETS.map(|(label, icon)| {
        i += 1;
        ui.menuitem(label).icon(icon).on_invoke(Msg::Share(i))
    });
    ui.appbarbutton("Share").icon("Share").menu(items).on_invoke(Msg::Action(2)).into()
}

fn bar_status(s: &State) -> String {
    let cmd = usize::try_from(s.last).map_or("none", |i| COMMANDS[i]);
    let share = usize::try_from(s.share).map_or("none", |i| SHARE_TARGETS[i].0);
    let filter = if s.filter.is_empty() { "empty" } else { &s.filter };
    format!("Cmd: {cmd} | Share flyout: {share} | Filter: {filter} | Stage: {} ({})", s.stage, s.stages)
}

fn bar_card<'ui>(ui: &Ui<'ui, Msg>, bar: impl Into<El<'ui, Msg>>, status: &str) -> El<'ui, Msg> {
    ui.card().gap(12).items(FlexAlign::Stretch).children((ui.text(status).fontsize(13), bar.into())).into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let status = bar_status(s);
    let action = match s.overflow {
        a if a == DynamicOverflowAction::Adding as i32 => "AddingToOverflow",
        a if a == DynamicOverflowAction::Removing as i32 => "RemovingFromOverflow",
        _ => "none",
    };
    let overflow = format!("DynamicOverflowItemsChanging: {action} ({})", s.overflows);
    let bar = ui
        .commandbar()
        .open(s.open)
        .on_open(Msg::Open)
        .on_opening(Msg::Stage("Opening"))
        .on_opened(Msg::Stage("Opened"))
        .on_closing(Msg::Stage("Closing"))
        .on_closed(Msg::Stage("Closed"));
    let labeled = bar.children((
        ui.text("Now editing: roadmap.docx").fontsize(13).fontweight(FontWeight::SemiBold).ml(8).mr(12),
        ui.appbarelement()
            .padding(4, 8, 4, 0)
            .child(ui.textbox("Quick filter...").w(136).text(&s.filter).on_change(Msg::Filter)),
        command(ui, 0, false, ""),
        command(ui, 1, false, ""),
        share_button(ui),
        ui.appbarsep(),
        ui.appbartoggle("Favorite").icon("Favorite").checked(s.fav).on_change(Msg::Fav),
        command(ui, 8, true, "Ctrl+I"),
        command(ui, 9, true, "Ctrl+P"),
    ));
    let bar = ui.commandbar().labels(LabelPosition::Right).dynamic(true).on_overflowchanging(Msg::Overflow);
    let dynamic = bar.children((
        ui.text("Toolbar").fontsize(13).ml(8).mr(12),
        command(ui, 0, false, ""),
        command(ui, 1, false, ""),
        command(ui, 2, false, ""),
        command(ui, 3, false, ""),
        ui.appbarsep(),
        command(ui, 4, false, ""),
        command(ui, 5, false, ""),
        command(ui, 6, false, ""),
        command(ui, 7, false, ""),
        ui.appbartoggle("Bold").icon("Font").checked(s.bold).secondary(true).on_change(Msg::Bold),
        command(ui, 8, true, "Ctrl+I"),
    ));
    let minimal = ui.commandbar().mode(AppBarMode::Minimal).children((
        command(ui, 0, false, ""),
        command(ui, 1, false, ""),
        command(ui, 9, true, "Ctrl+P"),
    ));
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "CommandBar", "A toolbar for primary commands, with secondary commands in an overflow menu."),
            common::example(
                ui,
                "Custom left Content, AppBarElementContainer (TextBox), AppBarButton Menu (Share), Opening/Closing.",
                bar_card(ui, labeled, &status),
            ),
            common::example(
                ui,
                "Labels on the right with dynamic overflow and DynamicOverflowItemsChanging.",
                bar_card(ui, dynamic, &overflow),
            ),
            common::example(ui, "Minimal closed display mode.", bar_card(ui, minimal, &status)),
        ))
        .into()
}
