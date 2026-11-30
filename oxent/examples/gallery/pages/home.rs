use crate::common;
use oxent::{A11y, ButtonStyle, El, FlexAlign, FontWeight, InfoBarSeverity, Ui};

fn tile<'ui, M: 'static>(ui: &Ui<'ui, M>, icon: &str, title: &str, body: &str) -> El<'ui, M> {
    ui.card()
        .grow(1)
        .children((
            ui.iconbutton().style(ButtonStyle::Subtle).icon(icon).enabled(false).a11y(A11y::new().name(title)),
            ui.text(title).fontsize(16).fontweight(FontWeight::SemiBold),
            ui.text(body).fontsize(13),
        ))
        .into()
}

pub fn view<'ui, M: 'static>(ui: &Ui<'ui, M>) -> El<'ui, M> {
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(
                ui,
                "FluXent Gallery",
                "WinUI 3-style controls driven from Rust — every page is a view function over one model.",
            ),
            ui.infobar("Welcome")
                .message("Pick a control in the navigation pane; everything you see is reconciled per frame.")
                .severity(InfoBarSeverity::Success),
            ui.row().gap(12).items(FlexAlign::Stretch).fill(true).children((
                tile(ui, "Send", "Elm loop", "Controls post messages; update() evolves the model; view() rebuilds."),
                tile(ui, "Sync", "Keyed diff", "The reconciler diffs the element tree and patches retained controls."),
                tile(
                    ui,
                    "Edit",
                    "Builders",
                    "Typed builder methods checked against each control's schema at compile time.",
                ),
            )),
        ))
        .into()
}
