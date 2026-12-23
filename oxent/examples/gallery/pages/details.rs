use crate::common;
use oxent::{El, FlexAlign, FlexWrap, MenuItemKind, SortDirection, TextAlign, Ui};

const COLS: usize = 4;
const CELL_PAD: f32 = 8.0;
const HEADERS: [&str; COLS] = ["Name", "Date modified", "Type", "Size"];

struct Row {
    cells: [&'static str; COLS],
    size: i64,
}

const DATA: [Row; 12] = [
    Row { cells: ["Assets", "2026/10/02 14:21", "File folder", ""], size: -1 },
    Row { cells: ["Builds", "2026/11/12 09:03", "File folder", ""], size: -1 },
    Row { cells: ["design-notes.md", "2026/11/14 22:47", "Markdown Source", "18 KB"], size: 18 },
    Row { cells: ["gallery.png", "2026/09/30 11:15", "PNG File", "412 KB"], size: 412 },
    Row { cells: ["installer.exe", "2026/11/15 08:30", "Application", "818 KB"], size: 818 },
    Row { cells: ["LICENSE", "2026/08/14 10:00", "File", "1 KB"], size: 1 },
    Row { cells: ["notes.txt", "2026/07/21 16:42", "Text Document", "3 KB"], size: 3 },
    Row { cells: ["palette.json", "2026/10/18 13:05", "JSON Source File", "6 KB"], size: 6 },
    Row { cells: ["release.zip", "2026/11/14 23:59", "Compressed Folder", "1,154 KB"], size: 1154 },
    Row { cells: ["roadmap.docx", "2026/06/02 09:12", "Microsoft Word Doc", "54 KB"], size: 54 },
    Row { cells: ["screenshot-2.png", "2026/11/01 20:40", "PNG File", "980 KB"], size: 980 },
    Row { cells: ["theme.xaml", "2026/05/11 18:27", "XAML File", "22 KB"], size: 22 },
];

pub struct State {
    sort: usize,
    desc: bool,
    order: [usize; COLS],
    widths: [f32; COLS],
    scroll_x: f32,
    ctx_act: &'static str,
    ctx_name: &'static str,
    hidden: [bool; COLS],
}

impl Default for State {
    fn default() -> Self {
        State {
            sort: 0,
            desc: false,
            order: [0, 1, 2, 3],
            widths: [340.0, 280.0, 240.0, 200.0],
            scroll_x: 0.0,
            ctx_act: "",
            ctx_name: "",
            hidden: [false; COLS],
        }
    }
}

#[derive(Clone)]
pub enum Msg {
    Sort(usize),
    Resize(usize, f32),
    Fit(usize),
    Reorder(usize, i32),
    Scroll(f32),
    Ctx(&'static str, &'static str),
    ToggleCol(usize),
    FitAll,
}

fn fit_width(col: usize) -> f32 {
    let longest = DATA.iter().map(|r| r.cells[col].len()).chain([HEADERS[col].len()]).max().unwrap_or(0);
    longest as f32 * 7.0 + 36.0 + 12.0
}

fn visible(s: &State) -> impl Iterator<Item = usize> {
    s.order.into_iter().filter(|c| !s.hidden[*c])
}

fn reorder(s: &mut State, col: usize, to: i32) {
    let Some(target) = usize::try_from(to).ok().and_then(|to| visible(s).nth(to)) else { return };
    let at = s.order.iter().position(|c| *c == target).unwrap_or(0);
    let mut order: Vec<usize> = s.order.iter().copied().filter(|c| *c != col).collect();
    order.insert(at, col);
    s.order.copy_from_slice(&order);
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Sort(col) => {
            s.desc = if s.sort == col { !s.desc } else { false };
            s.sort = col;
        }
        Msg::Resize(col, w) => s.widths[col] = w,
        Msg::Fit(col) => s.widths[col] = fit_width(col),
        Msg::Reorder(col, to) => reorder(s, col, to),
        Msg::Scroll(x) => s.scroll_x = x,
        Msg::Ctx(act, name) => {
            s.ctx_act = act;
            s.ctx_name = name;
        }
        Msg::ToggleCol(col) => s.hidden[col] = !s.hidden[col],
        Msg::FitAll => {
            for col in 0..COLS {
                if !s.hidden[col] {
                    s.widths[col] = fit_width(col);
                }
            }
        }
    }
}

fn sorted_rows(s: &State) -> Vec<usize> {
    let mut rows: Vec<usize> = (0..DATA.len()).collect();
    rows.sort_by(|&a, &b| {
        let ord = if s.sort == 3 { DATA[a].size.cmp(&DATA[b].size) } else { DATA[a].cells[s.sort].cmp(DATA[b].cells[s.sort]) };
        if s.desc { ord.reverse() } else { ord }
    });
    rows
}

fn align(col: usize) -> TextAlign {
    if col == 3 { TextAlign::Right } else { TextAlign::Left }
}

fn column_menu<'ui>(ui: &Ui<'ui, Msg>, s: &State) -> impl oxent::Kids<'ui, Msg> {
    let toggles = [1, 2, 3].map(|col| {
        ui.menuitem(HEADERS[col]).menukind(MenuItemKind::Toggle).checked(!s.hidden[col]).on_invoke(Msg::ToggleCol(col))
    });
    (toggles, ui.menusep(), ui.menuitem("Size all columns to fit").icon("AutoEnhanceOn").on_invoke(Msg::FitAll))
}

fn toolbar<'ui>(ui: &Ui<'ui, Msg>, s: &State) -> El<'ui, Msg> {
    let boxes =
        [1, 2, 3].map(|col| ui.checkbox(HEADERS[col]).checked(!s.hidden[col]).on_change(move |_| Msg::ToggleCol(col)));
    ui.row()
        .gap(12)
        .items(FlexAlign::Center)
        .wrap(FlexWrap::Wrap)
        .children((boxes, ui.button("Size all to fit").on_invoke(Msg::FitAll)))
        .into()
}

fn column<'ui>(ui: &Ui<'ui, Msg>, s: &State, col: usize) -> El<'ui, Msg> {
    let dir = if s.sort != col {
        SortDirection::None
    } else if s.desc {
        SortDirection::Descending
    } else {
        SortDirection::Ascending
    };
    ui.colitem(HEADERS[col])
        .w(s.widths[col])
        .minw(80)
        .maxw(480)
        .textalign(align(col))
        .sort(dir)
        .on_invoke(Msg::Sort(col))
        .on_resize(move |w| Msg::Resize(col, w))
        .on_fit(Msg::Fit(col))
        .on_reorder(move |to| Msg::Reorder(col, to))
        .into()
}

fn details_row<'ui>(ui: &Ui<'ui, Msg>, s: &State, rows: &[usize], index: usize) -> El<'ui, Msg> {
    let row_idx = rows[index];
    let name = DATA[row_idx].cells[0];
    let cells: Vec<El<'ui, Msg>> = visible(s)
        .map(|col| {
            ui.text(DATA[row_idx].cells[col])
                .w(s.widths[col] - 2.0 * CELL_PAD)
                .mx(CELL_PAD)
                .textalign(align(col))
                .fontsize(if col > 0 { 12 } else { 14 })
                .textwrap(false)
                .trim(oxent::TextTrim::Char)
                .into()
        })
        .collect();
    ui.row()
        .items(FlexAlign::Center)
        .children(cells)
        .context_menu((
            ui.menuitem("Open item").icon("OpenInNewWindow").on_invoke(Msg::Ctx("Open", name)),
            ui.menuitem("Copy name").icon("Copy").on_invoke(Msg::Ctx("Copy", name)),
            ui.menusep(),
            ui.menuitem("Properties").icon("Info").on_invoke(Msg::Ctx("Properties", name)),
        ))
        .into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let rows = sorted_rows(s);
    let heads: Vec<El<'ui, Msg>> = visible(s).map(|col| column(ui, s, col)).collect();
    let total_w: f32 = visible(s).map(|col| s.widths[col]).sum();
    let header = ui.colheader().x(s.scroll_x).on_scroll(|p| Msg::Scroll(p.x)).ml(16).mr(12).context_menu(column_menu(ui, s)).children(heads);
    let count = rows.len();
    let list = ui
        .list()
        .h(380)
        .itemh(36)
        .contentw(total_w + 28.0)
        .x(s.scroll_x)
        .y(f32::NAN)
        .on_scroll(|p| Msg::Scroll(p.x))
        .items(count, move |ui, i| details_row(ui, s, &rows, i));
    let status = if s.ctx_act.is_empty() {
        format!(
            "Scroll X: {:.0} px | Right-click header to toggle columns, Tab to splitter or Alt+Left/Right to reorder",
            s.scroll_x
        )
    } else {
        format!("Scroll X: {:.0} px | Context menu: {} \"{}\"", s.scroll_x, s.ctx_act, s.ctx_name)
    };
    let table = ui
        .column()
        .gap(8)
        .items(FlexAlign::Stretch)
        .context_menu((
            ui.menuitem("Reset sort").icon("Sort").on_invoke(Msg::Sort(0)),
            ui.menuitem("Size all to fit").icon("AutoEnhanceOn").on_invoke(Msg::FitAll),
        ))
        .children((
            toolbar(ui, s),
            ui.column().items(FlexAlign::Stretch).children((header, list)),
            ui.text(status).fontsize(12),
        ));
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "Details header", "File Explorer's column header over a virtualized list, horizontally synced."),
            common::example(
                ui,
                "Click to sort, drag/double-click/keyboard splitter to resize, drag or Alt+Left/Right to reorder.",
                table,
            ),
        ))
        .into()
}
