use crate::Msg;
use crate::gallery_pages::Page;
use oxent::{El, Ui};

pub mod home;
pub mod settings;

macro_rules! pages {
    ($($module:ident => $variant:ident),* $(,)?) => {
        $(pub mod $module;)*

        #[derive(Default)]
        pub struct Pages {
            $(pub $module: $module::State,)*
        }

        #[derive(Clone)]
        pub enum PageMsg {
            $($variant($module::Msg),)*
        }

        pub fn update(pages: &mut Pages, msg: PageMsg) {
            match msg {
                $(PageMsg::$variant(m) => $module::update(&mut pages.$module, m),)*
            }
        }

        pub fn view<'ui>(pages: &'ui Pages, ui: &Ui<'ui, Msg>, page: Page) -> Option<El<'ui, Msg>> {
            match page {
                $(Page::$variant => Some(ui.map(
                    |m| Msg::Page(PageMsg::$variant(m)),
                    |ui| $module::view(&pages.$module, ui),
                )),)*
                _ => None,
            }
        }
    };
}

pages! {
    button => Button,
    split => Split,
    toggle_split => ToggleSplit,
    checkbox => Checkbox,
    color_picker => ColorPicker,
    combo => Combo,
    radio => Radio,
    radio_buttons => RadioButtons,
    rating => Rating,
    slider => Slider,
    toggle => Toggle,
    segmented => Segmented,
    settings_controls => SettingsControls,
    flipview => Flipview,
    gridview => Gridview,
    items_view => ItemsView,
    listview => Listview,
    listbox => Listbox,
    pull_refresh => PullRefresh,
    details => Details,
    tree_view => TreeView,
    calendar => Calendar,
    date_picker => DatePicker,
    time_picker => TimePicker,
    looping => Looping,
    expander => Expander,
    split_view => SplitView,
    pager => Pager,
    scroll_bar => ScrollBar,
    image => Image,
    person_picture => PersonPicture,
    shapes => Shapes,
    motion => Motion,
    commandbar => Commandbar,
    menus => Menus,
    dialog => Dialog,
    teaching_tip => TeachingTip,
    breadcrumb => Breadcrumb,
    navigation_view => NavigationView,
    selector_bar => SelectorBar,
    tabview => Tabview,
    badge => Badge,
    infobar => Infobar,
    progress => Progress,
    tooltip => Tooltip,
    autosuggest => Autosuggest,
    numberbox => Numberbox,
    typography => Typography,
    textbox => Textbox,
    title_bar => TitleBar,
    materials => Materials,
    drag_drop => DragDrop,
}
