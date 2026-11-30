use crate::common;
use oxent::{ButtonStyle, El, FlexAlign, FlexWrap, FontWeight, SplitViewDisplayMode, SplitViewPanePlacement, Ui};

const MODES: [&str; 4] = ["Inline", "CompactInline", "Overlay", "CompactOverlay"];
const MODE_VALUES: [SplitViewDisplayMode; 4] = [
    SplitViewDisplayMode::Inline,
    SplitViewDisplayMode::CompactInline,
    SplitViewDisplayMode::Overlay,
    SplitViewDisplayMode::CompactOverlay,
];
const NAV: [&str; 4] = ["People", "Globe", "Message", "Mail"];

pub struct State {
    open: bool,
    mode: i32,
    right: bool,
    open_len: f32,
    compact_len: f32,
    nav: i32,
}

impl Default for State {
    fn default() -> Self {
        State { open: true, mode: 0, right: false, open_len: 256.0, compact_len: 48.0, nav: -1 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Toggle,
    Open(bool),
    Mode(i32),
    Place(bool),
    OpenLen(f32),
    CompactLen(f32),
    Nav(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Toggle => s.open = !s.open,
        Msg::Open(b) => s.open = b,
        Msg::Mode(m) => s.mode = m,
        Msg::Place(b) => s.right = b,
        Msg::OpenLen(v) => s.open_len = v,
        Msg::CompactLen(v) => s.compact_len = v,
        Msg::Nav(i) => s.nav = i,
    }
}

fn nav_row<'ui>(ui: &Ui<'ui, Msg>, right: bool, i: usize) -> El<'ui, Msg> {
    let icon = ui.fonticon(NAV[i]);
    if right {
        return ui
            .row()
            .gap(24)
            .items(FlexAlign::Center)
            .pr(2)
            .children((ui.text(NAV[i]).grow(1), icon))
            .into();
    }
    ui.row().gap(24).items(FlexAlign::Center).pl(2).children((icon, ui.text(NAV[i]))).into()
}

fn pane<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let right = s.right;
    ui.column()
        .gap(12)
        .fill(true)
        .items(FlexAlign::Stretch)
        .pt(12)
        .children((
            ui.text("PANE CONTENT").fontsize(14).fontweight(FontWeight::SemiBold).ml(60),
            ui.list()
                .grow(1)
                .itemh(40)
                .sel(s.nav)
                .on_select(Msg::Nav)
                .items(NAV.len(), move |ui, i| nav_row(ui, right, i)),
        ))
        .into()
}

fn content<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let label = usize::try_from(s.nav).ok().map_or(String::new(), |i| format!("{} Page", NAV[i]));
    ui.column()
        .gap(12)
        .pl(12)
        .pt(12)
        .children((
            ui.text("SPLITVIEW CONTENT").fontsize(14).fontweight(FontWeight::SemiBold),
            ui.text(label).fontsize(14),
        ))
        .into()
}

fn option<'ui>(ui: &Ui<'ui, Msg>, header: &str, control: impl Into<El<'ui, Msg>>) -> El<'ui, Msg> {
    ui.column().gap(4).children((ui.text(header).fontsize(14), control.into())).into()
}

fn options<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(12)
        .items(FlexAlign::Start)
        .children((
            ui.button("IsPaneOpen")
                .style(if s.open { ButtonStyle::Accent } else { ButtonStyle::Standard })
                .on_invoke(Msg::Toggle),
            option(
                ui,
                "Placement",
                ui.row().gap(12).items(FlexAlign::Center).children((
                    ui.toggleswitch().checked(s.right).on_change(Msg::Place),
                    ui.text(if s.right { "Right" } else { "Left" }),
                )),
            ),
            option(ui, "DisplayMode", ui.combo("").w(196).items(MODES).sel(s.mode).on_select(Msg::Mode)),
            option(
                ui,
                "OpenPaneLength",
                ui.slider().w(196).min(128).max(500).value(s.open_len).step(8).on_change(Msg::OpenLen),
            ),
            option(
                ui,
                "CompactPaneLength",
                ui.slider().w(196).min(24).max(128).value(s.compact_len).step(8).on_change(Msg::CompactLen),
            ),
        ))
        .into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "SplitView",
                "A collapsible side pane beside main content: Inline and CompactInline push the content; Overlay and CompactOverlay float the pane over it.",
            ),
            common::example(
                ui,
                "A basic SplitView.",
                ui.row().gap(24).wrap(FlexWrap::Wrap).children((
                    ui.splitview()
                        .w(400)
                        .h(300)
                        .open(s.open)
                        .on_open(Msg::Open)
                        .display(MODE_VALUES[s.mode as usize])
                        .placement(if s.right { SplitViewPanePlacement::Right } else { SplitViewPanePlacement::Left })
                        .openlen(s.open_len)
                        .compactlen(s.compact_len)
                        .children((ui.splitbody().child(content(s, ui)), ui.splitpane().child(pane(s, ui)))),
                    options(s, ui),
                )),
            ),
        ))
        .into()
}
