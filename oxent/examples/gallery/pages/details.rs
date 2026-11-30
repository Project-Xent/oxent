use crate::common;
use oxent::{El, FlexAlign, SortDirection, Ui};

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
}

impl Default for State {
    fn default() -> Self {
        State { sort: 0, desc: false, order: [0, 1, 2, 3], widths: [260.0, 200.0, 160.0, 120.0] }
    }
}

#[derive(Clone)]
pub enum Msg {
    Sort(usize),
    Resize(usize, f32),
    Fit(usize),
    Reorder(usize, i32),
}

fn fit_width(col: usize) -> f32 {
    let longest = DATA.iter().map(|r| r.cells[col].len()).chain([HEADERS[col].len()]).max().unwrap_or(0);
    longest as f32 * 7.0 + 36.0 + 12.0
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Sort(col) => {
            s.desc = if s.sort == col { !s.desc } else { false };
            s.sort = col;
        }
        Msg::Resize(col, w) => s.widths[col] = w,
        Msg::Fit(col) => s.widths[col] = fit_width(col),
        Msg::Reorder(col, to) => {
            let Some(from) = s.order.iter().position(|c| *c == col) else { return };
            if to < 0 || to as usize >= COLS {
                return;
            }
            let mut order: Vec<usize> = s.order.iter().copied().filter(|c| *c != col).collect();
            order.insert(to as usize, col);
            let _ = from;
            s.order.copy_from_slice(&order);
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
        .sort(dir)
        .on_invoke(Msg::Sort(col))
        .on_resize(move |w| Msg::Resize(col, w))
        .on_fit(Msg::Fit(col))
        .on_reorder(move |to| Msg::Reorder(col, to))
        .into()
}

fn details_row<'ui>(ui: &Ui<'ui, Msg>, s: &State, rows: &[usize], index: usize) -> El<'ui, Msg> {
    let cells: Vec<El<'ui, Msg>> = s
        .order
        .iter()
        .map(|&col| {
            ui.text(DATA[rows[index]].cells[col])
                .w(s.widths[col] - CELL_PAD)
                .ml(CELL_PAD)
                .fontsize(if col > 0 { 12 } else { 14 })
                .textwrap(false)
                .trim(oxent::TextTrim::Char)
                .into()
        })
        .collect();
    ui.row().items(FlexAlign::Center).children(cells).into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let rows = sorted_rows(s);
    let heads: Vec<El<'ui, Msg>> = s.order.iter().map(|&col| column(ui, s, col)).collect();
    let header = ui.row().padding(16, 0, 12, 0).fill(false).child(ui.colheader().children(heads));
    let count = rows.len();
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "Details header", "File Explorer's column header over a list, as Files builds it."),
            common::example(
                ui,
                "Click a header to sort, drag a divider to resize, double-click it to fit, drag a header to reorder.",
                ui.list().h(420).itemh(36).child(header).items(count, move |ui, i| details_row(ui, s, &rows, i)),
            ),
        ))
        .into()
}
