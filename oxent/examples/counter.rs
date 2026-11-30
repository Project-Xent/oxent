use oxent::{App, ButtonStyle, El, FlexAlign, FontWeight, Ui, Window};

#[derive(Clone)]
enum Msg {
    Inc,
    Dec,
    Reset,
}

#[derive(oxent::Model)]
struct Counter {
    n: i32,
}

impl App for Counter {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Inc => self.n += 1,
            Msg::Dec => self.n -= 1,
            Msg::Reset => self.n = 0,
        }
    }

    fn view<'ui>(&'ui self, ui: &Ui<'ui, Msg>) -> impl Into<El<'ui, Msg>> {
        ui.column().grow(1).gap(16).p(32).items(FlexAlign::Start).children((
            ui.text("Counter").fontsize(28).fontweight(FontWeight::SemiBold),
            ui.text(format!("Value: {}", self.n)).fontsize(20),
            ui.row().gap(8).items(FlexAlign::Center).children((
                ui.button("−").w(48).on_invoke(Msg::Dec),
                ui.button("+").w(48).style(ButtonStyle::Accent).on_invoke(Msg::Inc),
                ui.button("Reset").style(ButtonStyle::Subtle).on_invoke(Msg::Reset),
            )),
        ))
    }
}

oxent::app!(Counter, Counter { n: 0 }, Window { title: "oxent counter", ..Default::default() });
