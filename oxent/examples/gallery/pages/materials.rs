use crate::{backdrop, common};
use oxent::{ButtonStyle, El, FlexAlign, FlexWrap, FontWeight, Ui};

const NAMES: [&str; 4] = ["None", "Mica", "Mica Alt", "Acrylic"];
const DWM: [&str; 4] = ["DWMSBT_NONE", "DWMSBT_MAINWINDOW", "DWMSBT_TABBEDWINDOW", "DWMSBT_TRANSIENTWINDOW"];
const WHAT: [&str; 4] = [
    "No material: the window paints solid_background and is fully opaque.",
    "Mica: the desktop wallpaper is blurred behind the window.",
    "Mica Alt (Tabbed): Mica with a stronger tint, for tabbed shells.",
    "Acrylic: a live blur of whatever sits behind the window.",
];

pub struct State {
    pub current: i32,
}

impl Default for State {
    fn default() -> Self {
        State { current: backdrop::DEFAULT }
    }
}

#[derive(Clone)]
pub enum Msg {
    Pick(i32),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Pick(i) => {
            if (0..NAMES.len() as i32).contains(&i) {
                s.current = i;
                backdrop::apply(i);
            }
        }
    }
}

fn choice<'ui>(s: &State, ui: &Ui<'ui, Msg>, i: i32) -> El<'ui, Msg> {
    let style = if s.current == i { ButtonStyle::Accent } else { ButtonStyle::Standard };
    ui.button(NAMES[i as usize]).style(style).on_invoke(Msg::Pick(i)).into()
}

fn patch<'ui>(ui: &Ui<'ui, Msg>, card: bool, caption: &str, note: &str) -> El<'ui, Msg> {
    let body = (ui.text(caption).fontsize(14).fontweight(FontWeight::SemiBold), ui.text(note).fontsize(12));
    if card {
        ui.card().grow(1).gap(6).padding(16, 14, 16, 14).children(body).into()
    } else {
        ui.column().grow(1).gap(6).padding(16, 14, 16, 14).children(body).into()
    }
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    let cur = s.current.clamp(0, 3) as usize;
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "Materials",
                "System backdrops (Mica, Mica Alt, Acrylic) applied to the real window. These are DWM materials: FluXent asks for one, then keeps the client area transparent wherever nothing is painted.",
            ),
            common::example(
                ui,
                "Backdrop",
                ui.row().gap(8).items(FlexAlign::Center).wrap(FlexWrap::Wrap).children((
                    choice(s, ui, 0),
                    choice(s, ui, 1),
                    choice(s, ui, 2),
                    choice(s, ui, 3),
                )),
            ),
            ui.column().gap(4).children((
                ui.text(format!("Active: {}  ({})", NAMES[cur], DWM[cur])).fontsize(13).fontweight(FontWeight::SemiBold),
                ui.text(WHAT[cur]).fontsize(12),
            )),
            common::example(
                ui,
                "See-through vs painted",
                ui.row().gap(12).items(FlexAlign::Stretch).fill(true).children((
                    patch(ui, false, "Bare page", "Nothing paints here - the backdrop is the background."),
                    patch(ui, true, "Card", "Cards paint card_bg_default, which hides the material."),
                )),
            ),
            ui.text("The backdrop belongs to the window, not to elements inside it: anything that paints an opaque background covers it. Requires Windows 11 22H2 (build 22621) or newer; below that FluXent clamps the backdrop to None. Your choice is written to fluxent-gallery.ini under LOCALAPPDATA and restored on the next run.")
                .fontsize(12),
        ))
        .into()
}
