use crate::common;
use oxent::{El, FlexAlign, Ui};

pub struct State {
    solid: u32,
    alpha: u32,
}

impl Default for State {
    fn default() -> Self {
        State { solid: 0x0078_D4FF, alpha: 0xE811_23C0 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Solid(i32),
    Alpha(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Solid(v) => s.solid = v as u32,
        Msg::Alpha(v) => s.alpha = v as u32,
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "ColorPicker",
                "A spectrum, a hue slider and channel inputs. Drag in the spectrum or type a value; the color updates live.",
            ),
            common::example(
                ui,
                "A ColorPicker without alpha.",
                common::demo(ui, ui.colorpicker().color(s.solid).on_value(Msg::Solid), &format!("#{:08X}", s.solid)),
            ),
            common::example(
                ui,
                "With the alpha channel enabled.",
                common::demo(
                    ui,
                    ui.colorpicker().color(s.alpha).alpha(true).on_value(Msg::Alpha),
                    &format!("#{:08X}", s.alpha),
                ),
            ),
        ))
        .into()
}
