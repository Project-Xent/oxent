use crate::common;
use oxent::{El, FlexAlign, SliderSnap, StackDirection, TickPlacement, Ui};

pub struct State {
    basic: f32,
    step: f32,
    tick: f32,
    vert: f32,
    lo: f32,
    hi: f32,
    reversed: f32,
    drags: i32,
    dragging: bool,
}

impl Default for State {
    fn default() -> Self {
        State {
            basic: 50.0,
            step: 800.0,
            tick: 40.0,
            vert: 40.0,
            lo: 30.0,
            hi: 70.0,
            reversed: 30.0,
            drags: 0,
            dragging: false,
        }
    }
}

#[derive(Clone)]
pub enum Msg {
    Basic(f32),
    Step(f32),
    Tick(f32),
    Vert(f32),
    Range(f32, f32),
    Reversed(f32),
    Drag(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Basic(v) => s.basic = v,
        Msg::Step(v) => s.step = v,
        Msg::Tick(v) => s.tick = v,
        Msg::Vert(v) => s.vert = v,
        Msg::Range(lo, hi) => {
            s.lo = lo;
            s.hi = hi;
        }
        Msg::Reversed(v) => s.reversed = v,
        Msg::Drag(on) => {
            s.dragging = on;
            s.drags += i32::from(!on);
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
                "Slider",
                "Use a Slider when users should be able to set a value along a continuous or stepped range.",
            ),
            common::example(
                ui,
                "A simple Slider.",
                common::demo(ui, ui.slider().w(300).value(s.basic).on_change(Msg::Basic), &format!("{:.0}", s.basic)),
            ),
            common::example(
                ui,
                "A Slider with range and steps specified.",
                common::demo(
                    ui,
                    ui.slider()
                        .w(300)
                        .min(500)
                        .max(1000)
                        .value(s.step)
                        .step(10)
                        .smallchange(10)
                        .largechange(100)
                        .on_change(Msg::Step),
                    &format!("{:.0}", s.step),
                ),
            ),
            common::example(
                ui,
                "A Slider with tick marks.",
                common::demo(
                    ui,
                    ui.slider()
                        .w(300)
                        .value(s.tick)
                        .tick(20)
                        .tickplace(TickPlacement::Outside)
                        .snapsto(SliderSnap::Ticks)
                        .on_change(Msg::Tick),
                    &format!("{:.0}", s.tick),
                ),
            ),
            common::example(
                ui,
                "A vertical Slider: arrow keys move it, the minimum sits at the bottom.",
                common::demo(
                    ui,
                    ui.slider()
                        .h(180)
                        .value(s.vert)
                        .dir(StackDirection::Column)
                        .tick(20)
                        .tickplace(TickPlacement::Outside)
                        .on_change(Msg::Vert),
                    &format!("{:.0}", s.vert),
                ),
            ),
            common::example(
                ui,
                "A range Slider: two thumbs that cannot cross, each reachable with Tab.",
                common::demo(
                    ui,
                    ui.slider()
                        .w(300)
                        .range(true)
                        .rangestart(s.lo)
                        .rangeend(s.hi)
                        .tick(10)
                        .tickplace(TickPlacement::Outside)
                        .on_range(Msg::Range)
                        .on_thumbstart(|_| Msg::Drag(true))
                        .on_thumbend(|_| Msg::Drag(false)),
                    &format!(
                        "{:.0} - {:.0} | drags: {}{}",
                        s.lo,
                        s.hi,
                        s.drags,
                        if s.dragging { " (dragging)" } else { "" },
                    ),
                ),
            ),
            common::example(
                ui,
                "A reversed Slider with a Header and no thumb tooltip.",
                common::demo(
                    ui,
                    ui.slider()
                        .w(300)
                        .value(s.reversed)
                        .reversed(true)
                        .thumbtip(false)
                        .header("Volume")
                        .on_change(Msg::Reversed),
                    &format!("{:.0}", s.reversed),
                ),
            ),
        ))
        .into()
}
