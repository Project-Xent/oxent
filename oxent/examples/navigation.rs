use oxent::{App, ButtonStyle, El, FlexAlign, FontWeight, NavKind, NavTitleBar, Ui, Window};

#[derive(Clone)]
enum Msg {
    Page(i32),
    View(i32),
    Fruit(String),
    Counter(Step),
}

#[derive(Clone)]
enum Step {
    Up,
    Down,
}

struct Nav {
    page: i32,
    view: i32,
    fruit: String,
    count: i32,
}

const TITLES: [&str; 4] = ["Home", "Library", "", "About"];

fn counter<'ui>(ui: &Ui<'ui, Step>, count: i32) -> El<'ui, Step> {
    ui.row()
        .gap(8)
        .items(FlexAlign::Center)
        .children((
            ui.button("−").w(40).on_invoke(Step::Down),
            ui.text(format!("{count}")).w(40),
            ui.button("+").w(40).style(ButtonStyle::Accent).on_invoke(Step::Up),
        ))
        .into()
}

impl App for Nav {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Page(i) => self.page = i,
            Msg::View(i) => self.view = i,
            Msg::Fruit(text) => self.fruit = text,
            Msg::Counter(Step::Up) => self.count += 1,
            Msg::Counter(Step::Down) => self.count -= 1,
        }
    }

    fn view<'ui>(&'ui self, ui: &Ui<'ui, Msg>) -> impl Into<El<'ui, Msg>> {
        let page = ui.column().grow(1).gap(16).px(36).py(28).children((
            ui.text(TITLES.get(self.page as usize).copied().unwrap_or(""))
                .fontsize(28)
                .fontweight(FontWeight::SemiBold),
            ui.selector()
                .items(&[(Some("List"), "List", false), (Some("Edit"), "Grid", false), (None, "Disabled", true)])
                .sel(self.view)
                .on_select(Msg::View),
            ui.suggest("Fruit")
                .focus(0)
                .w(280)
                .text(&self.fruit)
                .items(["apple", "banana", "cherry"])
                .on_change(Msg::Fruit),
            ui.map(Msg::Counter, |ui| counter(ui, self.count)),
            ui.memo("footer", (), |ui| ui.text("Built with oxent").fontsize(12).into()),
        ));
        ui.nav()
            .items(&[
                (NavKind::Item, Some("Home"), Some("Home")),
                (NavKind::Item, Some("List"), Some("Library")),
                (NavKind::Separator, None, None),
                (NavKind::Footer, Some("Help"), Some("About")),
            ])
            .window_titlebar(NavTitleBar::Tall)
            .app_title("oxent navigation")
            .sel(self.page)
            .grow(1)
            .on_select(Msg::Page)
            .child(page)
    }
}

fn main() {
    let app = Nav { page: 0, view: 0, fruit: String::new(), count: 0 };
    std::process::exit(oxent::run(Window { title: "oxent navigation", ..Default::default() }, app));
}
