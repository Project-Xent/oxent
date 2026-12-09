use crate::common;
use oxent::{
    Dl, El, FillRule, FlexAlign, FlexWrap, LineCap, LineJoin, LinearGrad, Stretch, StrokeStyle, Ui,
};

pub struct State {
    stretch: usize,
}

impl Default for State {
    fn default() -> Self {
        State { stretch: 2 }
    }
}

#[derive(Clone)]
pub enum Msg {
    Stretch(usize),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Stretch(i) => s.stretch = i,
    }
}

fn stretch_value(idx: usize) -> (Stretch, bool, &'static str) {
    match idx {
        0 => (Stretch::None, true, "None"),
        1 => (Stretch::Fill, false, "Fill"),
        3 => (Stretch::UniformToFill, false, "UniformToFill"),
        _ => (Stretch::Uniform, false, "Uniform"),
    }
}

fn tile<'ui>(ui: &Ui<'ui, Msg>, label: &str, shape: impl Into<El<'ui, Msg>>) -> El<'ui, Msg> {
    ui.column()
        .gap(6)
        .items(FlexAlign::Center)
        .children((common::card(ui, shape.into()), ui.text(label).fontsize(12)))
        .into()
}

fn canvas_bytes() -> Vec<u8> {
    let mut dl = Dl::new();
    let bg = LinearGrad::new(12.0, 12.0, 348.0, 148.0, 0x0f172aff, 0x1e3a8aff);
    let wave = LinearGrad::new(28.0, 32.0, 326.0, 120.0, 0x38bdf8ff, 0xa855f7ff);
    dl.fill_rrect(0.0, 0.0, 360.0, 160.0, 12.0, 12.0, 0x0f172aff);
    dl.fill_rect_grad(12.0, 12.0, 336.0, 136.0, bg);
    let p = dl.path_begin();
    dl.path_move(28.0, 120.0)
        .path_cubic(76.0, 22.0, 136.0, 22.0, 184.0, 92.0)
        .path_arc(48.0, 48.0, 0.0, false, true, 284.0, 92.0)
        .path_line(326.0, 44.0);
    let ss = StrokeStyle {
        width: 3.5,
        start_cap: LineCap::Round,
        end_cap: LineCap::Round,
        ..StrokeStyle::default()
    };
    dl.stroke_path_grad(p, &ss, wave);
    let q = dl.path_begin();
    dl.path_move(220.0, 126.0).path_quad(276.0, 102.0, 332.0, 126.0);
    let ds = StrokeStyle {
        width: 2.0,
        dash_cap: LineCap::Round,
        dashes: vec![8.0, 5.0],
        ..StrokeStyle::default()
    };
    dl.stroke_path(q, &ds, 0xfbbf24ff);
    dl.fill_ellipse(22.0, 114.0, 12.0, 12.0, 0x38bdf8ff);
    dl.fill_ellipse(320.0, 38.0, 12.0, 12.0, 0xa855f7ff);
    dl.finish()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let (stretch, _, label) = stretch_value(s.stretch);
    let fill_grad = LinearGrad::new(0.0, 0.0, 120.0, 84.0, 0x0ea5e9ff, 0x6366f1ff);
    let stroke_grad = LinearGrad::new(0.0, 0.0, 120.0, 84.0, 0xf97316ff, 0xec4899ff);
    let wave = [(8.0, 60.0), (32.0, 16.0), (60.0, 62.0), (88.0, 18.0), (112.0, 48.0)];
    let star = [(50.0, 4.0), (80.0, 82.0), (6.0, 32.0), (94.0, 32.0), (20.0, 82.0)];

    let mut btns = Vec::with_capacity(4);
    for i in 0..4 {
        let (_, _, name) = stretch_value(i);
        let mut b = ui.button(name).on_invoke(Msg::Stretch(i));
        if i == s.stretch {
            b = b.style(oxent::ButtonStyle::Accent);
        }
        btns.push(El::from(b));
    }

    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "Shapes & Canvas",
                "WinUI vector shapes (Rectangle, Ellipse, Line, Polyline, Polygon, Path) sharing XentDl geometry & gradients, plus an open Canvas recording surface.",
            ),
            common::example(
                ui,
                "Standard vector shapes with shared Stretch mode.",
                ui.column().gap(12).items(FlexAlign::Stretch).children((
                    ui.row().gap(8).wrap(FlexWrap::Wrap).children(btns),
                    ui.row().gap(16).wrap(FlexWrap::Wrap).children((
                        tile(
                            ui,
                            "Rectangle",
                            ui.rectangle().w(120.0).h(84.0).rx(14.0).ry(14.0).fillgrad(fill_grad).stroke(0xffffffff).strokewidth(2.0),
                        ),
                        tile(
                            ui,
                            "Ellipse",
                            ui.ellipse().w(120.0).h(84.0).fill(0x10b981cc).strokegrad(stroke_grad).strokewidth(3.0).stretch(stretch),
                        ),
                        tile(
                            ui,
                            "Line (dashed)",
                            ui.line()
                                .w(120.0)
                                .h(84.0)
                                .x1(8.0)
                                .y1(64.0)
                                .x2(110.0)
                                .y2(16.0)
                                .stroke(0xf59e0bff)
                                .strokewidth(3.5)
                                .startcap(LineCap::Round)
                                .endcap(LineCap::Round)
                                .dashcap(LineCap::Round)
                                .dasharray(&[6.0, 4.0])
                                .stretch(stretch),
                        ),
                        tile(
                            ui,
                            "Polyline",
                            ui.polyline()
                                .w(120.0)
                                .h(84.0)
                                .points(&wave)
                                .stroke(0x38bdf8ff)
                                .strokewidth(3.0)
                                .linejoin(LineJoin::Round)
                                .stretch(stretch),
                        ),
                        tile(
                            ui,
                            "Polygon (EvenOdd)",
                            ui.polygon()
                                .w(120.0)
                                .h(84.0)
                                .points(&star)
                                .fill(0xa855f7b0)
                                .stroke(0xe879f9ff)
                                .strokewidth(2.0)
                                .fillrule(FillRule::Evenodd)
                                .stretch(stretch),
                        ),
                        tile(
                            ui,
                            "Path (SVG)",
                            ui.path("F1 M 12 48 C 28 8, 60 8, 60 40 C 60 72, 92 72, 108 32")
                                .w(120.0)
                                .h(84.0)
                                .fillgrad(fill_grad)
                                .stroke(0xf43f5eff)
                                .strokewidth(2.5)
                                .stretch(stretch),
                        ),
                    )),
                    ui.text(format!("Active Stretch: {label}")).fontsize(13),
                )),
            ),
            common::example(
                ui,
                "Canvas surface recording custom XentDl commands.",
                ui.canvas().w(360.0).h(160.0).dl(&canvas_bytes()),
            ),
        ))
        .into()
}
