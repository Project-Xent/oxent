use crate::common;
use oxent::{El, FlexAlign, Ui};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Action {
    #[default]
    None,
    Save,
    SaveAs,
    SaveAll,
}

#[derive(Default)]
pub struct State {
    action: Action,
}

#[derive(Clone)]
pub enum Msg {
    Primary,
    Menu(Action),
}

pub fn update(s: &mut State, msg: Msg) {
    s.action = match msg {
        Msg::Primary => Action::Save,
        Msg::Menu(a) => a,
    };
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let text = match s.action {
        Action::None => "(nothing yet)",
        Action::Save => "Saved",
        Action::SaveAs => "Saved as...",
        Action::SaveAll => "Saved all",
    };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "SplitButton",
                "The left zone fires the default action; the chevron opens a menu of alternatives.",
            ),
            common::example(
                ui,
                "A SplitButton for saving with alternatives.",
                common::demo(
                    ui,
                    ui.split("Save").icon("Save").on_invoke(Msg::Primary).menu((
                        ui.menuitem("Save as...").on_invoke(Msg::Menu(Action::SaveAs)),
                        ui.menuitem("Save all").on_invoke(Msg::Menu(Action::SaveAll)),
                    )),
                    &format!("Last action: {text}"),
                ),
            ),
        ))
        .into()
}
