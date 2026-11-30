use crate::common;
use oxent::{El, FlexAlign, FlexJustify, FlexWrap, ProgressState, Ui};

pub struct State {
    value: f32,
    indeterminate: bool,
}

impl Default for State {
    fn default() -> Self {
        State { value: 60.0, indeterminate: false }
    }
}

#[derive(Clone)]
pub enum Msg {
    Value(f32),
    Indeterminate(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Value(v) => s.value = v,
        Msg::Indeterminate(v) => s.indeterminate = v,
    }
}

fn bar<'ui>(ui: &Ui<'ui, Msg>, value: f32, indeterminate: bool, state: Option<ProgressState>) -> El<'ui, Msg> {
    let bar = ui.progress().w(400).value(value).indeterminate(indeterminate);
    match state {
        Some(state) => bar.state(state).into(),
        None => bar.into(),
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "Progress",
                "ProgressBar and ProgressRing show determinate progress or indeterminate activity.",
            ),
            common::example(
                ui,
                "Bar and ring bound to the same slider.",
                ui.card().gap(16).items(FlexAlign::Stretch).children((
                    ui.row()
                        .gap(16)
                        .items(FlexAlign::Center)
                        .justify(FlexJustify::SpaceBetween)
                        .fill(true)
                        .wrap(FlexWrap::Wrap)
                        .children((
                            ui.slider().w(300).value(s.value).on_change(Msg::Value),
                            ui.text(format!("{:.0}%", s.value)),
                            ui.checkbox("Indeterminate").checked(s.indeterminate).on_change(Msg::Indeterminate),
                        )),
                    ui.progress().value(s.value).indeterminate(s.indeterminate),
                    ui.progressring().value(s.value).indeterminate(s.indeterminate),
                )),
            ),
            common::example(
                ui,
                "ProgressBar can be paused or show an error, determinate or not.",
                ui.card().gap(16).items(FlexAlign::Stretch).children((
                    bar(ui, s.value, false, None),
                    bar(ui, s.value, false, Some(ProgressState::Paused)),
                    bar(ui, s.value, false, Some(ProgressState::Error)),
                    bar(ui, 0.0, true, Some(ProgressState::Paused)),
                    bar(ui, 0.0, true, Some(ProgressState::Error)),
                )),
            ),
        ))
        .into()
}
