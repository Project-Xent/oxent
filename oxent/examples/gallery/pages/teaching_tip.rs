use crate::common;
use oxent::{El, FlexAlign, FontWeight, Style, TeachTipHeroPlacement, TipSlot, Ui};

const HEROES: [(TeachTipHeroPlacement, &str); 3] = [
    (TeachTipHeroPlacement::Auto, "Auto"),
    (TeachTipHeroPlacement::Top, "Top"),
    (TeachTipHeroPlacement::Bottom, "Bottom"),
];

pub struct State {
    open: bool,
    actions: i32,
    reason: i32,
    hero: usize,
    unconstrained: bool,
}

impl Default for State {
    fn default() -> Self {
        State { open: false, actions: 0, reason: -1, hero: 0, unconstrained: false }
    }
}

#[derive(Clone)]
pub enum Msg {
    Toggle,
    Action,
    Close(i32),
    Hero,
    Unconstrain(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Toggle => s.open = !s.open,
        Msg::Action => s.actions += 1,
        Msg::Close(r) => {
            s.open = false;
            s.reason = r;
        }
        Msg::Hero => s.hero = (s.hero + 1) % HEROES.len(),
        Msg::Unconstrain(v) => s.unconstrained = v,
    }
}

fn hero_banner<'ui>(ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let banner = ui
        .column()
        .p(12)
        .items(FlexAlign::Center)
        .child(ui.text("HERO BANNER").fontsize(12).fontweight(FontWeight::SemiBold));
    ui.navslot()
        .key("hero")
        .tipslot(TipSlot::Hero)
        .child(oxent::styled(banner, Style { bg: Some(0x0078_D433), ..Default::default() }))
        .into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "TeachingTip",
                "A lightweight teaching surface with subtitle, action, and close affordances.",
            ),
            common::example(
                ui,
                "TeachingTip with HeroContent, custom Content, and ShouldConstrainToRootBounds.",
                common::demo(
                    ui,
                    ui.column().gap(8).children((
                        ui.row().gap(8).children((
                            ui.button(if s.open { "Hide tip" } else { "Show tip" }).on_invoke(Msg::Toggle),
                            ui.button(format!("Hero: {}", HEROES[s.hero].1)).on_invoke(Msg::Hero),
                        )),
                        ui.checkbox("Unconstrained to window bounds")
                            .checked(s.unconstrained)
                            .on_change(Msg::Unconstrain),
                    )),
                    if s.open { "Tip is open." } else { "Tip is closed." },
                ),
            ),
            ui.teachtip("Welcome to FluXent")
                .open(s.open)
                .subtitle("Explore the WinUI 3 control gallery.")
                .icon("Lightbulb")
                .action("Got it")
                .actionaccent(true)
                .untargeted(true)
                .on_invoke(Msg::Action)
                .on_close(Msg::Close)
                .constrain(!s.unconstrained)
                .heroplacement(HEROES[s.hero].0)
                .children((
                    hero_banner(ui),
                    ui.text("Custom body content inside MainContentPresenter.").fontsize(12),
                )),
            common::example(
                ui,
                "Tip events.",
                common::card(
                    ui,
                    ui.text(format!("Action clicks: {}. Last close reason: {}.", s.actions, s.reason)).fontsize(13),
                ),
            ),
        ))
        .into()
}
