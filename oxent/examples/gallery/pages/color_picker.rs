use crate::common;
use oxent::{El, FlexAlign, FlexWrap, Spectrum, SpectrumShape, Ui};

pub struct State {
    solid: u32,
    alpha: u32,
    ring: u32,
    box_shape: bool,
    hide_spectrum: bool,
}

impl Default for State {
    fn default() -> Self {
        State { solid: 0x0078_D4FF, alpha: 0xE811_23C0, ring: 0x3B82_F6FF, box_shape: false, hide_spectrum: false }
    }
}

#[derive(Clone)]
pub enum Msg {
    Solid(i32),
    Alpha(i32),
    Ring(i32),
    BoxShape(bool),
    HideSpectrum(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Solid(v) => s.solid = v as u32,
        Msg::Alpha(v) => s.alpha = v as u32,
        Msg::Ring(v) => s.ring = v as u32,
        Msg::BoxShape(v) => s.box_shape = v,
        Msg::HideSpectrum(v) => s.hide_spectrum = v,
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
            common::example(
                ui,
                "Ring spectrum, PreviousColor, Hue range (180..300), More button, and section visibility.",
                common::demo(
                    ui,
                    ui.column().gap(12).children((
                        ui.row().gap(16).wrap(FlexWrap::Wrap).children((
                            ui.checkbox("Box shape").checked(s.box_shape).on_change(Msg::BoxShape),
                            ui.checkbox("Hide spectrum").checked(s.hide_spectrum).on_change(Msg::HideSpectrum),
                        )),
                        ui.colorpicker()
                            .color(s.ring)
                            .prevcolor(0x10B9_81FF)
                            .hasprevcolor(true)
                            .morebutton(true)
                            .spectrumvis(!s.hide_spectrum)
                            .channelinputvis(false)
                            .spectrumshape(if s.box_shape { SpectrumShape::Box } else { SpectrumShape::Ring })
                            .spectrum(Spectrum::HueValue)
                            .minhue(180)
                            .maxhue(300)
                            .on_value(Msg::Ring),
                    )),
                    &format!("#{:08X}", s.ring),
                ),
            ),
        ))
        .into()
}
