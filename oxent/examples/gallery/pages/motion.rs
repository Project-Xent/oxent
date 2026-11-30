use crate::common;
use oxent::{
    ButtonStyle, ConnectedKind, El, FlexAlign, FlexWrap, FontWeight, MotionOpts, NavTransitionKind, Style,
    ThemeTransitionKind, Ui,
};

const TITLES: [&str; 4] = ["Alpha", "Beta", "Gamma", "Delta"];

const OPACITY: u32 = 1 << 0;
const TRANSLATE_X: u32 = 1 << 1;
const TRANSLATE_Y: u32 = 1 << 2;
const SCALE_X: u32 = 1 << 3;
const SCALE_Y: u32 = 1 << 4;
const ROTATION: u32 = 1 << 5;
const BACKGROUND: u32 = 1 << 6;
const BORDER_COLOR: u32 = 1 << 7;
const CORNER_RADIUS: u32 = 1 << 8;
const TRANSLATE: u32 = TRANSLATE_X | TRANSLATE_Y;
const SCALE: u32 = SCALE_X | SCALE_Y;
const ALL: u32 = 0x1FF;

pub struct State {
    imp_mask: u32,
    imp_step: usize,
    theme_kind: ThemeTransitionKind,
    item_ids: Vec<i32>,
    item_next: i32,
    frame_kind: NavTransitionKind,
    frame_page: usize,
    frame_back: bool,
    conn_kind: ConnectedKind,
    conn_detail: bool,
    reduced_override: i32,
}

impl Default for State {
    fn default() -> Self {
        State {
            imp_mask: ALL,
            imp_step: 0,
            theme_kind: ThemeTransitionKind::Entrance,
            item_ids: vec![1, 2, 3],
            item_next: 4,
            frame_kind: NavTransitionKind::SlideRight,
            frame_page: 0,
            frame_back: false,
            conn_kind: ConnectedKind::Gravity,
            conn_detail: false,
            reduced_override: -1,
        }
    }
}

#[derive(Clone)]
pub enum Msg {
    ImpMask(u32),
    ImpState(usize),
    ThemeKind(ThemeTransitionKind),
    ItemAdd,
    ItemRemove,
    ItemShuffle,
    FrameKind(NavTransitionKind),
    FrameStep(i32),
    ConnKind(ConnectedKind),
    ConnToggle,
    Reduced(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::ImpMask(m) => s.imp_mask ^= m,
        Msg::ImpState(step) => s.imp_step = step,
        Msg::ThemeKind(k) => s.theme_kind = k,
        Msg::ItemAdd => {
            if s.item_ids.len() < 8 {
                s.item_ids.push(s.item_next);
                s.item_next += 1;
            }
        }
        Msg::ItemRemove => {
            s.item_ids.pop();
        }
        Msg::ItemShuffle => {
            if s.item_ids.len() >= 2 {
                s.item_ids.rotate_left(1);
            }
        }
        Msg::FrameKind(k) => s.frame_kind = k,
        Msg::FrameStep(delta) => {
            s.frame_back = delta < 0;
            s.frame_page = (s.frame_page + if delta < 0 { 3 } else { 1 }) % 4;
        }
        Msg::ConnKind(k) => s.conn_kind = k,
        Msg::ConnToggle => s.conn_detail = !s.conn_detail,
        Msg::Reduced(v) => {
            s.reduced_override = v;
            oxent::set_animations(v);
        }
    }
}

fn pill<'ui>(ui: &Ui<'ui, Msg>, label: &str, active: bool, msg: Msg) -> El<'ui, Msg> {
    let style = if active { ButtonStyle::Accent } else { ButtonStyle::Standard };
    ui.button(label).style(style).on_invoke(msg).into()
}

fn rgba(r: u32, g: u32, b: u32, a: u32) -> u32 {
    (r << 24) | (g << 16) | (b << 8) | a
}

fn implicit_style(step: usize) -> Style {
    match step {
        1 => Style {
            opacity: Some(0.72),
            tx: Some(110.0),
            ty: Some(0.0),
            sx: Some(1.12),
            sy: Some(1.12),
            rot: Some(0.0),
            bg: Some(rgba(0xC2, 0x39, 0xB3, 0xCC)),
            border: Some(rgba(0xFF, 0x8C, 0x00, 0xFF)),
            radius: Some(18.0),
            ..Default::default()
        },
        2 => Style {
            opacity: Some(0.95),
            tx: Some(210.0),
            ty: Some(8.0),
            sx: Some(0.92),
            sy: Some(0.92),
            rot: Some(8.0),
            bg: Some(rgba(0x00, 0x82, 0x72, 0xD8)),
            border: Some(rgba(0x50, 0xE6, 0xFF, 0xFF)),
            radius: Some(28.0),
            ..Default::default()
        },
        _ => Style {
            opacity: Some(1.0),
            tx: Some(0.0),
            ty: Some(0.0),
            sx: Some(1.0),
            sy: Some(1.0),
            rot: Some(0.0),
            bg: Some(rgba(0x00, 0x78, 0xD4, 0xCC)),
            border: Some(rgba(0x60, 0xCD, 0xFF, 0xFF)),
            radius: Some(8.0),
            ..Default::default()
        },
    }
}

fn implicit_section<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let masks = ui.row().gap(6).wrap(FlexWrap::Wrap).children((
        pill(ui, "Opacity", s.imp_mask & OPACITY != 0, Msg::ImpMask(OPACITY)),
        pill(ui, "Translate", s.imp_mask & TRANSLATE_X != 0, Msg::ImpMask(TRANSLATE)),
        pill(ui, "Scale", s.imp_mask & SCALE_X != 0, Msg::ImpMask(SCALE)),
        pill(ui, "Rotation", s.imp_mask & ROTATION != 0, Msg::ImpMask(ROTATION)),
        pill(ui, "Brush", s.imp_mask & BACKGROUND != 0, Msg::ImpMask(BACKGROUND | BORDER_COLOR)),
        pill(ui, "Radius", s.imp_mask & CORNER_RADIUS != 0, Msg::ImpMask(CORNER_RADIUS)),
    ));
    let targets = ui.row().gap(8).children((
        pill(ui, "State A", s.imp_step == 0, Msg::ImpState(0)),
        pill(ui, "State B", s.imp_step == 1, Msg::ImpState(1)),
        pill(ui, "State C", s.imp_step == 2, Msg::ImpState(2)),
    ));
    let target = oxent::motion(
        oxent::styled(
            ui.card()
                .w(180)
                .h(64)
                .px(14)
                .py(10)
                .items(FlexAlign::Center)
                .child(ui.text("Implicit Target").fontsize(13).fontweight(FontWeight::SemiBold)),
            implicit_style(s.imp_step),
        ),
        MotionOpts { implicit_mask: s.imp_mask, ..Default::default() },
    );
    common::example(
        ui,
        "Implicit Property Transitions (click states rapidly to verify mid-flight retargeting)",
        ui.column().gap(10).children((masks, targets, target)),
    )
}

fn enter_exit_section<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    use ThemeTransitionKind as T;
    let modes = ui.row().gap(6).wrap(FlexWrap::Wrap).children((
        pill(ui, "Entrance", s.theme_kind == T::Entrance, Msg::ThemeKind(T::Entrance)),
        pill(ui, "AddDelete", s.theme_kind == T::AddDelete, Msg::ThemeKind(T::AddDelete)),
        pill(ui, "Content", s.theme_kind == T::Content, Msg::ThemeKind(T::Content)),
        pill(ui, "Reorder", s.theme_kind == T::Reorder, Msg::ThemeKind(T::Reorder)),
        pill(ui, "Popup", s.theme_kind == T::Popup, Msg::ThemeKind(T::Popup)),
    ));
    let actions = ui.row().gap(8).children((
        ui.button("Add item").on_invoke(Msg::ItemAdd),
        ui.button("Remove last").on_invoke(Msg::ItemRemove),
        ui.button("Shift order").on_invoke(Msg::ItemShuffle),
    ));
    let items: Vec<El<'ui, Msg>> = s
        .item_ids
        .iter()
        .map(|id| {
            oxent::motion(
                ui.card()
                    .key(format!("motion-item-{id}"))
                    .px(12)
                    .py(8)
                    .child(ui.text(format!("Item #{id}")).fontsize(13)),
                MotionOpts { enter_exit: Some(s.theme_kind as u32), ..Default::default() },
            )
        })
        .collect();
    common::example(
        ui,
        "Enter, Exit & Reorder Theme Transitions (with PVL stagger & unloading ghost storage)",
        ui.column().gap(10).children((modes, actions, ui.row().gap(8).wrap(FlexWrap::Wrap).children(items))),
    )
}

fn frame_section<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    use NavTransitionKind as N;
    let kinds = ui.row().gap(6).wrap(FlexWrap::Wrap).children((
        pill(ui, "Entrance", s.frame_kind == N::Entrance, Msg::FrameKind(N::Entrance)),
        pill(ui, "SlideRight", s.frame_kind == N::SlideRight, Msg::FrameKind(N::SlideRight)),
        pill(ui, "SlideLeft", s.frame_kind == N::SlideLeft, Msg::FrameKind(N::SlideLeft)),
        pill(ui, "SlideBottom", s.frame_kind == N::SlideBottom, Msg::FrameKind(N::SlideBottom)),
        pill(ui, "DrillIn", s.frame_kind == N::DrillIn, Msg::FrameKind(N::DrillIn)),
        pill(ui, "Suppress", s.frame_kind == N::Suppress, Msg::FrameKind(N::Suppress)),
    ));
    let nav = ui.row().gap(8).children((
        ui.button("Back").on_invoke(Msg::FrameStep(-1)),
        ui.button("Next page").style(ButtonStyle::Accent).on_invoke(Msg::FrameStep(1)),
    ));
    let idx = s.frame_page & 3;
    let subpage = ui.card().key(format!("sub-{idx}")).gap(4).px(16).py(14).children((
        ui.text(format!("Subpage {}", TITLES[idx])).fontsize(16).fontweight(FontWeight::SemiBold),
        ui.text(if s.frame_back { "Direction: Back" } else { "Direction: Forward" }).fontsize(12),
    ));
    let frame = ui
        .frame()
        .w(480)
        .h(90)
        .transition(s.frame_kind)
        .is_back(s.frame_back)
        .page_key(idx as i32 + 1)
        .child(subpage);
    common::example(
        ui,
        "Frame NavigationTransitionInfo (all 6 WinUI transition kinds & Back direction)",
        ui.column().gap(10).children((kinds, nav, frame)),
    )
}

fn connected_section<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    use ConnectedKind as C;
    let modes = ui.row().key("conn-modes").gap(6).children((
        pill(ui, "Gravity", s.conn_kind == C::Gravity, Msg::ConnKind(C::Gravity)),
        pill(ui, "Direct", s.conn_kind == C::Direct, Msg::ConnKind(C::Direct)),
        pill(ui, "Basic", s.conn_kind == C::Basic, Msg::ConnKind(C::Basic)),
        ui.button(if s.conn_detail { "Collapse" } else { "Expand detail" })
            .style(ButtonStyle::Accent)
            .on_invoke(Msg::ConnToggle),
    ));
    let (w, h) = if s.conn_detail { (200, 100) } else { (96, 64) };
    let hero = oxent::connected(
        oxent::styled(
            ui.card()
                .w(w)
                .h(h)
                .px(12)
                .py(10)
                .child(ui.text("Hero").fontsize(13).fontweight(FontWeight::SemiBold)),
            Style { bg: Some(rgba(0x00, 0x78, 0xD4, 0xE0)), radius: Some(10.0), ..Default::default() },
        ),
        "motion-hero",
        s.conn_kind as u32,
    );
    let content = if s.conn_detail {
        ui.row().key("conn-detail").gap(24).py(18).items(FlexAlign::Center).children((
            oxent::connected_coord(
                ui.column().w(220).gap(4).children((
                    ui.text("Coordinated Details").fontsize(15).fontweight(FontWeight::SemiBold),
                    ui.text("Flies along alongside the hero element").fontsize(12),
                )),
                "motion-hero",
            ),
            hero,
        ))
    } else {
        ui.row().key("conn-thumb").gap(16).py(18).items(FlexAlign::Center).children((
            hero,
            ui.text("Thumbnail state - select a mode and click Expand detail").fontsize(12),
        ))
    };
    common::example(
        ui,
        "Connected Animation (Gravity dip & shadow, Direct, Basic + coordinated elements)",
        ui.column().gap(10).children((modes, content)),
    )
}

fn reduced_section<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let enabled = oxent::animations_enabled();
    common::example(
        ui,
        "Reduced Motion (UISettings.AnimationsEnabled)",
        ui.row().gap(8).items(FlexAlign::Center).children((
            pill(ui, "System", s.reduced_override < 0, Msg::Reduced(-1)),
            pill(ui, "Force Off", s.reduced_override == 0, Msg::Reduced(0)),
            pill(ui, "Force On", s.reduced_override == 1, Msg::Reduced(1)),
            common::output(ui, if enabled { "Active: Enabled" } else { "Active: Reduced Motion (Disabled)" }),
        )),
    )
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "Motion",
                "Implicit property transitions, enter/exit/reorder theme transitions, Frame NavigationTransitionInfo, ConnectedAnimation, and UISettings.AnimationsEnabled.",
            ),
            implicit_section(s, ui),
            enter_exit_section(s, ui),
            frame_section(s, ui),
            connected_section(s, ui),
            reduced_section(s, ui),
        ))
        .into()
}
