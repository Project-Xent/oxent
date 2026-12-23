use crate::common;
use oxent::{El, FlexAlign, FontWeight, TabCloseOverlay, TabPage, TabWidthMode, Ui};

const MAX_TABS: usize = 8;

pub struct State {
    ids: Vec<i32>,
    next: i32,
    sel: i32,
}

impl Default for State {
    fn default() -> Self {
        State { ids: vec![1, 2, 3], next: 4, sel: 0 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Select(i32),
    Close(i32),
    Move(i32, i32),
    Add,
}

fn selection_after_close(s: &State, index: usize) -> i32 {
    let count = s.ids.len();
    if count == 1 {
        return -1;
    }
    let sel = s.sel.max(0) as usize;
    if sel > index {
        return s.sel - 1;
    }
    if sel != index {
        return s.sel;
    }
    (if index < count - 1 { index } else { count - 2 }) as i32
}

fn close_tab(s: &mut State, index: usize) {
    if index >= s.ids.len() {
        return;
    }
    let sel = selection_after_close(s, index);
    s.ids.remove(index);
    s.sel = sel;
}

fn selection_after_move(sel: i32, from: i32, to: i32) -> i32 {
    if sel == from {
        return to;
    }
    if from < sel && sel <= to {
        return sel - 1;
    }
    if to <= sel && sel < from {
        return sel + 1;
    }
    sel
}

fn move_tab(s: &mut State, from: usize, to: usize) {
    if from >= s.ids.len() || to >= s.ids.len() {
        return;
    }
    let id = s.ids.remove(from);
    s.ids.insert(to, id);
    s.sel = selection_after_move(s.sel, from as i32, to as i32);
}

fn add_tab(s: &mut State) {
    if s.ids.len() >= MAX_TABS {
        return;
    }
    s.ids.push(s.next);
    s.next += 1;
    s.sel = s.ids.len() as i32 - 1;
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(i) => s.sel = i,
        Msg::Close(i) => close_tab(s, i as usize),
        Msg::Move(from, to) => move_tab(s, from as usize, to as usize),
        Msg::Add => add_tab(s),
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let labels: Vec<String> = s.ids.iter().map(|id| format!("Document {id}")).collect();
    let tabs: Vec<(Option<&str>, &str)> = labels.iter().map(|l| (Some("OpenFile"), l.as_str())).collect();
    let sel = if s.sel >= 0 && (s.sel as usize) < s.ids.len() { s.sel as usize } else { 0 };
    let content = (!s.ids.is_empty()).then(|| {
        ui.column().gap(8).p(16).children((
            ui.text(format!("Document {}", s.ids[sel])).fontsize(20).fontweight(FontWeight::SemiBold),
            ui.text("This page is a function of the model's selection — the same view subtree follows it.")
                .fontsize(13),
        ))
    });
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "TabView",
                "Tabs live in the model: selection, close, and add update the retained control.",
            ),
            common::example(
                ui,
                "A TabView with closable tabs and an add button.",
                ui.tabs()
                    .h(280)
                    .items(&tabs)
                    .sel(sel as i32)
                    .addvisible(true)
                    .on_select(Msg::Select)
                    .on_close(Msg::Close)
                    .on_move(Msg::Move)
                    .on_invoke(Msg::Add)
                    .child(content),
            ),
            common::example(
                ui,
                "Compact width mode, OnHover close buttons, non-closable first tab, reorder disabled.",
                ui.tabs()
                    .h(160)
                    .items([
                        TabPage::new("Pinned").icon("Pin").closable(false),
                        TabPage::new("Alpha").icon("Document"),
                        TabPage::new("Beta").icon("Document"),
                    ])
                    .sel(0)
                    .widthmode(TabWidthMode::Compact)
                    .closeoverlay(TabCloseOverlay::OnHover)
                    .reorder(false)
                    .child(ui.column().p(12).child(ui.text("Compact + OnHover close + Pinned tab"))),
            ),
        ))
        .into()
}
