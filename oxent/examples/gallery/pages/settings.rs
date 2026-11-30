use crate::{Msg, common};
use oxent::{El, FlexAlign, FontWeight, Ui};

fn dark() -> bool {
    oxent::system_dark()
}

fn section<'ui>(ui: &Ui<'ui, Msg>, title: &str, body: &str, extra: Option<El<'ui, Msg>>) -> El<'ui, Msg> {
    common::card(ui, (ui.text(title).fontsize(16).fontweight(FontWeight::SemiBold), ui.text(body).fontsize(13), extra))
}

pub fn view<'ui>(ui: &Ui<'ui, Msg>, rtl: bool, top_nav: bool) -> El<'ui, Msg> {
    let theme = if dark() { "Dark" } else { "Light" };
    ui.column()
        .gap(20)
        .items(FlexAlign::Stretch)
        .children((
            common::header(ui, "Settings", "About this gallery and its environment."),
            section(ui, "App theme", &format!("Following the system theme: {theme} (set at startup)."), None),
            section(
                ui,
                "Layout direction",
                "Mirrors the whole window, as an Arabic or Hebrew UI would.",
                Some(ui.checkbox("Right to left").checked(rtl).on_change(Msg::Rtl).into()),
            ),
            section(
                ui,
                "Navigation style",
                "Moves the navigation pane to the top of the window.",
                Some(ui.checkbox("Top navigation").checked(top_nav).on_change(Msg::TopNav).into()),
            ),
            section(
                ui,
                "About",
                "FluXent Gallery — oxent, the Rust binding over retained controls.",
                Some(ui.link("Source code").url("https://github.com/Project-Xent").into()),
            ),
        ))
        .into()
}
