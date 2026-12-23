use crate::common;
use oxent::{El, FlexAlign, TreeNode, Ui};

pub struct State {
    sel: i32,
    invoke: i32,
    docs_expanded: bool,
    pictures_expanded: bool,
    lazy_loaded: bool,
    lazy_expanded: bool,
}

impl Default for State {
    fn default() -> Self {
        State {
            sel: 0,
            invoke: -1,
            docs_expanded: true,
            pictures_expanded: false,
            lazy_loaded: false,
            lazy_expanded: false,
        }
    }
}

#[derive(Clone)]
pub enum Msg {
    Select(i32, bool),
    Invoke(i32),
    Expand(i32, bool),
    LazyExpand(i32, bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Select(i, _) => s.sel = i.max(0),
        Msg::Invoke(i) => s.invoke = i,
        Msg::Expand(0, expanded) => s.docs_expanded = expanded,
        Msg::Expand(i, expanded) => {
            let pictures = if s.docs_expanded { 3 } else { 1 };
            if i == pictures {
                s.pictures_expanded = expanded;
            }
        }
        Msg::LazyExpand(0, expanded) => {
            s.lazy_loaded |= expanded;
            s.lazy_expanded = expanded;
        }
        Msg::LazyExpand(..) => {}
    }
}

fn lazy_folder(s: &State) -> TreeNode {
    if s.lazy_loaded {
        return TreeNode::new("Lazy Folder (Loaded)")
            .icon("Folder")
            .expanded(s.lazy_expanded)
            .children(vec![TreeNode::new("Loaded A"), TreeNode::new("Loaded B")]);
    }
    TreeNode::new("Lazy Folder (Click chevron)").icon("Folder").expanded(s.lazy_expanded).unrealized(true)
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let sel = if s.sel > 0 { format!("Selected flat row: {}", s.sel - 1) } else { "Nothing selected.".to_owned() };
    let inv = if s.invoke >= 0 { format!("Last invoked: {}", s.invoke) } else { "Double-click a row to invoke.".to_owned() };
    let roots = [
        TreeNode::new("Documents")
            .icon("Folder")
            .expanded(s.docs_expanded)
            .children(vec![TreeNode::new("Proposal.docx"), TreeNode::new("Budget.xlsx")]),
        TreeNode::new("Pictures")
            .icon("Pictures")
            .expanded(s.pictures_expanded)
            .children(vec![TreeNode::new("Vacation"), TreeNode::new("Screenshots")]),
        TreeNode::new("Music").icon("MusicNote"),
    ];
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "TreeView",
                "Hierarchical data flattened into a virtualized list. Chevron toggles expand; row selects and invokes.",
            ),
            common::example(
                ui,
                "Sample folder tree.",
                ui.column().gap(12).items(FlexAlign::Stretch).children((
                    ui.tree()
                        .h(280)
                        .items(&roots)
                        .sel(s.sel)
                        .on_select(Msg::Select)
                        .on_invoke(Msg::Invoke)
                        .on_expand(Msg::Expand),
                    ui.text(sel).fontsize(13),
                    ui.text(inv).fontsize(13),
                )),
            ),
            common::example(
                ui,
                "Custom glyphs (+/-) and HasUnrealizedChildren lazy loading on expand.",
                ui.tree()
                    .h(140)
                    .items(&[lazy_folder(s)])
                    .expandedglyph("-")
                    .collapsedglyph("+")
                    .on_expand(Msg::LazyExpand),
            ),
        ))
        .into()
}
