use crate::{assets, common};
use oxent::{El, FlexAlign, FlexWrap, Ui};

#[derive(Default)]
pub struct State {
    badge: i32,
    group: bool,
}

#[derive(Clone)]
pub enum Msg {
    Badge(i32),
    Group(bool),
}

pub fn update(s: &mut State, msg: Msg) {
    match msg {
        Msg::Badge(delta) => s.badge = (s.badge + delta).max(0),
        Msg::Group(b) => s.group = b,
    }
}

fn labeled<'ui>(ui: &Ui<'ui, Msg>, caption: &str, avatar: impl Into<El<'ui, Msg>>) -> El<'ui, Msg> {
    ui.column().gap(8).items(FlexAlign::Center).children((avatar.into(), ui.text(caption).fontsize(12))).into()
}

pub fn view<'ui>(s: &'ui State, ui: &Ui<'ui, Msg>) -> El<'ui, Msg> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "PersonPicture",
                "A circular avatar that shows a profile photo, initials derived from a display name, or a placeholder glyph — with an optional badge.",
            ),
            common::example(
                ui,
                "Content modes.",
                ui.row().gap(24).items(FlexAlign::Start).wrap(FlexWrap::Wrap).children((
                    labeled(ui, "Display name", ui.avatar().text("John Smith")),
                    labeled(ui, "Initials", ui.avatar().initials("AB")),
                    labeled(ui, "Placeholder", ui.avatar()),
                    labeled(ui, "Group", ui.avatar().group(true)),
                )),
            ),
            common::example(
                ui,
                "Badges.",
                ui.row().gap(24).items(FlexAlign::Start).wrap(FlexWrap::Wrap).children((
                    labeled(ui, "Number", ui.avatar().text("Ada Lovelace").badgevalue(4).badgetext("messages")),
                    labeled(ui, "Overflow", ui.avatar().text("Grace Hopper").badgevalue(128)),
                    labeled(ui, "Glyph", ui.avatar().text("Alan Turing").badgeglyph("Mail")),
                    labeled(
                        ui,
                        "Image",
                        ui.avatar()
                            .text("Katherine Johnson")
                            .badgeimage(assets::wallpaper())
                            .badgetext("landscape photo"),
                    ),
                )),
            ),
            common::example(
                ui,
                "Live badge + group toggle.",
                ui.card().gap(16).items(FlexAlign::Center).children((
                    ui.avatar().w(96).h(96).text("Fluxent User").badgevalue(s.badge).group(s.group),
                    ui.row().gap(12).items(FlexAlign::Center).wrap(FlexWrap::Wrap).children((
                        ui.button("Badge -").on_invoke(Msg::Badge(-1)),
                        ui.text(format!("Badge: {}", s.badge)).fontsize(13),
                        ui.button("Badge +").on_invoke(Msg::Badge(1)),
                    )),
                    ui.checkbox("Group mode").checked(s.group).on_change(Msg::Group),
                )),
            ),
        ))
        .into()
}
