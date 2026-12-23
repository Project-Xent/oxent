#![windows_subsystem = "windows"]

mod assets;
mod backdrop;
mod common;
mod gallery_pages;
mod pages;

use gallery_pages::{ENTRIES, Page};
use oxent::{App, Direction, El, FlexAlign, NavBackButton, NavPaneMode, NavTitleBar, Ui, Window};

#[derive(Clone)]
pub enum Msg {
    Nav(i32),
    SearchText(String),
    SearchQuery(String),
    Rtl(bool),
    TopNav(bool),
    Page(pages::PageMsg),
}

struct Gallery {
    page: Page,
    prev: Page,
    query: String,
    rtl: bool,
    top_nav: bool,
    pages: pages::Pages,
    nav_items: Vec<common::NavItem>,
}

impl Gallery {
    fn go(&mut self, page: Page) {
        if page != self.page {
            if self.page == Page::Textbox {
                pages::textbox::leave(&mut self.pages.textbox);
            }
            self.prev = self.page;
            self.page = page;
        }
    }

    fn page_view<'ui>(&'ui self, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
        if common::is_category(self.page) {
            return common::category(ui, self.page);
        }
        if self.page == Page::Settings {
            return pages::settings::view(ui, self.rtl, self.top_nav);
        }
        pages::view(&self.pages, ui, self.page).unwrap_or_else(|| pages::home::view(ui))
    }

    fn search<'ui>(&'ui self, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
        ui.navslot()
            .key("control-search")
            .slot(oxent::NavSlot::Search)
            .child(
                ui.suggest("Search controls")
                    .text(&self.query)
                    .items(common::search(&self.query))
                    .icon("Search")
                    .on_change(Msg::SearchText)
                    .on_query(|text, _| Msg::SearchQuery(text)),
            )
            .into()
    }
}

impl App for Gallery {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Nav(i) => self.go(ENTRIES[i as usize].page),
            Msg::SearchText(t) => self.query = t,
            Msg::SearchQuery(t) => {
                if let Some(page) = common::find(&t) {
                    self.go(page);
                    self.query.clear();
                }
            }
            Msg::Rtl(v) => self.rtl = v,
            Msg::TopNav(v) => self.top_nav = v,
            Msg::Page(m) => pages::update(&mut self.pages, m),
        }
    }

    fn view<'ui>(&'ui self, ui: &Ui<'ui, Msg>) -> impl Into<El<'ui, Msg>> {
        let mode = if self.top_nav { NavPaneMode::Top } else { NavPaneMode::Auto };
        let transition = oxent::nav_transition(self.prev as i32, self.page as i32, mode);
        let page = ui
            .scroll()
            .key(self.page as i32)
            .grow(1)
            .fill(true)
            .items(FlexAlign::Stretch)
            .child(ui.column().px(36).py(28).items(FlexAlign::Stretch).fill(true).child(self.page_view(ui)));
        let body =
            ui.frame().key("page-frame").grow(1).transition(transition).page_key(self.page as i32 + 1).child(page);
        let shell = ui
            .nav()
            .items(&self.nav_items)
            .sel(self.page as i32)
            .display(mode)
            .window_titlebar(NavTitleBar::Tall)
            .back_button(NavBackButton::Collapsed)
            .app_title("FluXent Gallery")
            .settings_visible(false)
            .grow(1)
            .on_select(Msg::Nav)
            .children((self.search(ui), body));
        ui.column()
            .grow(1)
            .items(FlexAlign::Stretch)
            .flow(if self.rtl { Direction::Rtl } else { Direction::Ltr })
            .child(shell)
    }
}

fn main() {
    let saved = backdrop::load();
    let mut pages = pages::Pages::default();
    pages.materials.current = saved;

    let app = Gallery {
        page: Page::Home,
        prev: Page::Home,
        query: String::new(),
        rtl: false,
        top_nav: false,
        pages,
        nav_items: common::nav_items(),
    };
    let window = Window {
        title: "FluXent Gallery (Rust)",
        width: 1100,
        height: 760,
        backdrop: backdrop::from_index(saved),
        ..Default::default()
    };
    std::process::exit(oxent::run(window, app));
}
