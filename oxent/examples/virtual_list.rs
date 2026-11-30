use oxent::{App, El, FlexAlign, FontWeight, ListSelMode, Ui, Window};

#[derive(Clone)]
enum Msg {
    Select(i32),
}

#[derive(oxent::Model)]
struct Rows {
    selected: i32,
}

impl App for Rows {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Select(i) => self.selected = i,
        }
    }

    fn view<'ui>(&'ui self, ui: &Ui<'ui, Msg>) -> impl Into<El<'ui, Msg>> {
        let status = match self.selected {
            i if i >= 0 => format!("Selected row: {i}"),
            _ => "Nothing selected yet.".to_owned(),
        };
        ui.column().grow(1).gap(12).p(32).children((
            ui.text("100,000 rows").fontsize(28).fontweight(FontWeight::SemiBold),
            ui.text(status),
            ui.list().grow(1).itemh(40).mode(ListSelMode::Single).sel(self.selected).on_select(Msg::Select).items(
                100_000,
                |ui, i| {
                    ui.row().gap(12).items(FlexAlign::Center).children((
                        ui.text(format!("{i}")).w(72).fontsize(12),
                        ui.text(format!("Item number {i}")).fontsize(14),
                    ))
                },
            ),
        ))
    }
}

oxent::app!(Rows, Rows { selected: -1 }, Window { title: "oxent virtual list", ..Default::default() });
