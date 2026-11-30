use crate::common;
use oxent::{El, FlexAlign, Ui};

pub struct State {
    open: bool,
    actions: i32,
    reason: i32,
}

impl Default for State {
    fn default() -> Self {
        State { open: false, actions: 0, reason: -1 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Toggle,
    Action,
    Close(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Toggle => s.open = !s.open,
        Msg::Action => s.actions += 1,
        Msg::Close(r) => {
            s.open = false;
            s.reason = r;
        }
    }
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
                "Untargeted tip toggled from the model.",
                common::demo(
                    ui,
                    ui.button(if s.open { "Hide tip" } else { "Show tip" }).on_invoke(Msg::Toggle),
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
                .on_close(Msg::Close),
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
