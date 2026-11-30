use crate::common;
use oxent::{El, FlexAlign, FlexWrap, FontWeight, SplitViewDisplayMode, SplitViewPanePlacement, Ui};

const MODES: [&str; 4] = ["Inline", "CompactInline", "Overlay", "CompactOverlay"];
const MODE_VALUES: [SplitViewDisplayMode; 4] = [
    SplitViewDisplayMode::Inline,
    SplitViewDisplayMode::CompactInline,
    SplitViewDisplayMode::Overlay,
    SplitViewDisplayMode::CompactOverlay,
];

#[derive(Default)]
pub struct State {
    open: bool,
    mode: i32,
    right: bool,
}

#[derive(Clone)]
pub enum Msg {
    Toggle,
    Open(bool),
    Mode(i32),
    Place(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Toggle => s.open = !s.open,
        Msg::Open(b) => s.open = b,
        Msg::Mode(m) => s.mode = m,
        Msg::Place(b) => s.right = b,
    }
}

fn pane_item<'ui>(ui: &Ui<'ui, Msg>, icon: &str, label: &str) -> El<'ui, Msg> {
    ui.row()
        .h(40)
        .items(FlexAlign::Center)
        .children((
            ui.row()
                .w(48)
                .items(FlexAlign::Center)
                .justify(oxent::FlexJustify::Center)
                .child(ui.fonticon(icon).fontsize(16)),
            ui.text(label),
        ))
        .into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let pane = ui.column().gap(4).items(FlexAlign::Stretch).py(8).children((
        pane_item(ui, "Home", "Home"),
        pane_item(ui, "Folder", "Documents"),
        pane_item(ui, "Camera", "Pictures"),
        pane_item(ui, "Settings", "Settings"),
    ));
    let content = ui.column().gap(12).items(FlexAlign::Start).p(16).children((
        ui.button("☰ Toggle pane").on_invoke(Msg::Toggle),
        ui.text("Main content area").fontsize(20).fontweight(FontWeight::SemiBold),
        ui.text(if s.open { "The pane is open." } else { "The pane is collapsed." }).fontsize(13),
    ));
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "SplitView",
                "A collapsible side pane beside main content: Inline and CompactInline push the content; Overlay and CompactOverlay float the pane over it.",
            ),
            ui.row().gap(12).items(FlexAlign::Center).wrap(FlexWrap::Wrap).children((
                ui.combo("Display mode").items(MODES).sel(s.mode).on_select(Msg::Mode),
                ui.checkbox("Pane on right").checked(s.right).on_change(Msg::Place),
            )),
            ui.splitview()
                .h(320)
                .open(s.open)
                .on_open(Msg::Open)
                .display(MODE_VALUES[s.mode as usize])
                .placement(if s.right { SplitViewPanePlacement::Right } else { SplitViewPanePlacement::Left })
                .children((ui.splitbody().child(content), ui.splitpane().child(pane))),
        ))
        .into()
}
