use crate::{assets, common};
use oxent::{El, FlexAlign, FlexWrap, ImageStretch, Ui};

#[derive(Default)]
pub struct State;

#[derive(Clone)]
pub enum Msg {}

pub fn update(_: &mut State, msg: Msg) {
    match msg {}
}

fn stretch_col<'ui>(ui: &Ui<'ui, Msg>, source: u64, fit: ImageStretch, label: &str) -> El<'ui, Msg> {
    ui.column().gap(6).children((ui.image().w(180).h(110).src(source).fit(fit), ui.text(label).fontsize(12))).into()
}

fn labeled<'ui>(ui: &Ui<'ui, Msg>, img: impl Into<El<'ui, Msg>>, label: &str) -> El<'ui, Msg> {
    ui.column().gap(6).children((img.into(), ui.text(label).fontsize(12))).into()
}

pub fn view<'ui>(_: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let source = assets::wallpaper();
    let logo = assets::asset("logo.svg");
    let spinner = assets::asset("spinner.gif");
    let bounce = assets::asset("bounce.png");
    let frame = assets::asset("frame.png");
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "Image", "WIC-decoded images with the WinUI stretch modes."),
            common::example(
                ui,
                "The same source under each Stretch mode.",
                common::card(
                    ui,
                    ui.row().gap(24).wrap(FlexWrap::Wrap).children((
                        stretch_col(ui, source, ImageStretch::Uniform, "Uniform"),
                        stretch_col(ui, source, ImageStretch::Fill, "Fill"),
                        stretch_col(ui, source, ImageStretch::UniformToFill, "UniformToFill"),
                    )),
                ),
            ),
            common::example(
                ui,
                "No Width or Height: each image measures to its natural size once its header is decoded off the UI thread.",
                common::card(
                    ui,
                    ui.row().gap(24).wrap(FlexWrap::Wrap).items(FlexAlign::End).children((
                        labeled(ui, ui.image().src(logo).fit(ImageStretch::Uniform), "SVG"),
                        labeled(ui, ui.image().src(spinner).fit(ImageStretch::Uniform), "Animated GIF"),
                        labeled(ui, ui.image().src(bounce).fit(ImageStretch::Uniform), "APNG"),
                        labeled(ui, ui.image().w(192).h(192).src(logo).fit(ImageStretch::Uniform), "SVG at 192 × 192"),
                    )),
                ),
            ),
            common::example(
                ui,
                "NineGrid = 12: corners keep their size, edges and center stretch.",
                common::card(
                    ui,
                    ui.row().gap(24).wrap(FlexWrap::Wrap).children((
                        labeled(ui, ui.image().w(240).h(80).src(frame).fit(ImageStretch::Fill), "Fill"),
                        labeled(
                            ui,
                            ui.image().w(240).h(80).src(frame).fit(ImageStretch::Fill).nl(12).nt(12).nr(12).nb(12),
                            "Fill + NineGrid",
                        ),
                    )),
                ),
            ),
        ))
        .into()
}
