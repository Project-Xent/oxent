#![allow(clippy::unnecessary_cast)]

use crate::ui::{Model, Val, payload};
use crate::{
    A11y, Density, El, KeyEvent, Kids, LinearGrad, NavItem, Num, ScrollPos, Segment, SelRange, TabPage, TreeNode, Ui,
    Value,
};
use core::hash::Hash;
use oxent_sys as sys;

fn nav_parts(m: Option<Box<Model>>) -> (Vec<NavItem>, u8, Option<String>) {
    match m.map(|b| *b) {
        Some(Model::Nav(xs, b, t)) => (xs, b, t),
        _ => (Vec::new(), 0, None),
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Inherit = sys::XENT_DIRECTION_INHERIT as u32,
    Ltr = sys::XENT_DIRECTION_LTR as u32,
    Rtl = sys::XENT_DIRECTION_RTL as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlexAlign {
    Auto = sys::XENT_FLEX_ALIGN_AUTO as u32,
    Start = sys::XENT_FLEX_ALIGN_START as u32,
    End = sys::XENT_FLEX_ALIGN_END as u32,
    Center = sys::XENT_FLEX_ALIGN_CENTER as u32,
    Stretch = sys::XENT_FLEX_ALIGN_STRETCH as u32,
    Baseline = sys::XENT_FLEX_ALIGN_BASELINE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlexJustify {
    Start = sys::XENT_FLEX_JUSTIFY_START as u32,
    End = sys::XENT_FLEX_JUSTIFY_END as u32,
    Center = sys::XENT_FLEX_JUSTIFY_CENTER as u32,
    SpaceBetween = sys::XENT_FLEX_JUSTIFY_SPACE_BETWEEN as u32,
    SpaceAround = sys::XENT_FLEX_JUSTIFY_SPACE_AROUND as u32,
    SpaceEvenly = sys::XENT_FLEX_JUSTIFY_SPACE_EVENLY as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlexWrap {
    NoWrap = sys::XENT_FLEX_NO_WRAP as u32,
    Wrap = sys::XENT_FLEX_WRAP as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccessView {
    Content = sys::XTK_ACCESS_VIEW_CONTENT as u32,
    Control = sys::XTK_ACCESS_VIEW_CONTROL as u32,
    Raw = sys::XTK_ACCESS_VIEW_RAW as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppBarMode {
    Compact = sys::XTK_APPBAR_COMPACT as u32,
    Minimal = sys::XTK_APPBAR_MINIMAL as u32,
    Hidden = sys::XTK_APPBAR_HIDDEN as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BadgeMode {
    Dot = sys::XTK_BADGE_DOT as u32,
    Number = sys::XTK_BADGE_NUMBER as u32,
    Icon = sys::XTK_BADGE_ICON as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonStyle {
    Standard = sys::XTK_BUTTON_STANDARD as u32,
    Subtle = sys::XTK_BUTTON_SUBTLE as u32,
    Text = sys::XTK_BUTTON_TEXT as u32,
    Accent = sys::XTK_BUTTON_ACCENT as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CalendarDisplayMode {
    Month = sys::XTK_CALENDAR_DISPLAY_MONTH as u32,
    Year = sys::XTK_CALENDAR_DISPLAY_YEAR as u32,
    Decade = sys::XTK_CALENDAR_DISPLAY_DECADE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CalendarMode {
    Single = sys::XTK_CALENDAR_SINGLE as u32,
    None = sys::XTK_CALENDAR_NONE as u32,
    Multiple = sys::XTK_CALENDAR_MULTIPLE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Casing {
    Normal = sys::XTK_CASING_NORMAL as u32,
    Lower = sys::XTK_CASING_LOWER as u32,
    Upper = sys::XTK_CASING_UPPER as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClickMode {
    Release = sys::XTK_CLICK_RELEASE as u32,
    Press = sys::XTK_CLICK_PRESS as u32,
    Hover = sys::XTK_CLICK_HOVER as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Clock {
    System = sys::XTK_CLOCK_SYSTEM as u32,
    H12 = sys::XTK_CLOCK_12H as u32,
    H24 = sys::XTK_CLOCK_24H as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConnectedKind {
    Gravity = sys::XTK_CONNECTED_GRAVITY as u32,
    Direct = sys::XTK_CONNECTED_DIRECT as u32,
    Basic = sys::XTK_CONNECTED_BASIC as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DialogButton {
    None = sys::XTK_DIALOG_BUTTON_NONE as u32,
    Primary = sys::XTK_DIALOG_BUTTON_PRIMARY as u32,
    Secondary = sys::XTK_DIALOG_BUTTON_SECONDARY as u32,
    Close = sys::XTK_DIALOG_BUTTON_CLOSE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DropOperation {
    None = sys::XTK_DROP_NONE as u32,
    Copy = sys::XTK_DROP_COPY as u32,
    Move = sys::XTK_DROP_MOVE as u32,
    Link = sys::XTK_DROP_LINK as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DynamicOverflowAction {
    Adding = sys::XTK_OVERFLOW_ADDING as u32,
    Removing = sys::XTK_OVERFLOW_REMOVING as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ElementLabel {
    Default = sys::XTK_ELEMENT_LABEL_DEFAULT as u32,
    Collapsed = sys::XTK_ELEMENT_LABEL_COLLAPSED as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExpandDirection {
    Down = sys::XTK_EXPAND_DOWN as u32,
    Up = sys::XTK_EXPAND_UP as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FillRule {
    Evenodd = sys::XTK_FILL_EVENODD as u32,
    Nonzero = sys::XTK_FILL_NONZERO as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlyoutPlacement {
    Top = sys::XTK_FLYOUT_PLACE_TOP as u32,
    Bottom = sys::XTK_FLYOUT_PLACE_BOTTOM as u32,
    Left = sys::XTK_FLYOUT_PLACE_LEFT as u32,
    Right = sys::XTK_FLYOUT_PLACE_RIGHT as u32,
    Full = sys::XTK_FLYOUT_PLACE_FULL as u32,
    TopEdgeLeft = sys::XTK_FLYOUT_PLACE_TOP_EDGE_LEFT as u32,
    TopEdgeRight = sys::XTK_FLYOUT_PLACE_TOP_EDGE_RIGHT as u32,
    BottomEdgeLeft = sys::XTK_FLYOUT_PLACE_BOTTOM_EDGE_LEFT as u32,
    BottomEdgeRight = sys::XTK_FLYOUT_PLACE_BOTTOM_EDGE_RIGHT as u32,
    LeftEdgeTop = sys::XTK_FLYOUT_PLACE_LEFT_EDGE_TOP as u32,
    LeftEdgeBottom = sys::XTK_FLYOUT_PLACE_LEFT_EDGE_BOTTOM as u32,
    RightEdgeTop = sys::XTK_FLYOUT_PLACE_RIGHT_EDGE_TOP as u32,
    RightEdgeBottom = sys::XTK_FLYOUT_PLACE_RIGHT_EDGE_BOTTOM as u32,
    Auto = sys::XTK_FLYOUT_PLACE_AUTO as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlyoutShowMode {
    Auto = sys::XTK_FLYOUT_SHOW_AUTO as u32,
    Standard = sys::XTK_FLYOUT_SHOW_STANDARD as u32,
    Transient = sys::XTK_FLYOUT_SHOW_TRANSIENT as u32,
    TransientDismissOnMoveAway = sys::XTK_FLYOUT_SHOW_TRANSIENT_DISMISS_ON_MOVE_AWAY as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontStyle {
    Normal = sys::XTK_FONT_STYLE_NORMAL as u32,
    Oblique = sys::XTK_FONT_STYLE_OBLIQUE as u32,
    Italic = sys::XTK_FONT_STYLE_ITALIC as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontWeight {
    Inherit = sys::XTK_FONT_INHERIT as u32,
    Thin = sys::XTK_FONT_THIN as u32,
    ExtraLight = sys::XTK_FONT_EXTRA_LIGHT as u32,
    Light = sys::XTK_FONT_LIGHT as u32,
    Regular = sys::XTK_FONT_REGULAR as u32,
    Medium = sys::XTK_FONT_MEDIUM as u32,
    SemiBold = sys::XTK_FONT_SEMI_BOLD as u32,
    Bold = sys::XTK_FONT_BOLD as u32,
    ExtraBold = sys::XTK_FONT_EXTRA_BOLD as u32,
    Black = sys::XTK_FONT_BLACK as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeadingLevel {
    None = sys::XTK_HEADING_NONE as u32,
    Level1 = sys::XTK_HEADING_LEVEL1 as u32,
    Level2 = sys::XTK_HEADING_LEVEL2 as u32,
    Level3 = sys::XTK_HEADING_LEVEL3 as u32,
    Level4 = sys::XTK_HEADING_LEVEL4 as u32,
    Level5 = sys::XTK_HEADING_LEVEL5 as u32,
    Level6 = sys::XTK_HEADING_LEVEL6 as u32,
    Level7 = sys::XTK_HEADING_LEVEL7 as u32,
    Level8 = sys::XTK_HEADING_LEVEL8 as u32,
    Level9 = sys::XTK_HEADING_LEVEL9 as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImageStretch {
    None = sys::XTK_IMAGE_NONE as u32,
    Fill = sys::XTK_IMAGE_FILL as u32,
    Uniform = sys::XTK_IMAGE_UNIFORM as u32,
    UniformToFill = sys::XTK_IMAGE_UNIFORM_TO_FILL as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InfoBarSeverity {
    Informational = sys::XTK_INFOBAR_INFORMATIONAL as u32,
    Success = sys::XTK_INFOBAR_SUCCESS as u32,
    Warning = sys::XTK_INFOBAR_WARNING as u32,
    Error = sys::XTK_INFOBAR_ERROR as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyCode {
    None = sys::XTK_KEY_CODE_NONE as u32,
    Backspace = sys::XTK_KEY_CODE_BACKSPACE as u32,
    Tab = sys::XTK_KEY_CODE_TAB as u32,
    Enter = sys::XTK_KEY_CODE_ENTER as u32,
    Shift = sys::XTK_KEY_CODE_SHIFT as u32,
    Control = sys::XTK_KEY_CODE_CONTROL as u32,
    Alt = sys::XTK_KEY_CODE_ALT as u32,
    Meta = sys::XTK_KEY_CODE_META as u32,
    CapsLock = sys::XTK_KEY_CODE_CAPS_LOCK as u32,
    Escape = sys::XTK_KEY_CODE_ESCAPE as u32,
    Space = sys::XTK_KEY_CODE_SPACE as u32,
    PageUp = sys::XTK_KEY_CODE_PAGE_UP as u32,
    PageDown = sys::XTK_KEY_CODE_PAGE_DOWN as u32,
    End = sys::XTK_KEY_CODE_END as u32,
    Home = sys::XTK_KEY_CODE_HOME as u32,
    Left = sys::XTK_KEY_CODE_LEFT as u32,
    Up = sys::XTK_KEY_CODE_UP as u32,
    Right = sys::XTK_KEY_CODE_RIGHT as u32,
    Down = sys::XTK_KEY_CODE_DOWN as u32,
    Insert = sys::XTK_KEY_CODE_INSERT as u32,
    Delete = sys::XTK_KEY_CODE_DELETE as u32,
    D0 = sys::XTK_KEY_CODE_D0 as u32,
    D1 = sys::XTK_KEY_CODE_D1 as u32,
    D2 = sys::XTK_KEY_CODE_D2 as u32,
    D3 = sys::XTK_KEY_CODE_D3 as u32,
    D4 = sys::XTK_KEY_CODE_D4 as u32,
    D5 = sys::XTK_KEY_CODE_D5 as u32,
    D6 = sys::XTK_KEY_CODE_D6 as u32,
    D7 = sys::XTK_KEY_CODE_D7 as u32,
    D8 = sys::XTK_KEY_CODE_D8 as u32,
    D9 = sys::XTK_KEY_CODE_D9 as u32,
    A = sys::XTK_KEY_CODE_A as u32,
    B = sys::XTK_KEY_CODE_B as u32,
    C = sys::XTK_KEY_CODE_C as u32,
    D = sys::XTK_KEY_CODE_D as u32,
    E = sys::XTK_KEY_CODE_E as u32,
    F = sys::XTK_KEY_CODE_F as u32,
    G = sys::XTK_KEY_CODE_G as u32,
    H = sys::XTK_KEY_CODE_H as u32,
    I = sys::XTK_KEY_CODE_I as u32,
    J = sys::XTK_KEY_CODE_J as u32,
    K = sys::XTK_KEY_CODE_K as u32,
    L = sys::XTK_KEY_CODE_L as u32,
    M = sys::XTK_KEY_CODE_M as u32,
    N = sys::XTK_KEY_CODE_N as u32,
    O = sys::XTK_KEY_CODE_O as u32,
    P = sys::XTK_KEY_CODE_P as u32,
    Q = sys::XTK_KEY_CODE_Q as u32,
    R = sys::XTK_KEY_CODE_R as u32,
    S = sys::XTK_KEY_CODE_S as u32,
    T = sys::XTK_KEY_CODE_T as u32,
    U = sys::XTK_KEY_CODE_U as u32,
    V = sys::XTK_KEY_CODE_V as u32,
    W = sys::XTK_KEY_CODE_W as u32,
    X = sys::XTK_KEY_CODE_X as u32,
    Y = sys::XTK_KEY_CODE_Y as u32,
    Z = sys::XTK_KEY_CODE_Z as u32,
    Numpad0 = sys::XTK_KEY_CODE_NUMPAD0 as u32,
    Numpad1 = sys::XTK_KEY_CODE_NUMPAD1 as u32,
    Numpad2 = sys::XTK_KEY_CODE_NUMPAD2 as u32,
    Numpad3 = sys::XTK_KEY_CODE_NUMPAD3 as u32,
    Numpad4 = sys::XTK_KEY_CODE_NUMPAD4 as u32,
    Numpad5 = sys::XTK_KEY_CODE_NUMPAD5 as u32,
    Numpad6 = sys::XTK_KEY_CODE_NUMPAD6 as u32,
    Numpad7 = sys::XTK_KEY_CODE_NUMPAD7 as u32,
    Numpad8 = sys::XTK_KEY_CODE_NUMPAD8 as u32,
    Numpad9 = sys::XTK_KEY_CODE_NUMPAD9 as u32,
    Multiply = sys::XTK_KEY_CODE_MULTIPLY as u32,
    Add = sys::XTK_KEY_CODE_ADD as u32,
    Subtract = sys::XTK_KEY_CODE_SUBTRACT as u32,
    Decimal = sys::XTK_KEY_CODE_DECIMAL as u32,
    Divide = sys::XTK_KEY_CODE_DIVIDE as u32,
    F1 = sys::XTK_KEY_CODE_F1 as u32,
    F2 = sys::XTK_KEY_CODE_F2 as u32,
    F3 = sys::XTK_KEY_CODE_F3 as u32,
    F4 = sys::XTK_KEY_CODE_F4 as u32,
    F5 = sys::XTK_KEY_CODE_F5 as u32,
    F6 = sys::XTK_KEY_CODE_F6 as u32,
    F7 = sys::XTK_KEY_CODE_F7 as u32,
    F8 = sys::XTK_KEY_CODE_F8 as u32,
    F9 = sys::XTK_KEY_CODE_F9 as u32,
    F10 = sys::XTK_KEY_CODE_F10 as u32,
    F11 = sys::XTK_KEY_CODE_F11 as u32,
    F12 = sys::XTK_KEY_CODE_F12 as u32,
    Minus = sys::XTK_KEY_CODE_MINUS as u32,
    Equal = sys::XTK_KEY_CODE_EQUAL as u32,
    BracketLeft = sys::XTK_KEY_CODE_BRACKET_LEFT as u32,
    BracketRight = sys::XTK_KEY_CODE_BRACKET_RIGHT as u32,
    Backslash = sys::XTK_KEY_CODE_BACKSLASH as u32,
    Semicolon = sys::XTK_KEY_CODE_SEMICOLON as u32,
    Quote = sys::XTK_KEY_CODE_QUOTE as u32,
    Comma = sys::XTK_KEY_CODE_COMMA as u32,
    Period = sys::XTK_KEY_CODE_PERIOD as u32,
    Slash = sys::XTK_KEY_CODE_SLASH as u32,
    Grave = sys::XTK_KEY_CODE_GRAVE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LabelPosition {
    Bottom = sys::XTK_LABEL_BOTTOM as u32,
    Right = sys::XTK_LABEL_RIGHT as u32,
    Collapsed = sys::XTK_LABEL_COLLAPSED as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Landmark {
    None = sys::XTK_LANDMARK_NONE as u32,
    Custom = sys::XTK_LANDMARK_CUSTOM as u32,
    Form = sys::XTK_LANDMARK_FORM as u32,
    Main = sys::XTK_LANDMARK_MAIN as u32,
    Navigation = sys::XTK_LANDMARK_NAVIGATION as u32,
    Search = sys::XTK_LANDMARK_SEARCH as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LightDismissOverlay {
    Auto = sys::XTK_LIGHT_DISMISS_AUTO as u32,
    On = sys::XTK_LIGHT_DISMISS_ON as u32,
    Off = sys::XTK_LIGHT_DISMISS_OFF as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineCap {
    Flat = sys::XTK_CAP_FLAT as u32,
    Round = sys::XTK_CAP_ROUND as u32,
    Square = sys::XTK_CAP_SQUARE as u32,
    Triangle = sys::XTK_CAP_TRIANGLE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineJoin {
    Miter = sys::XTK_JOIN_MITER as u32,
    Bevel = sys::XTK_JOIN_BEVEL as u32,
    Round = sys::XTK_JOIN_ROUND as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ListSelMode {
    Single = sys::XTK_LIST_SELECT_SINGLE as u32,
    None = sys::XTK_LIST_SELECT_NONE as u32,
    Multiple = sys::XTK_LIST_SELECT_MULTIPLE as u32,
    Extended = sys::XTK_LIST_SELECT_EXTENDED as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LiveSetting {
    Off = sys::XTK_LIVE_OFF as u32,
    Polite = sys::XTK_LIVE_POLITE as u32,
    Assertive = sys::XTK_LIVE_ASSERTIVE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuItemKind {
    Normal = sys::XTK_MENU_ITEM_NORMAL as u32,
    Toggle = sys::XTK_MENU_ITEM_TOGGLE as u32,
    Radio = sys::XTK_MENU_ITEM_RADIO as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavBackButton {
    Auto = sys::XTK_NAV_BACK_AUTO as u32,
    Visible = sys::XTK_NAV_BACK_VISIBLE as u32,
    Collapsed = sys::XTK_NAV_BACK_COLLAPSED as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavDisplayMode {
    Minimal = sys::XTK_NAV_DISPLAY_MINIMAL as u32,
    Compact = sys::XTK_NAV_DISPLAY_COMPACT as u32,
    Expanded = sys::XTK_NAV_DISPLAY_EXPANDED as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavKind {
    Item = sys::XTK_NAV_ITEM as u32,
    Header = sys::XTK_NAV_HEADER as u32,
    Separator = sys::XTK_NAV_SEPARATOR as u32,
    Footer = sys::XTK_NAV_FOOTER as u32,
    Child = sys::XTK_NAV_CHILD as u32,
    FooterHeader = sys::XTK_NAV_FOOTER_HEADER as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavPaneMode {
    Auto = sys::XTK_NAV_PANE_AUTO as u32,
    Left = sys::XTK_NAV_PANE_LEFT as u32,
    Top = sys::XTK_NAV_PANE_TOP as u32,
    LeftCompact = sys::XTK_NAV_PANE_LEFT_COMPACT as u32,
    LeftMinimal = sys::XTK_NAV_PANE_LEFT_MINIMAL as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavSlot {
    Content = sys::XTK_NAV_SLOT_CONTENT as u32,
    Header = sys::XTK_NAV_SLOT_HEADER as u32,
    Custom = sys::XTK_NAV_SLOT_CUSTOM as u32,
    Footer = sys::XTK_NAV_SLOT_FOOTER as u32,
    Search = sys::XTK_NAV_SLOT_SEARCH as u32,
    PageHeader = sys::XTK_NAV_SLOT_PAGE_HEADER as u32,
    ContentOverlay = sys::XTK_NAV_SLOT_CONTENT_OVERLAY as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavTitleBar {
    None = sys::XTK_NAV_TITLE_BAR_NONE as u32,
    Compact = sys::XTK_NAV_TITLE_BAR_COMPACT as u32,
    Tall = sys::XTK_NAV_TITLE_BAR_TALL as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavTransitionKind {
    Entrance = sys::XTK_NAV_TRANSITION_ENTRANCE as u32,
    SlideRight = sys::XTK_NAV_TRANSITION_SLIDE_RIGHT as u32,
    SlideLeft = sys::XTK_NAV_TRANSITION_SLIDE_LEFT as u32,
    SlideBottom = sys::XTK_NAV_TRANSITION_SLIDE_BOTTOM as u32,
    DrillIn = sys::XTK_NAV_TRANSITION_DRILL_IN as u32,
    Suppress = sys::XTK_NAV_TRANSITION_SUPPRESS as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberValidation {
    Overwrite = sys::XTK_NUMBER_VALIDATE_OVERWRITE as u32,
    Disabled = sys::XTK_NUMBER_VALIDATE_DISABLED as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OverflowButton {
    Auto = sys::XTK_OVERFLOW_BUTTON_AUTO as u32,
    Visible = sys::XTK_OVERFLOW_BUTTON_VISIBLE as u32,
    Collapsed = sys::XTK_OVERFLOW_BUTTON_COLLAPSED as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PagerButtonVis {
    Visible = sys::XTK_PAGER_BUTTON_VISIBLE as u32,
    HiddenOnEdge = sys::XTK_PAGER_BUTTON_HIDDEN_ON_EDGE as u32,
    Hidden = sys::XTK_PAGER_BUTTON_HIDDEN as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PagerDisplayMode {
    Auto = sys::XTK_PAGER_DISPLAY_AUTO as u32,
    ComboBox = sys::XTK_PAGER_DISPLAY_COMBO_BOX as u32,
    NumberBox = sys::XTK_PAGER_DISPLAY_NUMBER_BOX as u32,
    ButtonPanel = sys::XTK_PAGER_DISPLAY_BUTTON_PANEL as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PipsNavVis {
    Collapsed = sys::XTK_PIPS_NAV_COLLAPSED as u32,
    Visible = sys::XTK_PIPS_NAV_VISIBLE as u32,
    OnHover = sys::XTK_PIPS_NAV_ON_HOVER as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PipsWrap {
    None = sys::XTK_PIPS_WRAP_NONE as u32,
    Wrap = sys::XTK_PIPS_WRAP_WRAP as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProgressState {
    Normal = sys::XTK_PROGRESS_NORMAL as u32,
    Paused = sys::XTK_PROGRESS_PAUSED as u32,
    Error = sys::XTK_PROGRESS_ERROR as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PullDirection {
    TopToBottom = sys::XTK_PULL_TOP_TO_BOTTOM as u32,
    LeftToRight = sys::XTK_PULL_LEFT_TO_RIGHT as u32,
    RightToLeft = sys::XTK_PULL_RIGHT_TO_LEFT as u32,
    BottomToTop = sys::XTK_PULL_BOTTOM_TO_TOP as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RevealMode {
    Peek = sys::XTK_REVEAL_PEEK as u32,
    Hidden = sys::XTK_REVEAL_HIDDEN as u32,
    Visible = sys::XTK_REVEAL_VISIBLE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScrollBarIndicator {
    None = sys::XTK_SCROLLBAR_INDICATOR_NONE as u32,
    Touch = sys::XTK_SCROLLBAR_INDICATOR_TOUCH as u32,
    Mouse = sys::XTK_SCROLLBAR_INDICATOR_MOUSE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScrollBarVis {
    Auto = sys::XTK_SCROLLBAR_VIS_AUTO as u32,
    Visible = sys::XTK_SCROLLBAR_VIS_VISIBLE as u32,
    Hidden = sys::XTK_SCROLLBAR_VIS_HIDDEN as u32,
    Disabled = sys::XTK_SCROLLBAR_VIS_DISABLED as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScrollMode {
    Enabled = sys::XTK_SCROLL_MODE_ENABLED as u32,
    Disabled = sys::XTK_SCROLL_MODE_DISABLED as u32,
    Auto = sys::XTK_SCROLL_MODE_AUTO as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SegmentedStyle {
    Default = sys::XTK_SEGMENTED_DEFAULT as u32,
    Pivot = sys::XTK_SEGMENTED_PIVOT as u32,
    Button = sys::XTK_SEGMENTED_BUTTON as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsAlign {
    Right = sys::XTK_SETTINGS_ALIGN_RIGHT as u32,
    Left = sys::XTK_SETTINGS_ALIGN_LEFT as u32,
    Vertical = sys::XTK_SETTINGS_ALIGN_VERTICAL as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsSlot {
    Content = sys::XTK_SETTINGS_SLOT_CONTENT as u32,
    Description = sys::XTK_SETTINGS_SLOT_DESCRIPTION as u32,
    HeaderContent = sys::XTK_SETTINGS_SLOT_HEADER_CONTENT as u32,
    ItemsHeader = sys::XTK_SETTINGS_SLOT_ITEMS_HEADER as u32,
    ItemsFooter = sys::XTK_SETTINGS_SLOT_ITEMS_FOOTER as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SliderSnap {
    Step = sys::XTK_SLIDER_SNAP_STEP as u32,
    Ticks = sys::XTK_SLIDER_SNAP_TICKS as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SortDirection {
    None = sys::XTK_SORT_NONE as u32,
    Ascending = sys::XTK_SORT_ASCENDING as u32,
    Descending = sys::XTK_SORT_DESCENDING as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spectrum {
    HueSaturation = sys::XTK_SPECTRUM_HUE_SATURATION as u32,
    HueValue = sys::XTK_SPECTRUM_HUE_VALUE as u32,
    SaturationValue = sys::XTK_SPECTRUM_SATURATION_VALUE as u32,
    ValueHue = sys::XTK_SPECTRUM_VALUE_HUE as u32,
    SaturationHue = sys::XTK_SPECTRUM_SATURATION_HUE as u32,
    ValueSaturation = sys::XTK_SPECTRUM_VALUE_SATURATION as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpectrumShape {
    Box = sys::XTK_SPECTRUM_BOX as u32,
    Ring = sys::XTK_SPECTRUM_RING as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpinPlacement {
    Hidden = sys::XTK_SPIN_HIDDEN as u32,
    Compact = sys::XTK_SPIN_COMPACT as u32,
    Inline = sys::XTK_SPIN_INLINE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SplitViewDisplayMode {
    Inline = sys::XTK_SPLITVIEW_INLINE as u32,
    CompactInline = sys::XTK_SPLITVIEW_COMPACT_INLINE as u32,
    Overlay = sys::XTK_SPLITVIEW_OVERLAY as u32,
    CompactOverlay = sys::XTK_SPLITVIEW_COMPACT_OVERLAY as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SplitViewPanePlacement {
    Left = sys::XTK_SPLITVIEW_LEFT as u32,
    Right = sys::XTK_SPLITVIEW_RIGHT as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StackDirection {
    Column = sys::XTK_STACK_COLUMN as u32,
    Row = sys::XTK_STACK_ROW as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stretch {
    None = sys::XTK_STRETCH_NONE as u32,
    Fill = sys::XTK_STRETCH_FILL as u32,
    Uniform = sys::XTK_STRETCH_UNIFORM as u32,
    UniformToFill = sys::XTK_STRETCH_UNIFORM_TO_FILL as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TabCloseOverlay {
    Auto = sys::XTK_TAB_CLOSE_AUTO as u32,
    OnHover = sys::XTK_TAB_CLOSE_ON_HOVER as u32,
    Always = sys::XTK_TAB_CLOSE_ALWAYS as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TabNav {
    Local = sys::XTK_TAB_NAV_LOCAL as u32,
    Cycle = sys::XTK_TAB_NAV_CYCLE as u32,
    Once = sys::XTK_TAB_NAV_ONCE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TabWidthMode {
    Equal = sys::XTK_TAB_WIDTH_EQUAL as u32,
    SizeToContent = sys::XTK_TAB_WIDTH_SIZE_TO_CONTENT as u32,
    Compact = sys::XTK_TAB_WIDTH_COMPACT as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TeachTipHeroPlacement {
    Auto = sys::XTK_TIP_HERO_AUTO as u32,
    Top = sys::XTK_TIP_HERO_TOP as u32,
    Bottom = sys::XTK_TIP_HERO_BOTTOM as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TeachingTipPlacement {
    Auto = sys::XTK_TIP_PLACE_AUTO as u32,
    Top = sys::XTK_TIP_PLACE_TOP as u32,
    Bottom = sys::XTK_TIP_PLACE_BOTTOM as u32,
    Left = sys::XTK_TIP_PLACE_LEFT as u32,
    Right = sys::XTK_TIP_PLACE_RIGHT as u32,
    TopRight = sys::XTK_TIP_PLACE_TOP_RIGHT as u32,
    TopLeft = sys::XTK_TIP_PLACE_TOP_LEFT as u32,
    BottomRight = sys::XTK_TIP_PLACE_BOTTOM_RIGHT as u32,
    BottomLeft = sys::XTK_TIP_PLACE_BOTTOM_LEFT as u32,
    LeftTop = sys::XTK_TIP_PLACE_LEFT_TOP as u32,
    LeftBottom = sys::XTK_TIP_PLACE_LEFT_BOTTOM as u32,
    RightTop = sys::XTK_TIP_PLACE_RIGHT_TOP as u32,
    RightBottom = sys::XTK_TIP_PLACE_RIGHT_BOTTOM as u32,
    Center = sys::XTK_TIP_PLACE_CENTER as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TeachingTipTail {
    Auto = sys::XTK_TIP_TAIL_AUTO as u32,
    Visible = sys::XTK_TIP_TAIL_VISIBLE as u32,
    Collapsed = sys::XTK_TIP_TAIL_COLLAPSED as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextAlign {
    Left = sys::XTK_TEXT_LEFT as u32,
    Center = sys::XTK_TEXT_CENTER as u32,
    Right = sys::XTK_TEXT_RIGHT as u32,
    Justify = sys::XTK_TEXT_JUSTIFY as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextTrim {
    None = sys::XTK_TRIM_NONE as u32,
    Char = sys::XTK_TRIM_CHAR as u32,
    CharEllipsis = sys::XTK_TRIM_CHAR_ELLIPSIS as u32,
    Word = sys::XTK_TRIM_WORD as u32,
    WordEllipsis = sys::XTK_TRIM_WORD_ELLIPSIS as u32,
    PathEllipsis = sys::XTK_TRIM_PATH_ELLIPSIS as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeTransitionKind {
    None = sys::XTK_THEME_TRANSITION_NONE as u32,
    Entrance = sys::XTK_THEME_TRANSITION_ENTRANCE as u32,
    AddDelete = sys::XTK_THEME_TRANSITION_ADD_DELETE as u32,
    Content = sys::XTK_THEME_TRANSITION_CONTENT as u32,
    Reorder = sys::XTK_THEME_TRANSITION_REORDER as u32,
    Popup = sys::XTK_THEME_TRANSITION_POPUP as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TickPlacement {
    Inline = sys::XTK_TICK_INLINE as u32,
    TopLeft = sys::XTK_TICK_TOP_LEFT as u32,
    BottomRight = sys::XTK_TICK_BOTTOM_RIGHT as u32,
    Outside = sys::XTK_TICK_OUTSIDE as u32,
    None = sys::XTK_TICK_NONE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TipSlot {
    Hero = sys::XTK_TIP_SLOT_HERO as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleBarSlot {
    LeftHeader = sys::XTK_TITLE_BAR_SLOT_LEFT_HEADER as u32,
    Content = sys::XTK_TITLE_BAR_SLOT_CONTENT as u32,
    RightHeader = sys::XTK_TITLE_BAR_SLOT_RIGHT_HEADER as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreeSelMode {
    Single = sys::XTK_TREE_SELECT_SINGLE as u32,
    None = sys::XTK_TREE_SELECT_NONE as u32,
    Multiple = sys::XTK_TREE_SELECT_MULTIPLE as u32,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VerticalTipPlacement {
    Right = sys::XTK_VTIP_RIGHT as u32,
    Left = sys::XTK_VTIP_LEFT as u32,
    None = sys::XTK_VTIP_NONE as u32,
}

impl A11y {
    pub fn name(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_NAME, Value::Str(v.as_ref().to_owned()))
    }
    pub fn id(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_ID, Value::Str(v.as_ref().to_owned()))
    }
    pub fn help(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_HELP, Value::Str(v.as_ref().to_owned()))
    }
    pub fn desc(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_DESCRIPTION, Value::Str(v.as_ref().to_owned()))
    }
    pub fn status(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_ITEM_STATUS, Value::Str(v.as_ref().to_owned()))
    }
    pub fn item(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_ITEM_TYPE, Value::Str(v.as_ref().to_owned()))
    }
    pub fn ctype(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_CONTROL_TYPE, Value::Str(v.as_ref().to_owned()))
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_ACCELERATOR, Value::Str(v.as_ref().to_owned()))
    }
    pub fn key(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_ACCESS_KEY, Value::Str(v.as_ref().to_owned()))
    }
    pub fn landmark(self, v: Landmark) -> Self {
        self.with(sys::XTK_PROP_A11Y_LANDMARK, Value::Enum(v as u32))
    }
    pub fn landname(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_LANDMARK_NAME, Value::Str(v.as_ref().to_owned()))
    }
    pub fn live(self, v: LiveSetting) -> Self {
        self.with(sys::XTK_PROP_A11Y_LIVE, Value::Enum(v as u32))
    }
    pub fn heading(self, v: HeadingLevel) -> Self {
        self.with(sys::XTK_PROP_A11Y_HEADING, Value::Enum(v as u32))
    }
    pub fn view(self, v: AccessView) -> Self {
        self.with(sys::XTK_PROP_A11Y_VIEW, Value::Enum(v as u32))
    }
    pub fn required(self, v: bool) -> Self {
        self.with(sys::XTK_PROP_A11Y_REQUIRED, Value::Bool(v))
    }
    pub fn valid(self, v: bool) -> Self {
        self.with(sys::XTK_PROP_A11Y_DATA_VALID, Value::Bool(v))
    }
    pub fn peripheral(self, v: bool) -> Self {
        self.with(sys::XTK_PROP_A11Y_PERIPHERAL, Value::Bool(v))
    }
    pub fn dialog(self, v: bool) -> Self {
        self.with(sys::XTK_PROP_A11Y_DIALOG, Value::Bool(v))
    }
    pub fn pos(self, v: i32) -> Self {
        self.with(sys::XTK_PROP_A11Y_POSITION, Value::I32(v))
    }
    pub fn size(self, v: i32) -> Self {
        self.with(sys::XTK_PROP_A11Y_SIZE, Value::I32(v))
    }
    pub fn level(self, v: i32) -> Self {
        self.with(sys::XTK_PROP_A11Y_LEVEL, Value::I32(v))
    }
    pub fn culture(self, v: i32) -> Self {
        self.with(sys::XTK_PROP_A11Y_CULTURE, Value::I32(v))
    }
    pub fn label(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_LABELED_BY, Value::Str(v.as_ref().to_owned()))
    }
    pub fn described(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_DESCRIBED_BY, Value::Str(v.as_ref().to_owned()))
    }
    pub fn flowsto(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_FLOWS_TO, Value::Str(v.as_ref().to_owned()))
    }
    pub fn flowsfrom(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_FLOWS_FROM, Value::Str(v.as_ref().to_owned()))
    }
    pub fn controls(self, v: impl AsRef<str>) -> Self {
        self.with(sys::XTK_PROP_A11Y_CONTROLLED, Value::Str(v.as_ref().to_owned()))
    }
}

pub struct Container<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn container(&self) -> Container<'ui, M> {
        let c = Container(self.el(sys::XTK_CTRL_CONTAINER, &raw const sys::flux_ctrl_container));
        c
    }
}

impl<'ui, M: 'static> Container<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn items(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_ITEMS, Val::Enum(v as u32));
        self
    }
    pub fn justify(self, v: FlexJustify) -> Self {
        self.0.prop(sys::XTK_PROP_JUSTIFY_CONTENT, Val::Enum(v as u32));
        self
    }
    pub fn gap(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GAP, Val::F32(v.f32()));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn fill(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FILL, Val::Bool(v));
        self
    }
    pub fn fitw(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_WIDTH, Val::Bool(v));
        self
    }
    pub fn fith(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_HEIGHT, Val::Bool(v));
        self
    }
    pub fn wrap(self, v: FlexWrap) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP, Val::Enum(v as u32));
        self
    }
    pub fn drop(self, v: DropOperation) -> Self {
        self.0.prop(sys::XTK_PROP_DROP_OPERATION, Val::Enum(v as u32));
        self
    }
    pub fn dragtext(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_TEXT, v.as_ref());
        self
    }
    pub fn dragfiles(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_FILES, v.as_ref());
        self
    }
    pub fn flow(self, v: Direction) -> Self {
        self.0.prop(sys::XTK_PROP_FLOW_DIRECTION, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_draghover(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_HOVER, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_dropfiles(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_FILES, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_droptext(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_TEXT, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_dragcompleted(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_COMPLETED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Container<'ui, M>> for El<'ui, M> {
    fn from(c: Container<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Container<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Text<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn text(&self, text: impl AsRef<str>) -> Text<'ui, M> {
        let c = Text(self.el(sys::XTK_CTRL_TEXT, &raw const sys::flux_ctrl_text));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Text<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn fontsize(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_FONT_SIZE, Val::F32(v.f32()));
        self
    }
    pub fn fontweight(self, v: FontWeight) -> Self {
        self.0.prop(sys::XTK_PROP_FONT_WEIGHT, Val::Enum(v as u32));
        self
    }
    pub fn fontstyle(self, v: FontStyle) -> Self {
        self.0.prop(sys::XTK_PROP_FONT_STYLE, Val::Enum(v as u32));
        self
    }
    pub fn decorations(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TEXT_DECORATIONS, Val::I32(v));
        self
    }
    pub fn textalign(self, v: TextAlign) -> Self {
        self.0.prop(sys::XTK_PROP_TEXT_ALIGN, Val::Enum(v as u32));
        self
    }
    pub fn fg(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_FOREGROUND, Val::Color(v));
        self
    }
    pub fn maxlines(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_LINES, Val::I32(v));
        self
    }
    pub fn trim(self, v: TextTrim) -> Self {
        self.0.prop(sys::XTK_PROP_TEXT_TRIM, Val::Enum(v as u32));
        self
    }
    pub fn textwrap(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TEXT_WRAP, Val::Bool(v));
        self
    }
    pub fn selectable(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTABLE, Val::Bool(v));
        self
    }
    pub fn fontfamily(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_FONT_FAMILY, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Text<'ui, M>> for El<'ui, M> {
    fn from(c: Text<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Text<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Button<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn button(&self, text: impl AsRef<str>) -> Button<'ui, M> {
        let c = Button(self.el(sys::XTK_CTRL_BUTTON, &raw const sys::flux_ctrl_button));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Button<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn style(self, v: ButtonStyle) -> Self {
        self.0.prop(sys::XTK_PROP_BUTTON_STYLE, Val::Enum(v as u32));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Button<'ui, M>> for El<'ui, M> {
    fn from(c: Button<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Button<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Toggle<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn toggle(&self, text: impl AsRef<str>) -> Toggle<'ui, M> {
        let c = Toggle(self.el(sys::XTK_CTRL_TOGGLE, &raw const sys::flux_ctrl_toggle));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Toggle<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_BOOL, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Toggle<'ui, M>> for El<'ui, M> {
    fn from(c: Toggle<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Toggle<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Checkbox<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn checkbox(&self, text: impl AsRef<str>) -> Checkbox<'ui, M> {
        let c = Checkbox(self.el(sys::XTK_CTRL_CHECKBOX, &raw const sys::flux_ctrl_checkbox));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Checkbox<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn indeterminate(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_INDETERMINATE, Val::Bool(v));
        self
    }
    pub fn threestate(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_IS_THREE_STATE, Val::Bool(v));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_BOOL, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_state(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_I32, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Checkbox<'ui, M>> for El<'ui, M> {
    fn from(c: Checkbox<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Checkbox<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Radio<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn radio(&self, text: impl AsRef<str>) -> Radio<'ui, M> {
        let c = Radio(self.el(sys::XTK_CTRL_RADIO, &raw const sys::flux_ctrl_radio));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Radio<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn groupname(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_GROUP_NAME, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_BOOL, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Radio<'ui, M>> for El<'ui, M> {
    fn from(c: Radio<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Radio<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Switch<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn toggleswitch(&self) -> Switch<'ui, M> {
        let c = Switch(self.el(sys::XTK_CTRL_SWITCH, &raw const sys::flux_ctrl_switch));
        c
    }
}

impl<'ui, M: 'static> Switch<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn header(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_HEADER, v.as_ref());
        self
    }
    pub fn oncontent(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ON_CONTENT, v.as_ref());
        self
    }
    pub fn offcontent(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_OFF_CONTENT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_BOOL, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Switch<'ui, M>> for El<'ui, M> {
    fn from(c: Switch<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Switch<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Slider<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn slider(&self) -> Slider<'ui, M> {
        let c = Slider(self.el(sys::XTK_CTRL_SLIDER, &raw const sys::flux_ctrl_slider));
        c
    }
}

impl<'ui, M: 'static> Slider<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn min(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_F32, Val::F32(v.f32()));
        self
    }
    pub fn max(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_F32, Val::F32(v.f32()));
        self
    }
    pub fn value(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_VALUE_F32, Val::F32(v.f32()));
        self
    }
    pub fn step(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STEP_F32, Val::F32(v.f32()));
        self
    }
    pub fn tick(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_TICK_FREQUENCY, Val::F32(v.f32()));
        self
    }
    pub fn tickplace(self, v: TickPlacement) -> Self {
        self.0.prop(sys::XTK_PROP_TICK_PLACEMENT, Val::Enum(v as u32));
        self
    }
    pub fn snapsto(self, v: SliderSnap) -> Self {
        self.0.prop(sys::XTK_PROP_SLIDER_SNAPS_TO, Val::Enum(v as u32));
        self
    }
    pub fn smallchange(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SMALL_CHANGE, Val::F32(v.f32()));
        self
    }
    pub fn largechange(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_LARGE_CHANGE, Val::F32(v.f32()));
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn range(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_IS_RANGE, Val::Bool(v));
        self
    }
    pub fn rangestart(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_RANGE_START, Val::F32(v.f32()));
        self
    }
    pub fn rangeend(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_RANGE_END, Val::F32(v.f32()));
        self
    }
    pub fn reversed(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_DIRECTION_REVERSED, Val::Bool(v));
        self
    }
    pub fn thumbtip(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_THUMB_TOOLTIP, Val::Bool(v));
        self
    }
    pub fn vtip(self, v: VerticalTipPlacement) -> Self {
        self.0.prop(sys::XTK_PROP_VERTICAL_TIP_PLACEMENT, Val::Enum(v as u32));
        self
    }
    pub fn header(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_HEADER, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(f32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_F32, move |p| f(payload::f32_(p)));
        self
    }
    pub fn on_range(self, f: impl Fn(f32, f32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_RANGE, move |p| {
            let (a, b) = payload::range(p);
            f(a, b)
        });
        self
    }
    pub fn on_thumbstart(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_THUMB_DRAG_START, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_thumbend(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_THUMB_DRAG_END, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Slider<'ui, M>> for El<'ui, M> {
    fn from(c: Slider<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Slider<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Textbox<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn textbox(&self, text: impl AsRef<str>) -> Textbox<'ui, M> {
        let c = Textbox(self.el(sys::XTK_CTRL_TEXTBOX, &raw const sys::flux_ctrl_textbox));
        c.0.text(sys::XTK_PROP_PLACEHOLDER, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Textbox<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn multiline(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_MULTILINE, Val::Bool(v));
        self
    }
    pub fn readonly(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_READ_ONLY, Val::Bool(v));
        self
    }
    pub fn header(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_HEADER, v.as_ref());
        self
    }
    pub fn description(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DESCRIPTION, v.as_ref());
        self
    }
    pub fn maxlength(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_LENGTH, Val::I32(v));
        self
    }
    pub fn textalign(self, v: TextAlign) -> Self {
        self.0.prop(sys::XTK_PROP_TEXT_ALIGN, Val::Enum(v as u32));
        self
    }
    pub fn textwrap(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TEXT_WRAP, Val::Bool(v));
        self
    }
    pub fn casing(self, v: Casing) -> Self {
        self.0.prop(sys::XTK_PROP_CHARACTER_CASING, Val::Enum(v as u32));
        self
    }
    pub fn selstart(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_START, Val::I32(v));
        self
    }
    pub fn sellength(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_LENGTH, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_STRING, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_selection(self, f: impl Fn(f32, f32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECTION_CHANGED, move |p| {
            let (a, b) = payload::range(p);
            f(a, b)
        });
        self
    }
    pub fn on_paste(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_PASTE, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Textbox<'ui, M>> for El<'ui, M> {
    fn from(c: Textbox<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Textbox<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Scroll<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn scroll(&self) -> Scroll<'ui, M> {
        let c = Scroll(self.el(sys::XTK_CTRL_SCROLL, &raw const sys::flux_ctrl_scroll));
        c.0.prop(sys::XTK_PROP_FILL, Val::Bool(true));
        c.0.prop(sys::XTK_PROP_ALIGN_ITEMS, Val::Enum(sys::XENT_FLEX_ALIGN_STRETCH as u32));
        c
    }
}

impl<'ui, M: 'static> Scroll<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn items(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_ITEMS, Val::Enum(v as u32));
        self
    }
    pub fn justify(self, v: FlexJustify) -> Self {
        self.0.prop(sys::XTK_PROP_JUSTIFY_CONTENT, Val::Enum(v as u32));
        self
    }
    pub fn gap(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GAP, Val::F32(v.f32()));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn fill(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FILL, Val::Bool(v));
        self
    }
    pub fn fitw(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_WIDTH, Val::Bool(v));
        self
    }
    pub fn fith(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_HEIGHT, Val::Bool(v));
        self
    }
    pub fn wrap(self, v: FlexWrap) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP, Val::Enum(v as u32));
        self
    }
    pub fn x(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_X, Val::F32(v.f32()));
        self
    }
    pub fn y(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_Y, Val::F32(v.f32()));
        self
    }
    pub fn hbar(self, v: ScrollBarVis) -> Self {
        self.0.prop(sys::XTK_PROP_H_SCROLLBAR_VIS, Val::Enum(v as u32));
        self
    }
    pub fn vbar(self, v: ScrollBarVis) -> Self {
        self.0.prop(sys::XTK_PROP_V_SCROLLBAR_VIS, Val::Enum(v as u32));
        self
    }
    pub fn hmode(self, v: ScrollMode) -> Self {
        self.0.prop(sys::XTK_PROP_H_SCROLL_MODE, Val::Enum(v as u32));
        self
    }
    pub fn vmode(self, v: ScrollMode) -> Self {
        self.0.prop(sys::XTK_PROP_V_SCROLL_MODE, Val::Enum(v as u32));
        self
    }
    pub fn hanchor(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_H_ANCHOR_RATIO, Val::F32(v.f32()));
        self
    }
    pub fn vanchor(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_V_ANCHOR_RATIO, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_scroll(self, f: impl Fn(ScrollPos) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SCROLL, move |p| f(payload::scroll(p)));
        self
    }
    pub fn on_scrollend(self, f: impl Fn(ScrollPos) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SCROLL_COMPLETED, move |p| f(payload::scroll(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Scroll<'ui, M>> for El<'ui, M> {
    fn from(c: Scroll<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Scroll<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Image<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn image(&self) -> Image<'ui, M> {
        let c = Image(self.el(sys::XTK_CTRL_IMAGE, &raw const sys::flux_ctrl_image));
        c
    }
}

impl<'ui, M: 'static> Image<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn src(self, v: u64) -> Self {
        self.0.prop(sys::XTK_PROP_IMAGE_SOURCE, Val::Resource(v));
        self
    }
    pub fn fit(self, v: ImageStretch) -> Self {
        self.0.prop(sys::XTK_PROP_IMAGE_STRETCH, Val::Enum(v as u32));
        self
    }
    pub fn nl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_NINE_GRID_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn nt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_NINE_GRID_TOP, Val::F32(v.f32()));
        self
    }
    pub fn nr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_NINE_GRID_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn nb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_NINE_GRID_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_opened(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_IMAGE_OPENED, msg);
        self
    }
    pub fn on_failed(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_IMAGE_FAILED, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Image<'ui, M>> for El<'ui, M> {
    fn from(c: Image<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Image<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Progress<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn progress(&self) -> Progress<'ui, M> {
        let c = Progress(self.el(sys::XTK_CTRL_PROGRESS, &raw const sys::flux_ctrl_progress));
        c
    }
}

impl<'ui, M: 'static> Progress<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn min(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_F32, Val::F32(v.f32()));
        self
    }
    pub fn max(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_F32, Val::F32(v.f32()));
        self
    }
    pub fn value(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_VALUE_F32, Val::F32(v.f32()));
        self
    }
    pub fn indeterminate(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_INDETERMINATE, Val::Bool(v));
        self
    }
    pub fn state(self, v: ProgressState) -> Self {
        self.0.prop(sys::XTK_PROP_PROGRESS_STATE, Val::Enum(v as u32));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn border_width(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PROGRESS_BORDER_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Progress<'ui, M>> for El<'ui, M> {
    fn from(c: Progress<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Progress<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct List<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn list(&self) -> List<'ui, M> {
        let c = List(self.el(sys::XTK_CTRL_LIST, &raw const sys::flux_ctrl_list));
        c
    }
}

impl<'ui, M: 'static> List<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn itemh(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn itemw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn ncol(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_COLUMN_COUNT, Val::I32(v));
        self
    }
    pub fn mode(self, v: ListSelMode) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_MODE, Val::Enum(v as u32));
        self
    }
    pub fn first(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_REALIZED_FIRST, Val::I32(v));
        self
    }
    pub fn rectsel(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_RECTANGLE_SELECTION, Val::Bool(v));
        self
    }
    pub fn multicheck(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_MULTI_CHECKBOX, Val::Bool(v));
        self
    }
    pub fn followfocus(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_FOLLOWS_FOCUS, Val::Bool(v));
        self
    }
    pub fn cachelen(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CACHE_LENGTH, Val::F32(v.f32()));
        self
    }
    pub fn contentw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CONTENT_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn x(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_X, Val::F32(v.f32()));
        self
    }
    pub fn y(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_Y, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn selranges(self, v: &[SelRange]) -> Self {
        self.0.arena().set_selranges(self.0.id, sys::XTK_PROP_SELECTED_RANGES, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_selectranges(self, f: impl Fn(Vec<SelRange>, i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT_RANGES, move |p| {
            let (a, b) = payload::ranges(p);
            f(a, b)
        });
        self
    }
    pub fn on_invoke(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_INVOKE, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_scroll(self, f: impl Fn(ScrollPos) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SCROLL, move |p| f(payload::scroll(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<E: Into<El<'ui, M>>>(self, count: usize, item: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.items(count, move |ui, i| item(ui, i).into());
        self
    }
    pub fn groups<E: Into<El<'ui, M>>>(self, counts: &[i32], header: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.groups(counts, move |ui, g| header(ui, g).into());
        self
    }
    pub fn names<S: AsRef<str>>(self, names: impl IntoIterator<Item = S>) -> Self {
        self.0.model(|_| Model::Strings(names.into_iter().map(|s| s.as_ref().to_owned()).collect()));
        self
    }
}

impl<'ui, M: 'static> From<List<'ui, M>> for El<'ui, M> {
    fn from(c: List<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for List<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Tab<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn tab(&self) -> Tab<'ui, M> {
        let c = Tab(self.el(sys::XTK_CTRL_TAB, &raw const sys::flux_ctrl_tab));
        c
    }
}

impl<'ui, M: 'static> Tab<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Tab<'ui, M>> for El<'ui, M> {
    fn from(c: Tab<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Tab<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Card<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn card(&self) -> Card<'ui, M> {
        let c = Card(self.el(sys::XTK_CTRL_CARD, &raw const sys::flux_ctrl_card));
        c.0.prop(sys::XTK_PROP_FILL, Val::Bool(false));
        c
    }
}

impl<'ui, M: 'static> Card<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn items(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_ITEMS, Val::Enum(v as u32));
        self
    }
    pub fn justify(self, v: FlexJustify) -> Self {
        self.0.prop(sys::XTK_PROP_JUSTIFY_CONTENT, Val::Enum(v as u32));
        self
    }
    pub fn gap(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GAP, Val::F32(v.f32()));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn fill(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FILL, Val::Bool(v));
        self
    }
    pub fn fitw(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_WIDTH, Val::Bool(v));
        self
    }
    pub fn fith(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_HEIGHT, Val::Bool(v));
        self
    }
    pub fn wrap(self, v: FlexWrap) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP, Val::Enum(v as u32));
        self
    }
    pub fn drop(self, v: DropOperation) -> Self {
        self.0.prop(sys::XTK_PROP_DROP_OPERATION, Val::Enum(v as u32));
        self
    }
    pub fn dragtext(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_TEXT, v.as_ref());
        self
    }
    pub fn dragfiles(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_FILES, v.as_ref());
        self
    }
    pub fn flow(self, v: Direction) -> Self {
        self.0.prop(sys::XTK_PROP_FLOW_DIRECTION, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_draghover(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_HOVER, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_dropfiles(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_FILES, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_droptext(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_TEXT, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_dragcompleted(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_COMPLETED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Card<'ui, M>> for El<'ui, M> {
    fn from(c: Card<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Card<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Divider<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn divider(&self) -> Divider<'ui, M> {
        let c = Divider(self.el(sys::XTK_CTRL_DIVIDER, &raw const sys::flux_ctrl_divider));
        c
    }
}

impl<'ui, M: 'static> Divider<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Divider<'ui, M>> for El<'ui, M> {
    fn from(c: Divider<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Divider<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Canvas<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn canvas(&self) -> Canvas<'ui, M> {
        let c = Canvas(self.el(sys::XTK_CTRL_CANVAS, &raw const sys::flux_ctrl_canvas));
        c
    }
}

impl<'ui, M: 'static> Canvas<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn dl(self, v: &[u8]) -> Self {
        self.0.arena().set_bytes(self.0.id, sys::XTK_PROP_CANVAS_DL, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Canvas<'ui, M>> for El<'ui, M> {
    fn from(c: Canvas<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Canvas<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Password<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn password(&self, text: impl AsRef<str>) -> Password<'ui, M> {
        let c = Password(self.el(sys::XTK_CTRL_PASSWORD, &raw const sys::flux_ctrl_password));
        c.0.text(sys::XTK_PROP_PLACEHOLDER, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Password<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn header(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_HEADER, v.as_ref());
        self
    }
    pub fn description(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DESCRIPTION, v.as_ref());
        self
    }
    pub fn maxlength(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_LENGTH, Val::I32(v));
        self
    }
    pub fn passwordchar(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_PASSWORD_CHAR, v.as_ref());
        self
    }
    pub fn reveal(self, v: RevealMode) -> Self {
        self.0.prop(sys::XTK_PROP_REVEAL_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_STRING, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Password<'ui, M>> for El<'ui, M> {
    fn from(c: Password<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Password<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Number<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn number(&self) -> Number<'ui, M> {
        let c = Number(self.el(sys::XTK_CTRL_NUMBER, &raw const sys::flux_ctrl_number));
        c
    }
}

impl<'ui, M: 'static> Number<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn value(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_VALUE_F64, Val::F64(v.f64()));
        self
    }
    pub fn min(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_F64, Val::F64(v.f64()));
        self
    }
    pub fn max(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_F64, Val::F64(v.f64()));
        self
    }
    pub fn step(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STEP_F64, Val::F64(v.f64()));
        self
    }
    pub fn spin(self, v: SpinPlacement) -> Self {
        self.0.prop(sys::XTK_PROP_SPIN_PLACEMENT, Val::Enum(v as u32));
        self
    }
    pub fn largestep(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_LARGE_STEP_F64, Val::F64(v.f64()));
        self
    }
    pub fn validation(self, v: NumberValidation) -> Self {
        self.0.prop(sys::XTK_PROP_VALIDATION_MODE, Val::Enum(v as u32));
        self
    }
    pub fn wrapenabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP_ENABLED, Val::Bool(v));
        self
    }
    pub fn expression(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ACCEPTS_EXPRESSION, Val::Bool(v));
        self
    }
    pub fn placeholder(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_PLACEHOLDER, v.as_ref());
        self
    }
    pub fn textalign(self, v: TextAlign) -> Self {
        self.0.prop(sys::XTK_PROP_TEXT_ALIGN, Val::Enum(v as u32));
        self
    }
    pub fn header(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_HEADER, v.as_ref());
        self
    }
    pub fn description(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DESCRIPTION, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(f64) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_F64, move |p| f(payload::f64_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Number<'ui, M>> for El<'ui, M> {
    fn from(c: Number<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Number<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Link<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn link(&self, text: impl AsRef<str>) -> Link<'ui, M> {
        let c = Link(self.el(sys::XTK_CTRL_LINK, &raw const sys::flux_ctrl_link));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Link<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn url(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_URL, v.as_ref());
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Link<'ui, M>> for El<'ui, M> {
    fn from(c: Link<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Link<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Repeat<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn repeat(&self, text: impl AsRef<str>) -> Repeat<'ui, M> {
        let c = Repeat(self.el(sys::XTK_CTRL_REPEAT, &raw const sys::flux_ctrl_repeat));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Repeat<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn style(self, v: ButtonStyle) -> Self {
        self.0.prop(sys::XTK_PROP_BUTTON_STYLE, Val::Enum(v as u32));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn delay(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_REPEAT_DELAY, Val::I32(v));
        self
    }
    pub fn interval(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_REPEAT_INTERVAL, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Repeat<'ui, M>> for El<'ui, M> {
    fn from(c: Repeat<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Repeat<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Progressring<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn progressring(&self) -> Progressring<'ui, M> {
        let c = Progressring(self.el(sys::XTK_CTRL_PROGRESSRING, &raw const sys::flux_ctrl_progressring));
        c
    }
}

impl<'ui, M: 'static> Progressring<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn min(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_F32, Val::F32(v.f32()));
        self
    }
    pub fn max(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_F32, Val::F32(v.f32()));
        self
    }
    pub fn value(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_VALUE_F32, Val::F32(v.f32()));
        self
    }
    pub fn indeterminate(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_INDETERMINATE, Val::Bool(v));
        self
    }
    pub fn state(self, v: ProgressState) -> Self {
        self.0.prop(sys::XTK_PROP_PROGRESS_STATE, Val::Enum(v as u32));
        self
    }
    pub fn active(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_PROGRESS_ACTIVE, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Progressring<'ui, M>> for El<'ui, M> {
    fn from(c: Progressring<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Progressring<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Badge<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn badge(&self) -> Badge<'ui, M> {
        let c = Badge(self.el(sys::XTK_CTRL_BADGE, &raw const sys::flux_ctrl_badge));
        c
    }
}

impl<'ui, M: 'static> Badge<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn badgemode(self, v: BadgeMode) -> Self {
        self.0.prop(sys::XTK_PROP_BADGE_MODE, Val::Enum(v as u32));
        self
    }
    pub fn value(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_BADGE_VALUE, Val::I32(v));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Badge<'ui, M>> for El<'ui, M> {
    fn from(c: Badge<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Badge<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Tooltip<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn tooltip(&self) -> Tooltip<'ui, M> {
        let c = Tooltip(self.el(sys::XTK_CTRL_TOOLTIP, &raw const sys::flux_ctrl_tooltip));
        c
    }
}

impl<'ui, M: 'static> Tooltip<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn open(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN, Val::Bool(v));
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn placement(self, v: FlyoutPlacement) -> Self {
        self.0.prop(sys::XTK_PROP_PLACEMENT, Val::Enum(v as u32));
        self
    }
    pub fn showmode(self, v: FlyoutShowMode) -> Self {
        self.0.prop(sys::XTK_PROP_SHOW_MODE, Val::Enum(v as u32));
        self
    }
    pub fn overlaymode(self, v: LightDismissOverlay) -> Self {
        self.0.prop(sys::XTK_PROP_OVERLAY_MODE, Val::Enum(v as u32));
        self
    }
    pub fn openanim(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN_CLOSE_ANIM, Val::Bool(v));
        self
    }
    pub fn offsetx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_OFFSET_X, Val::F32(v.f32()));
        self
    }
    pub fn offsety(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_OFFSET_Y, Val::F32(v.f32()));
        self
    }
    pub fn targetid(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TARGET_ID, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_opened(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENED, msg);
        self
    }
    pub fn on_closed(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSED, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Tooltip<'ui, M>> for El<'ui, M> {
    fn from(c: Tooltip<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Tooltip<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Flyout<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn flyout(&self) -> Flyout<'ui, M> {
        let c = Flyout(self.el(sys::XTK_CTRL_FLYOUT, &raw const sys::flux_ctrl_flyout));
        c
    }
}

impl<'ui, M: 'static> Flyout<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn open(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN, Val::Bool(v));
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn placement(self, v: FlyoutPlacement) -> Self {
        self.0.prop(sys::XTK_PROP_PLACEMENT, Val::Enum(v as u32));
        self
    }
    pub fn showmode(self, v: FlyoutShowMode) -> Self {
        self.0.prop(sys::XTK_PROP_SHOW_MODE, Val::Enum(v as u32));
        self
    }
    pub fn overlaymode(self, v: LightDismissOverlay) -> Self {
        self.0.prop(sys::XTK_PROP_OVERLAY_MODE, Val::Enum(v as u32));
        self
    }
    pub fn openanim(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN_CLOSE_ANIM, Val::Bool(v));
        self
    }
    pub fn offsetx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_OFFSET_X, Val::F32(v.f32()));
        self
    }
    pub fn offsety(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_OFFSET_Y, Val::F32(v.f32()));
        self
    }
    pub fn targetid(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TARGET_ID, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_opening(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENING, msg);
        self
    }
    pub fn on_opened(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENED, msg);
        self
    }
    pub fn on_closing(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSING, msg);
        self
    }
    pub fn on_closed(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSED, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Flyout<'ui, M>> for El<'ui, M> {
    fn from(c: Flyout<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Flyout<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Menufly<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn menufly(&self) -> Menufly<'ui, M> {
        let c = Menufly(self.el(sys::XTK_CTRL_MENUFLY, &raw const sys::flux_ctrl_menufly));
        c
    }
}

impl<'ui, M: 'static> Menufly<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn open(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN, Val::Bool(v));
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn placement(self, v: FlyoutPlacement) -> Self {
        self.0.prop(sys::XTK_PROP_PLACEMENT, Val::Enum(v as u32));
        self
    }
    pub fn showmode(self, v: FlyoutShowMode) -> Self {
        self.0.prop(sys::XTK_PROP_SHOW_MODE, Val::Enum(v as u32));
        self
    }
    pub fn overlaymode(self, v: LightDismissOverlay) -> Self {
        self.0.prop(sys::XTK_PROP_OVERLAY_MODE, Val::Enum(v as u32));
        self
    }
    pub fn openanim(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN_CLOSE_ANIM, Val::Bool(v));
        self
    }
    pub fn offsetx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_OFFSET_X, Val::F32(v.f32()));
        self
    }
    pub fn offsety(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_OFFSET_Y, Val::F32(v.f32()));
        self
    }
    pub fn targetid(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TARGET_ID, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_opening(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENING, msg);
        self
    }
    pub fn on_opened(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENED, msg);
        self
    }
    pub fn on_closing(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSING, msg);
        self
    }
    pub fn on_closed(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSED, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Menufly<'ui, M>> for El<'ui, M> {
    fn from(c: Menufly<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Menufly<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Dropdown<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn dropdown(&self, text: impl AsRef<str>) -> Dropdown<'ui, M> {
        let c = Dropdown(self.el(sys::XTK_CTRL_DROPDOWN, &raw const sys::flux_ctrl_dropdown));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Dropdown<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn style(self, v: ButtonStyle) -> Self {
        self.0.prop(sys::XTK_PROP_BUTTON_STYLE, Val::Enum(v as u32));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        let fly = self.0.fresh(sys::XTK_CTRL_MENUFLY, &raw const sys::flux_ctrl_menufly);
        items.attach(&fly);
        self.0.kid(fly.id);
        self
    }
}

impl<'ui, M: 'static> From<Dropdown<'ui, M>> for El<'ui, M> {
    fn from(c: Dropdown<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Dropdown<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Split<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn split(&self, text: impl AsRef<str>) -> Split<'ui, M> {
        let c = Split(self.el(sys::XTK_CTRL_SPLIT, &raw const sys::flux_ctrl_split));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Split<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn style(self, v: ButtonStyle) -> Self {
        self.0.prop(sys::XTK_PROP_BUTTON_STYLE, Val::Enum(v as u32));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        let fly = self.0.fresh(sys::XTK_CTRL_MENUFLY, &raw const sys::flux_ctrl_menufly);
        items.attach(&fly);
        self.0.kid(fly.id);
        self
    }
}

impl<'ui, M: 'static> From<Split<'ui, M>> for El<'ui, M> {
    fn from(c: Split<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Split<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Combo<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn combo(&self, text: impl AsRef<str>) -> Combo<'ui, M> {
        let c = Combo(self.el(sys::XTK_CTRL_COMBO, &raw const sys::flux_ctrl_combo));
        c.0.text(sys::XTK_PROP_PLACEHOLDER, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Combo<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn editable(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_IS_EDITABLE, Val::Bool(v));
        self
    }
    pub fn open(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN, Val::Bool(v));
        self
    }
    pub fn maxdropdownh(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_DROPDOWN_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn textsearch(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TEXT_SEARCH, Val::Bool(v));
        self
    }
    pub fn header(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_HEADER, v.as_ref());
        self
    }
    pub fn description(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DESCRIPTION, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_submit(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SUBMIT_STRING, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_open(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_OPEN, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<S: AsRef<str>>(self, items: impl IntoIterator<Item = S>) -> Self {
        self.0.model(|_| Model::Strings(items.into_iter().map(|s| s.as_ref().to_owned()).collect()));
        self
    }
}

impl<'ui, M: 'static> From<Combo<'ui, M>> for El<'ui, M> {
    fn from(c: Combo<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Combo<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Expander<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn expander(&self, text: impl AsRef<str>) -> Expander<'ui, M> {
        let c = Expander(self.el(sys::XTK_CTRL_EXPANDER, &raw const sys::flux_ctrl_expander));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Expander<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn contenth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CONTENT_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn direction(self, v: ExpandDirection) -> Self {
        self.0.prop(sys::XTK_PROP_EXPAND_DIRECTION, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_toggle(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_TOGGLE, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_expanding(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_EXPANDING, msg);
        self
    }
    pub fn on_collapsed(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_COLLAPSED, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Expander<'ui, M>> for El<'ui, M> {
    fn from(c: Expander<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Expander<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Exphead<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn exphead(&self) -> Exphead<'ui, M> {
        let c = Exphead(self.el(sys::XTK_CTRL_EXPHEAD, &raw const sys::flux_ctrl_exphead));
        c
    }
}

impl<'ui, M: 'static> Exphead<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn selected(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED, Val::Bool(v));
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn menukind(self, v: MenuItemKind) -> Self {
        self.0.prop(sys::XTK_PROP_MENU_ITEM_KIND, Val::Enum(v as u32));
        self
    }
    pub fn groupname(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_GROUP_NAME, v.as_ref());
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Exphead<'ui, M>> for El<'ui, M> {
    fn from(c: Exphead<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Exphead<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Expbody<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn expbody(&self) -> Expbody<'ui, M> {
        let c = Expbody(self.el(sys::XTK_CTRL_EXPBODY, &raw const sys::flux_ctrl_expbody));
        c
    }
}

impl<'ui, M: 'static> Expbody<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn items(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_ITEMS, Val::Enum(v as u32));
        self
    }
    pub fn justify(self, v: FlexJustify) -> Self {
        self.0.prop(sys::XTK_PROP_JUSTIFY_CONTENT, Val::Enum(v as u32));
        self
    }
    pub fn gap(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GAP, Val::F32(v.f32()));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn fill(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FILL, Val::Bool(v));
        self
    }
    pub fn fitw(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_WIDTH, Val::Bool(v));
        self
    }
    pub fn fith(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_HEIGHT, Val::Bool(v));
        self
    }
    pub fn wrap(self, v: FlexWrap) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP, Val::Enum(v as u32));
        self
    }
    pub fn drop(self, v: DropOperation) -> Self {
        self.0.prop(sys::XTK_PROP_DROP_OPERATION, Val::Enum(v as u32));
        self
    }
    pub fn dragtext(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_TEXT, v.as_ref());
        self
    }
    pub fn dragfiles(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_FILES, v.as_ref());
        self
    }
    pub fn flow(self, v: Direction) -> Self {
        self.0.prop(sys::XTK_PROP_FLOW_DIRECTION, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_draghover(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_HOVER, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_dropfiles(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_FILES, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_droptext(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_TEXT, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_dragcompleted(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_COMPLETED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Expbody<'ui, M>> for El<'ui, M> {
    fn from(c: Expbody<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Expbody<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Infobar<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn infobar(&self, text: impl AsRef<str>) -> Infobar<'ui, M> {
        let c = Infobar(self.el(sys::XTK_CTRL_INFOBAR, &raw const sys::flux_ctrl_infobar));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Infobar<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn message(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_MESSAGE, v.as_ref());
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn severity(self, v: InfoBarSeverity) -> Self {
        self.0.prop(sys::XTK_PROP_SEVERITY, Val::Enum(v as u32));
        self
    }
    pub fn closable(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CLOSABLE, Val::Bool(v));
        self
    }
    pub fn open(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN, Val::Bool(v));
        self
    }
    pub fn iconvisible(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ICON_VISIBLE, Val::Bool(v));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn action(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACTION_TEXT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_close(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CLOSE, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_opened(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENED, msg);
        self
    }
    pub fn on_closing(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSING, msg);
        self
    }
    pub fn on_closed(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSED, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Infobar<'ui, M>> for El<'ui, M> {
    fn from(c: Infobar<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Infobar<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Dialog<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn dialog(&self, text: impl AsRef<str>) -> Dialog<'ui, M> {
        let c = Dialog(self.el(sys::XTK_CTRL_DIALOG, &raw const sys::flux_ctrl_dialog));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Dialog<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn primary(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_PRIMARY_TEXT, v.as_ref());
        self
    }
    pub fn secondary(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_SECONDARY_TEXT, v.as_ref());
        self
    }
    pub fn close(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_CLOSE_TEXT, v.as_ref());
        self
    }
    pub fn contenth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CONTENT_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn default_button(self, v: DialogButton) -> Self {
        self.0.prop(sys::XTK_PROP_DIALOG_DEFAULT_BUTTON, Val::Enum(v as u32));
        self
    }
    pub fn open(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN, Val::Bool(v));
        self
    }
    pub fn primary_enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_PRIMARY_ENABLED, Val::Bool(v));
        self
    }
    pub fn secondary_enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SECONDARY_ENABLED, Val::Bool(v));
        self
    }
    pub fn full_size(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FULL_SIZE, Val::Bool(v));
        self
    }
    pub fn closable(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CLOSABLE, Val::Bool(v));
        self
    }
    pub fn defer_close(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_DEFER_CLOSE, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_close(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CLOSE, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_opened(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENED, msg);
        self
    }
    pub fn on_closing(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSING, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Dialog<'ui, M>> for El<'ui, M> {
    fn from(c: Dialog<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Dialog<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Dialogbody<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn dialogbody(&self) -> Dialogbody<'ui, M> {
        let c = Dialogbody(self.el(sys::XTK_CTRL_DIALOGBODY, &raw const sys::flux_ctrl_dialogbody));
        c
    }
}

impl<'ui, M: 'static> Dialogbody<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn items(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_ITEMS, Val::Enum(v as u32));
        self
    }
    pub fn justify(self, v: FlexJustify) -> Self {
        self.0.prop(sys::XTK_PROP_JUSTIFY_CONTENT, Val::Enum(v as u32));
        self
    }
    pub fn gap(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GAP, Val::F32(v.f32()));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn fill(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FILL, Val::Bool(v));
        self
    }
    pub fn fitw(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_WIDTH, Val::Bool(v));
        self
    }
    pub fn fith(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_HEIGHT, Val::Bool(v));
        self
    }
    pub fn wrap(self, v: FlexWrap) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP, Val::Enum(v as u32));
        self
    }
    pub fn drop(self, v: DropOperation) -> Self {
        self.0.prop(sys::XTK_PROP_DROP_OPERATION, Val::Enum(v as u32));
        self
    }
    pub fn dragtext(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_TEXT, v.as_ref());
        self
    }
    pub fn dragfiles(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_FILES, v.as_ref());
        self
    }
    pub fn flow(self, v: Direction) -> Self {
        self.0.prop(sys::XTK_PROP_FLOW_DIRECTION, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_draghover(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_HOVER, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_dropfiles(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_FILES, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_droptext(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_TEXT, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_dragcompleted(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_COMPLETED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Dialogbody<'ui, M>> for El<'ui, M> {
    fn from(c: Dialogbody<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Dialogbody<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Menubar<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn menubar(&self) -> Menubar<'ui, M> {
        let c = Menubar(self.el(sys::XTK_CTRL_MENUBAR, &raw const sys::flux_ctrl_menubar));
        c
    }
}

impl<'ui, M: 'static> Menubar<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Menubar<'ui, M>> for El<'ui, M> {
    fn from(c: Menubar<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Menubar<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Menuitem<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn menuitem(&self, text: impl AsRef<str>) -> Menuitem<'ui, M> {
        let c = Menuitem(self.el(sys::XTK_CTRL_MENUITEM, &raw const sys::flux_ctrl_menuitem));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Menuitem<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn selected(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED, Val::Bool(v));
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn menukind(self, v: MenuItemKind) -> Self {
        self.0.prop(sys::XTK_PROP_MENU_ITEM_KIND, Val::Enum(v as u32));
        self
    }
    pub fn groupname(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_GROUP_NAME, v.as_ref());
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_change(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_BOOL, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Menuitem<'ui, M>> for El<'ui, M> {
    fn from(c: Menuitem<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Menuitem<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Nav<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn nav(&self) -> Nav<'ui, M> {
        let c = Nav(self.el(sys::XTK_CTRL_NAV, &raw const sys::flux_ctrl_nav));
        c
    }
}

impl<'ui, M: 'static> Nav<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn display(self, v: NavPaneMode) -> Self {
        self.0.prop(sys::XTK_PROP_DISPLAY_MODE, Val::Enum(v as u32));
        self
    }
    pub fn settings_visible(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SETTINGS_VISIBLE, Val::Bool(v));
        self
    }
    pub fn pane_title(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_PANE_TITLE, v.as_ref());
        self
    }
    pub fn always_show_header(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ALWAYS_SHOW_HEADER, Val::Bool(v));
        self
    }
    pub fn back_button(self, v: NavBackButton) -> Self {
        self.0.prop(sys::XTK_PROP_NAV_BACK_BUTTON, Val::Enum(v as u32));
        self
    }
    pub fn back_enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_NAV_BACK_ENABLED, Val::Bool(v));
        self
    }
    pub fn showtoggle(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SHOW_PANE_TOGGLE, Val::Bool(v));
        self
    }
    pub fn openlen(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN_PANE_LENGTH, Val::F32(v.f32()));
        self
    }
    pub fn compactlen(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_COMPACT_PANE_LENGTH, Val::F32(v.f32()));
        self
    }
    pub fn compactthresh(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_COMPACT_THRESHOLD, Val::F32(v.f32()));
        self
    }
    pub fn expandedthresh(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED_THRESHOLD, Val::F32(v.f32()));
        self
    }
    pub fn followfocus(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_FOLLOWS_FOCUS, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_backrequested(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_BACK_REQUESTED, msg);
        self
    }
    pub fn on_expand(self, f: impl Fn(i32, bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_TREE_EXPAND, move |p| {
            let (a, b) = payload::index_bool(p);
            f(a, b)
        });
        self
    }
    pub fn on_opening(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENING, msg);
        self
    }
    pub fn on_opened(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENED, msg);
        self
    }
    pub fn on_closing(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSING, msg);
        self
    }
    pub fn on_closed(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSED, msg);
        self
    }
    pub fn on_displaychanged(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DISPLAY_CHANGED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<T: Into<NavItem>>(self, items: impl IntoIterator<Item = T>) -> Self {
        self.0.model(|m| {
            let (_, b, t) = nav_parts(m);
            Model::Nav(items.into_iter().map(Into::into).collect(), b, t)
        });
        self
    }
    pub fn window_titlebar(self, v: NavTitleBar) -> Self {
        self.0.model(|m| {
            let (xs, _, t) = nav_parts(m);
            Model::Nav(xs, v as u8, t)
        });
        self
    }
    pub fn app_title(self, v: impl AsRef<str>) -> Self {
        self.0.model(|m| {
            let (xs, b, _) = nav_parts(m);
            Model::Nav(xs, b, Some(v.as_ref().to_owned()))
        });
        self
    }
}

impl<'ui, M: 'static> From<Nav<'ui, M>> for El<'ui, M> {
    fn from(c: Nav<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Nav<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Navitem<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn navitem(&self, text: impl AsRef<str>) -> Navitem<'ui, M> {
        let c = Navitem(self.el(sys::XTK_CTRL_NAVITEM, &raw const sys::flux_ctrl_navitem));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Navitem<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn selected(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED, Val::Bool(v));
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn menukind(self, v: MenuItemKind) -> Self {
        self.0.prop(sys::XTK_PROP_MENU_ITEM_KIND, Val::Enum(v as u32));
        self
    }
    pub fn groupname(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_GROUP_NAME, v.as_ref());
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Navitem<'ui, M>> for El<'ui, M> {
    fn from(c: Navitem<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Navitem<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Tabs<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn tabs(&self) -> Tabs<'ui, M> {
        let c = Tabs(self.el(sys::XTK_CTRL_TABS, &raw const sys::flux_ctrl_tabs));
        c
    }
}

impl<'ui, M: 'static> Tabs<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn addvisible(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ADD_VISIBLE, Val::Bool(v));
        self
    }
    pub fn widthmode(self, v: TabWidthMode) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_WIDTH_MODE, Val::Enum(v as u32));
        self
    }
    pub fn closeoverlay(self, v: TabCloseOverlay) -> Self {
        self.0.prop(sys::XTK_PROP_CLOSE_OVERLAY_MODE, Val::Enum(v as u32));
        self
    }
    pub fn reorder(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CAN_REORDER, Val::Bool(v));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_close(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CLOSE, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_move(self, f: impl Fn(i32, i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_MOVE, move |p| {
            let (a, b) = payload::move_(p);
            f(a, b)
        });
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<T: Into<TabPage>>(self, items: impl IntoIterator<Item = T>) -> Self {
        self.0.model(|_| Model::Tabs(items.into_iter().map(Into::into).collect()));
        self
    }
}

impl<'ui, M: 'static> From<Tabs<'ui, M>> for El<'ui, M> {
    fn from(c: Tabs<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Tabs<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Tabitem<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn tabitem(&self, text: impl AsRef<str>) -> Tabitem<'ui, M> {
        let c = Tabitem(self.el(sys::XTK_CTRL_TABITEM, &raw const sys::flux_ctrl_tabitem));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Tabitem<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn selected(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED, Val::Bool(v));
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn menukind(self, v: MenuItemKind) -> Self {
        self.0.prop(sys::XTK_PROP_MENU_ITEM_KIND, Val::Enum(v as u32));
        self
    }
    pub fn groupname(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_GROUP_NAME, v.as_ref());
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Tabitem<'ui, M>> for El<'ui, M> {
    fn from(c: Tabitem<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Tabitem<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Listitem<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn listitem(&self) -> Listitem<'ui, M> {
        let c = Listitem(self.el(sys::XTK_CTRL_LISTITEM, &raw const sys::flux_ctrl_listitem));
        c
    }
}

impl<'ui, M: 'static> Listitem<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn selected(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED, Val::Bool(v));
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn menukind(self, v: MenuItemKind) -> Self {
        self.0.prop(sys::XTK_PROP_MENU_ITEM_KIND, Val::Enum(v as u32));
        self
    }
    pub fn groupname(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_GROUP_NAME, v.as_ref());
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Listitem<'ui, M>> for El<'ui, M> {
    fn from(c: Listitem<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Listitem<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Listbox<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn listbox(&self) -> Listbox<'ui, M> {
        let c = Listbox(self.el(sys::XTK_CTRL_LISTBOX, &raw const sys::flux_ctrl_listbox));
        c
    }
}

impl<'ui, M: 'static> Listbox<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn itemh(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn itemw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn ncol(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_COLUMN_COUNT, Val::I32(v));
        self
    }
    pub fn mode(self, v: ListSelMode) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_MODE, Val::Enum(v as u32));
        self
    }
    pub fn first(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_REALIZED_FIRST, Val::I32(v));
        self
    }
    pub fn rectsel(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_RECTANGLE_SELECTION, Val::Bool(v));
        self
    }
    pub fn multicheck(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_MULTI_CHECKBOX, Val::Bool(v));
        self
    }
    pub fn followfocus(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_FOLLOWS_FOCUS, Val::Bool(v));
        self
    }
    pub fn cachelen(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CACHE_LENGTH, Val::F32(v.f32()));
        self
    }
    pub fn contentw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CONTENT_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn x(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_X, Val::F32(v.f32()));
        self
    }
    pub fn y(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_Y, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn selranges(self, v: &[SelRange]) -> Self {
        self.0.arena().set_selranges(self.0.id, sys::XTK_PROP_SELECTED_RANGES, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_selectranges(self, f: impl Fn(Vec<SelRange>, i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT_RANGES, move |p| {
            let (a, b) = payload::ranges(p);
            f(a, b)
        });
        self
    }
    pub fn on_invoke(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_INVOKE, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_scroll(self, f: impl Fn(ScrollPos) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SCROLL, move |p| f(payload::scroll(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<E: Into<El<'ui, M>>>(self, count: usize, item: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.items(count, move |ui, i| item(ui, i).into());
        self
    }
    pub fn groups<E: Into<El<'ui, M>>>(self, counts: &[i32], header: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.groups(counts, move |ui, g| header(ui, g).into());
        self
    }
    pub fn names<S: AsRef<str>>(self, names: impl IntoIterator<Item = S>) -> Self {
        self.0.model(|_| Model::Strings(names.into_iter().map(|s| s.as_ref().to_owned()).collect()));
        self
    }
}

impl<'ui, M: 'static> From<Listbox<'ui, M>> for El<'ui, M> {
    fn from(c: Listbox<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Listbox<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Gridview<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn gridview(&self) -> Gridview<'ui, M> {
        let c = Gridview(self.el(sys::XTK_CTRL_GRIDVIEW, &raw const sys::flux_ctrl_gridview));
        c
    }
}

impl<'ui, M: 'static> Gridview<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn itemh(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn itemw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn ncol(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_COLUMN_COUNT, Val::I32(v));
        self
    }
    pub fn mode(self, v: ListSelMode) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_MODE, Val::Enum(v as u32));
        self
    }
    pub fn first(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_REALIZED_FIRST, Val::I32(v));
        self
    }
    pub fn rectsel(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_RECTANGLE_SELECTION, Val::Bool(v));
        self
    }
    pub fn multicheck(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_MULTI_CHECKBOX, Val::Bool(v));
        self
    }
    pub fn followfocus(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_FOLLOWS_FOCUS, Val::Bool(v));
        self
    }
    pub fn cachelen(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CACHE_LENGTH, Val::F32(v.f32()));
        self
    }
    pub fn contentw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CONTENT_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn x(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_X, Val::F32(v.f32()));
        self
    }
    pub fn y(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_Y, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn selranges(self, v: &[SelRange]) -> Self {
        self.0.arena().set_selranges(self.0.id, sys::XTK_PROP_SELECTED_RANGES, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_selectranges(self, f: impl Fn(Vec<SelRange>, i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT_RANGES, move |p| {
            let (a, b) = payload::ranges(p);
            f(a, b)
        });
        self
    }
    pub fn on_invoke(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_INVOKE, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_scroll(self, f: impl Fn(ScrollPos) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SCROLL, move |p| f(payload::scroll(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<E: Into<El<'ui, M>>>(self, count: usize, item: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.items(count, move |ui, i| item(ui, i).into());
        self
    }
    pub fn groups<E: Into<El<'ui, M>>>(self, counts: &[i32], header: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.groups(counts, move |ui, g| header(ui, g).into());
        self
    }
    pub fn names<S: AsRef<str>>(self, names: impl IntoIterator<Item = S>) -> Self {
        self.0.model(|_| Model::Strings(names.into_iter().map(|s| s.as_ref().to_owned()).collect()));
        self
    }
}

impl<'ui, M: 'static> From<Gridview<'ui, M>> for El<'ui, M> {
    fn from(c: Gridview<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Gridview<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Repeater<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn repeater(&self) -> Repeater<'ui, M> {
        let c = Repeater(self.el(sys::XTK_CTRL_REPEATER, &raw const sys::flux_ctrl_repeater));
        c
    }
}

impl<'ui, M: 'static> Repeater<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn itemh(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn itemw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn ncol(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_COLUMN_COUNT, Val::I32(v));
        self
    }
    pub fn mode(self, v: ListSelMode) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_MODE, Val::Enum(v as u32));
        self
    }
    pub fn first(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_REALIZED_FIRST, Val::I32(v));
        self
    }
    pub fn rectsel(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_RECTANGLE_SELECTION, Val::Bool(v));
        self
    }
    pub fn multicheck(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_MULTI_CHECKBOX, Val::Bool(v));
        self
    }
    pub fn followfocus(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_FOLLOWS_FOCUS, Val::Bool(v));
        self
    }
    pub fn cachelen(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CACHE_LENGTH, Val::F32(v.f32()));
        self
    }
    pub fn contentw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CONTENT_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn x(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_X, Val::F32(v.f32()));
        self
    }
    pub fn y(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_Y, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_scroll(self, f: impl Fn(ScrollPos) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SCROLL, move |p| f(payload::scroll(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<E: Into<El<'ui, M>>>(self, count: usize, item: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.items(count, move |ui, i| item(ui, i).into());
        self
    }
    pub fn groups<E: Into<El<'ui, M>>>(self, counts: &[i32], header: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.groups(counts, move |ui, g| header(ui, g).into());
        self
    }
}

impl<'ui, M: 'static> From<Repeater<'ui, M>> for El<'ui, M> {
    fn from(c: Repeater<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Repeater<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Itemsview<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn itemsview(&self) -> Itemsview<'ui, M> {
        let c = Itemsview(self.el(sys::XTK_CTRL_ITEMSVIEW, &raw const sys::flux_ctrl_itemsview));
        c
    }
}

impl<'ui, M: 'static> Itemsview<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn itemh(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn itemw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn ncol(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_COLUMN_COUNT, Val::I32(v));
        self
    }
    pub fn mode(self, v: ListSelMode) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_MODE, Val::Enum(v as u32));
        self
    }
    pub fn invoked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_INVOKED_ENABLED, Val::Bool(v));
        self
    }
    pub fn multicheck(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_MULTI_CHECKBOX, Val::Bool(v));
        self
    }
    pub fn followfocus(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_FOLLOWS_FOCUS, Val::Bool(v));
        self
    }
    pub fn cachelen(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CACHE_LENGTH, Val::F32(v.f32()));
        self
    }
    pub fn first(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_REALIZED_FIRST, Val::I32(v));
        self
    }
    pub fn gap(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GAP, Val::F32(v.f32()));
        self
    }
    pub fn contentw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CONTENT_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn x(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_X, Val::F32(v.f32()));
        self
    }
    pub fn y(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_Y, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn selranges(self, v: &[SelRange]) -> Self {
        self.0.arena().set_selranges(self.0.id, sys::XTK_PROP_SELECTED_RANGES, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_selectranges(self, f: impl Fn(Vec<SelRange>, i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT_RANGES, move |p| {
            let (a, b) = payload::ranges(p);
            f(a, b)
        });
        self
    }
    pub fn on_invoke(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_INVOKE, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_scroll(self, f: impl Fn(ScrollPos) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SCROLL, move |p| f(payload::scroll(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<E: Into<El<'ui, M>>>(self, count: usize, item: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.items(count, move |ui, i| item(ui, i).into());
        self
    }
    pub fn groups<E: Into<El<'ui, M>>>(self, counts: &[i32], header: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.groups(counts, move |ui, g| header(ui, g).into());
        self
    }
}

impl<'ui, M: 'static> From<Itemsview<'ui, M>> for El<'ui, M> {
    fn from(c: Itemsview<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Itemsview<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Flip<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn flip(&self) -> Flip<'ui, M> {
        let c = Flip(self.el(sys::XTK_CTRL_FLIP, &raw const sys::flux_ctrl_flip));
        c
    }
}

impl<'ui, M: 'static> Flip<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Flip<'ui, M>> for El<'ui, M> {
    fn from(c: Flip<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Flip<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Pips<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn pips(&self) -> Pips<'ui, M> {
        let c = Pips(self.el(sys::XTK_CTRL_PIPS, &raw const sys::flux_ctrl_pips));
        c
    }
}

impl<'ui, M: 'static> Pips<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn maxvisible(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_VISIBLE, Val::I32(v));
        self
    }
    pub fn nav(self, v: PipsNavVis) -> Self {
        self.0.prop(sys::XTK_PROP_NAV_VISIBILITY, Val::Enum(v as u32));
        self
    }
    pub fn wrap(self, v: PipsWrap) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP_MODE, Val::Enum(v as u32));
        self
    }
    pub fn prevvis(self, v: PipsNavVis) -> Self {
        self.0.prop(sys::XTK_PROP_PREV_VISIBILITY, Val::Enum(v as u32));
        self
    }
    pub fn nextvis(self, v: PipsNavVis) -> Self {
        self.0.prop(sys::XTK_PROP_NEXT_VISIBILITY, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Pips<'ui, M>> for El<'ui, M> {
    fn from(c: Pips<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Pips<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Suggest<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn suggest(&self, text: impl AsRef<str>) -> Suggest<'ui, M> {
        let c = Suggest(self.el(sys::XTK_CTRL_SUGGEST, &raw const sys::flux_ctrl_suggest));
        c.0.text(sys::XTK_PROP_PLACEHOLDER, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Suggest<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn open(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN, Val::Bool(v));
        self
    }
    pub fn maxlist(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_SUGGESTION_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn updatetext(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_UPDATE_TEXT_ON_SELECT, Val::Bool(v));
        self
    }
    pub fn header(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_HEADER, v.as_ref());
        self
    }
    pub fn description(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DESCRIPTION, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_STRING, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_query(self, f: impl Fn(String, i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_QUERY, move |p| {
            let (a, b) = payload::query(p);
            f(a, b)
        });
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_open(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_OPEN, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<S: AsRef<str>>(self, items: impl IntoIterator<Item = S>) -> Self {
        self.0.model(|_| Model::Strings(items.into_iter().map(|s| s.as_ref().to_owned()).collect()));
        self
    }
}

impl<'ui, M: 'static> From<Suggest<'ui, M>> for El<'ui, M> {
    fn from(c: Suggest<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Suggest<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Togglesplit<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn togglesplit(&self, text: impl AsRef<str>) -> Togglesplit<'ui, M> {
        let c = Togglesplit(self.el(sys::XTK_CTRL_TOGGLESPLIT, &raw const sys::flux_ctrl_togglesplit));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Togglesplit<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_change(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_BOOL, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        let fly = self.0.fresh(sys::XTK_CTRL_MENUFLY, &raw const sys::flux_ctrl_menufly);
        items.attach(&fly);
        self.0.kid(fly.id);
        self
    }
}

impl<'ui, M: 'static> From<Togglesplit<'ui, M>> for El<'ui, M> {
    fn from(c: Togglesplit<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Togglesplit<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Radiogroup<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn radiogroup(&self) -> Radiogroup<'ui, M> {
        let c = Radiogroup(self.el(sys::XTK_CTRL_RADIOGROUP, &raw const sys::flux_ctrl_radiogroup));
        c
    }
}

impl<'ui, M: 'static> Radiogroup<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn ncol(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_COLUMN_COUNT, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn header(self, text: impl AsRef<str>) -> Self {
        let t = self.0.fresh(sys::XTK_CTRL_TEXT, &raw const sys::flux_ctrl_text);
        t.text(sys::XTK_PROP_TEXT, text.as_ref());
        self.0.kid(t.id);
        self
    }
    pub fn items<S: AsRef<str>>(self, items: impl IntoIterator<Item = S>) -> Self {
        for label in items {
            let r = self.0.fresh(sys::XTK_CTRL_RADIO, &raw const sys::flux_ctrl_radio);
            r.text(sys::XTK_PROP_TEXT, label.as_ref());
            self.0.kid(r.id);
        }
        self
    }
}

impl<'ui, M: 'static> From<Radiogroup<'ui, M>> for El<'ui, M> {
    fn from(c: Radiogroup<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Radiogroup<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Rating<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn rating(&self) -> Rating<'ui, M> {
        let c = Rating(self.el(sys::XTK_CTRL_RATING, &raw const sys::flux_ctrl_rating));
        c
    }
}

impl<'ui, M: 'static> Rating<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn value(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_VALUE_F64, Val::F64(v.f64()));
        self
    }
    pub fn max(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_F64, Val::F64(v.f64()));
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn placeholder(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PLACEHOLDER_F64, Val::F64(v.f64()));
        self
    }
    pub fn initial(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_INITIAL_VALUE, Val::I32(v));
        self
    }
    pub fn clear(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CLEAR_ENABLED, Val::Bool(v));
        self
    }
    pub fn readonly(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_READ_ONLY, Val::Bool(v));
        self
    }
    pub fn glyph(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_RATING_GLYPH, v.as_ref());
        self
    }
    pub fn unsetglyph(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_RATING_UNSET_GLYPH, v.as_ref());
        self
    }
    pub fn image(self, v: u64) -> Self {
        self.0.prop(sys::XTK_PROP_RATING_IMAGE, Val::Resource(v));
        self
    }
    pub fn unsetimage(self, v: u64) -> Self {
        self.0.prop(sys::XTK_PROP_RATING_UNSET_IMAGE, Val::Resource(v));
        self
    }
    pub fn placeholderglyph(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_RATING_PLACEHOLDER_GLYPH, v.as_ref());
        self
    }
    pub fn placeholderimage(self, v: u64) -> Self {
        self.0.prop(sys::XTK_PROP_RATING_PLACEHOLDER_IMAGE, Val::Resource(v));
        self
    }
    pub fn hoverglyph(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_RATING_HOVER_GLYPH, v.as_ref());
        self
    }
    pub fn hoverimage(self, v: u64) -> Self {
        self.0.prop(sys::XTK_PROP_RATING_HOVER_IMAGE, Val::Resource(v));
        self
    }
    pub fn hoverplaceholderglyph(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_RATING_HOVER_PLACEHOLDER_GLYPH, v.as_ref());
        self
    }
    pub fn hoverplaceholderimage(self, v: u64) -> Self {
        self.0.prop(sys::XTK_PROP_RATING_HOVER_PLACEHOLDER_IMAGE, Val::Resource(v));
        self
    }
    pub fn disabledglyph(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_RATING_DISABLED_GLYPH, v.as_ref());
        self
    }
    pub fn disabledimage(self, v: u64) -> Self {
        self.0.prop(sys::XTK_PROP_RATING_DISABLED_IMAGE, Val::Resource(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_rating(self, f: impl Fn(f64, i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_RATING_CHANGED, move |p| {
            let (a, b) = payload::rating(p);
            f(a, b)
        });
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Rating<'ui, M>> for El<'ui, M> {
    fn from(c: Rating<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Rating<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Selector<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn selector(&self) -> Selector<'ui, M> {
        let c = Selector(self.el(sys::XTK_CTRL_SELECTOR, &raw const sys::flux_ctrl_selector));
        c
    }
}

impl<'ui, M: 'static> Selector<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items(self, items: &[(Option<&str>, &str, bool)]) -> Self {
        self.0.model(|_| {
            Model::Selector(items.iter().map(|(i, t, d)| (i.map(str::to_owned), (*t).to_owned(), *d)).collect())
        });
        self
    }
}

impl<'ui, M: 'static> From<Selector<'ui, M>> for El<'ui, M> {
    fn from(c: Selector<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Selector<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Selectoritem<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn selectoritem(&self, text: impl AsRef<str>) -> Selectoritem<'ui, M> {
        let c = Selectoritem(self.el(sys::XTK_CTRL_SELECTORITEM, &raw const sys::flux_ctrl_selectoritem));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Selectoritem<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn selected(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED, Val::Bool(v));
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn menukind(self, v: MenuItemKind) -> Self {
        self.0.prop(sys::XTK_PROP_MENU_ITEM_KIND, Val::Enum(v as u32));
        self
    }
    pub fn groupname(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_GROUP_NAME, v.as_ref());
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Selectoritem<'ui, M>> for El<'ui, M> {
    fn from(c: Selectoritem<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Selectoritem<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Breadcrumb<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn breadcrumb(&self) -> Breadcrumb<'ui, M> {
        let c = Breadcrumb(self.el(sys::XTK_CTRL_BREADCRUMB, &raw const sys::flux_ctrl_breadcrumb));
        c
    }
}

impl<'ui, M: 'static> Breadcrumb<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_click(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<S: AsRef<str>>(self, items: impl IntoIterator<Item = S>) -> Self {
        self.0.model(|_| Model::Strings(items.into_iter().map(|s| s.as_ref().to_owned()).collect()));
        self
    }
}

impl<'ui, M: 'static> From<Breadcrumb<'ui, M>> for El<'ui, M> {
    fn from(c: Breadcrumb<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Breadcrumb<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Crumb<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn crumb(&self, text: impl AsRef<str>) -> Crumb<'ui, M> {
        let c = Crumb(self.el(sys::XTK_CTRL_CRUMB, &raw const sys::flux_ctrl_crumb));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Crumb<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn selected(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED, Val::Bool(v));
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn menukind(self, v: MenuItemKind) -> Self {
        self.0.prop(sys::XTK_PROP_MENU_ITEM_KIND, Val::Enum(v as u32));
        self
    }
    pub fn groupname(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_GROUP_NAME, v.as_ref());
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Crumb<'ui, M>> for El<'ui, M> {
    fn from(c: Crumb<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Crumb<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Teachtip<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn teachtip(&self, text: impl AsRef<str>) -> Teachtip<'ui, M> {
        let c = Teachtip(self.el(sys::XTK_CTRL_TEACHTIP, &raw const sys::flux_ctrl_teachtip));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Teachtip<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn subtitle(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_SUBTITLE, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn action(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACTION_TEXT, v.as_ref());
        self
    }
    pub fn actionaccent(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ACTION_ACCENT, Val::Bool(v));
        self
    }
    pub fn close(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_CLOSE_TEXT, v.as_ref());
        self
    }
    pub fn placement(self, v: TeachingTipPlacement) -> Self {
        self.0.prop(sys::XTK_PROP_PLACEMENT, Val::Enum(v as u32));
        self
    }
    pub fn untargeted(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_UNTARGETED, Val::Bool(v));
        self
    }
    pub fn lightdismiss(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_LIGHT_DISMISS, Val::Bool(v));
        self
    }
    pub fn tail(self, v: TeachingTipTail) -> Self {
        self.0.prop(sys::XTK_PROP_TAIL_VISIBILITY, Val::Enum(v as u32));
        self
    }
    pub fn placementmargin(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PLACEMENT_MARGIN, Val::F32(v.f32()));
        self
    }
    pub fn constrain(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CONSTRAIN_TO_ROOT, Val::Bool(v));
        self
    }
    pub fn heroplacement(self, v: TeachTipHeroPlacement) -> Self {
        self.0.prop(sys::XTK_PROP_HERO_PLACEMENT, Val::Enum(v as u32));
        self
    }
    pub fn open(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_close(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CLOSE, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_opened(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENED, msg);
        self
    }
    pub fn on_closing(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSING, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Teachtip<'ui, M>> for El<'ui, M> {
    fn from(c: Teachtip<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Teachtip<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Tree<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn tree(&self) -> Tree<'ui, M> {
        let c = Tree(self.el(sys::XTK_CTRL_TREE, &raw const sys::flux_ctrl_tree));
        c
    }
}

impl<'ui, M: 'static> Tree<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn itemh(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn first(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_REALIZED_FIRST, Val::I32(v));
        self
    }
    pub fn expandedglyph(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_EXPANDED_GLYPH, v.as_ref());
        self
    }
    pub fn collapsedglyph(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_COLLAPSED_GLYPH, v.as_ref());
        self
    }
    pub fn contentw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_CONTENT_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn x(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_X, Val::F32(v.f32()));
        self
    }
    pub fn y(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_Y, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn mode(self, v: TreeSelMode) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_MODE, Val::Enum(v as u32));
        self
    }
    pub fn cells(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_COLUMN_COUNT, Val::I32(v));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_INVOKE, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_expand(self, f: impl Fn(i32, bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_TREE_EXPAND, move |p| {
            let (a, b) = payload::index_bool(p);
            f(a, b)
        });
        self
    }
    pub fn on_select(self, f: impl Fn(i32, bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_TREE_SELECT, move |p| {
            let (a, b) = payload::index_bool(p);
            f(a, b)
        });
        self
    }
    pub fn on_scroll(self, f: impl Fn(ScrollPos) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SCROLL, move |p| f(payload::scroll(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn item<E: Into<El<'ui, M>>>(self, item: impl Fn(&Ui<'ui, M>, usize) -> E + 'ui) -> Self {
        self.0.items(0, move |ui, i| item(ui, i).into());
        self
    }
    pub fn items(self, items: &[TreeNode]) -> Self {
        self.0.model(|_| Model::Tree(items.to_vec()));
        self
    }
}

impl<'ui, M: 'static> From<Tree<'ui, M>> for El<'ui, M> {
    fn from(c: Tree<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Tree<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Treeitem<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn treeitem(&self, text: impl AsRef<str>) -> Treeitem<'ui, M> {
        let c = Treeitem(self.el(sys::XTK_CTRL_TREEITEM, &raw const sys::flux_ctrl_treeitem));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Treeitem<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn selected(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED, Val::Bool(v));
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn menukind(self, v: MenuItemKind) -> Self {
        self.0.prop(sys::XTK_PROP_MENU_ITEM_KIND, Val::Enum(v as u32));
        self
    }
    pub fn groupname(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_GROUP_NAME, v.as_ref());
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Treeitem<'ui, M>> for El<'ui, M> {
    fn from(c: Treeitem<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Treeitem<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Refresh<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn refresh(&self) -> Refresh<'ui, M> {
        let c = Refresh(self.el(sys::XTK_CTRL_REFRESH, &raw const sys::flux_ctrl_refresh));
        c
    }
}

impl<'ui, M: 'static> Refresh<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn direction(self, v: PullDirection) -> Self {
        self.0.prop(sys::XTK_PROP_PULL_DIRECTION, Val::Enum(v as u32));
        self
    }
    pub fn visualizer(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_VISUALIZER_SIZE, Val::F32(v.f32()));
        self
    }
    pub fn threshold(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_THRESHOLD_RATIO, Val::F32(v.f32()));
        self
    }
    pub fn refreshing(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_REFRESHING, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_refresh(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_REFRESH, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Refresh<'ui, M>> for El<'ui, M> {
    fn from(c: Refresh<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Refresh<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Avatar<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn avatar(&self) -> Avatar<'ui, M> {
        let c = Avatar(self.el(sys::XTK_CTRL_AVATAR, &raw const sys::flux_ctrl_avatar));
        c
    }
}

impl<'ui, M: 'static> Avatar<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn text(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TEXT, v.as_ref());
        self
    }
    pub fn initials(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_INITIALS, v.as_ref());
        self
    }
    pub fn src(self, v: u64) -> Self {
        self.0.prop(sys::XTK_PROP_IMAGE_SOURCE, Val::Resource(v));
        self
    }
    pub fn badgeglyph(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_BADGE_GLYPH, v.as_ref());
        self
    }
    pub fn badgevalue(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_BADGE_VALUE, Val::I32(v));
        self
    }
    pub fn badgeimage(self, v: u64) -> Self {
        self.0.prop(sys::XTK_PROP_BADGE_IMAGE_SOURCE, Val::Resource(v));
        self
    }
    pub fn badgetext(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_BADGE_TEXT, v.as_ref());
        self
    }
    pub fn group(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_IS_GROUP, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn fit(self, v: ImageStretch) -> Self {
        self.0.prop(sys::XTK_PROP_IMAGE_STRETCH, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Avatar<'ui, M>> for El<'ui, M> {
    fn from(c: Avatar<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Avatar<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Pager<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn pager(&self) -> Pager<'ui, M> {
        let c = Pager(self.el(sys::XTK_CTRL_PAGER, &raw const sys::flux_ctrl_pager));
        c
    }
}

impl<'ui, M: 'static> Pager<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn display(self, v: PagerDisplayMode) -> Self {
        self.0.prop(sys::XTK_PROP_DISPLAY_MODE, Val::Enum(v as u32));
        self
    }
    pub fn first(self, v: PagerButtonVis) -> Self {
        self.0.prop(sys::XTK_PROP_FIRST_BUTTON, Val::Enum(v as u32));
        self
    }
    pub fn prev(self, v: PagerButtonVis) -> Self {
        self.0.prop(sys::XTK_PROP_PREVIOUS_BUTTON, Val::Enum(v as u32));
        self
    }
    pub fn next(self, v: PagerButtonVis) -> Self {
        self.0.prop(sys::XTK_PROP_NEXT_BUTTON, Val::Enum(v as u32));
        self
    }
    pub fn last(self, v: PagerButtonVis) -> Self {
        self.0.prop(sys::XTK_PROP_LAST_BUTTON, Val::Enum(v as u32));
        self
    }
    pub fn prefix(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_PREFIX, v.as_ref());
        self
    }
    pub fn suffix(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_SUFFIX, v.as_ref());
        self
    }
    pub fn hideends(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_HIDE_ENDS, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Pager<'ui, M>> for El<'ui, M> {
    fn from(c: Pager<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Pager<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Splitview<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn splitview(&self) -> Splitview<'ui, M> {
        let c = Splitview(self.el(sys::XTK_CTRL_SPLITVIEW, &raw const sys::flux_ctrl_splitview));
        c
    }
}

impl<'ui, M: 'static> Splitview<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn gap(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GAP, Val::F32(v.f32()));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn fill(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FILL, Val::Bool(v));
        self
    }
    pub fn open(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN, Val::Bool(v));
        self
    }
    pub fn display(self, v: SplitViewDisplayMode) -> Self {
        self.0.prop(sys::XTK_PROP_DISPLAY_MODE, Val::Enum(v as u32));
        self
    }
    pub fn placement(self, v: SplitViewPanePlacement) -> Self {
        self.0.prop(sys::XTK_PROP_PANE_PLACEMENT, Val::Enum(v as u32));
        self
    }
    pub fn openlen(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN_PANE_LENGTH, Val::F32(v.f32()));
        self
    }
    pub fn compactlen(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_COMPACT_PANE_LENGTH, Val::F32(v.f32()));
        self
    }
    pub fn overlaymode(self, v: LightDismissOverlay) -> Self {
        self.0.prop(sys::XTK_PROP_OVERLAY_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_open(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_OPEN, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_opening(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENING, msg);
        self
    }
    pub fn on_opened(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENED, msg);
        self
    }
    pub fn on_closing(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSING, msg);
        self
    }
    pub fn on_closed(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSED, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Splitview<'ui, M>> for El<'ui, M> {
    fn from(c: Splitview<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Splitview<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Splitpane<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn splitpane(&self) -> Splitpane<'ui, M> {
        let c = Splitpane(self.el(sys::XTK_CTRL_SPLITPANE, &raw const sys::flux_ctrl_splitpane));
        c
    }
}

impl<'ui, M: 'static> Splitpane<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn items(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_ITEMS, Val::Enum(v as u32));
        self
    }
    pub fn justify(self, v: FlexJustify) -> Self {
        self.0.prop(sys::XTK_PROP_JUSTIFY_CONTENT, Val::Enum(v as u32));
        self
    }
    pub fn gap(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GAP, Val::F32(v.f32()));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn fill(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FILL, Val::Bool(v));
        self
    }
    pub fn fitw(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_WIDTH, Val::Bool(v));
        self
    }
    pub fn fith(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_HEIGHT, Val::Bool(v));
        self
    }
    pub fn wrap(self, v: FlexWrap) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP, Val::Enum(v as u32));
        self
    }
    pub fn drop(self, v: DropOperation) -> Self {
        self.0.prop(sys::XTK_PROP_DROP_OPERATION, Val::Enum(v as u32));
        self
    }
    pub fn dragtext(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_TEXT, v.as_ref());
        self
    }
    pub fn dragfiles(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_FILES, v.as_ref());
        self
    }
    pub fn flow(self, v: Direction) -> Self {
        self.0.prop(sys::XTK_PROP_FLOW_DIRECTION, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_draghover(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_HOVER, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_dropfiles(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_FILES, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_droptext(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_TEXT, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_dragcompleted(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_COMPLETED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Splitpane<'ui, M>> for El<'ui, M> {
    fn from(c: Splitpane<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Splitpane<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Splitbody<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn splitbody(&self) -> Splitbody<'ui, M> {
        let c = Splitbody(self.el(sys::XTK_CTRL_SPLITBODY, &raw const sys::flux_ctrl_splitbody));
        c
    }
}

impl<'ui, M: 'static> Splitbody<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn items(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_ITEMS, Val::Enum(v as u32));
        self
    }
    pub fn justify(self, v: FlexJustify) -> Self {
        self.0.prop(sys::XTK_PROP_JUSTIFY_CONTENT, Val::Enum(v as u32));
        self
    }
    pub fn gap(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GAP, Val::F32(v.f32()));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn fill(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FILL, Val::Bool(v));
        self
    }
    pub fn fitw(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_WIDTH, Val::Bool(v));
        self
    }
    pub fn fith(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FIT_HEIGHT, Val::Bool(v));
        self
    }
    pub fn wrap(self, v: FlexWrap) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP, Val::Enum(v as u32));
        self
    }
    pub fn drop(self, v: DropOperation) -> Self {
        self.0.prop(sys::XTK_PROP_DROP_OPERATION, Val::Enum(v as u32));
        self
    }
    pub fn dragtext(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_TEXT, v.as_ref());
        self
    }
    pub fn dragfiles(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DRAG_FILES, v.as_ref());
        self
    }
    pub fn flow(self, v: Direction) -> Self {
        self.0.prop(sys::XTK_PROP_FLOW_DIRECTION, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_draghover(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_HOVER, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_dropfiles(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_FILES, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_droptext(self, f: impl Fn(String) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DROP_TEXT, move |p| f(payload::str_(p)));
        self
    }
    pub fn on_dragcompleted(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DRAG_COMPLETED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Splitbody<'ui, M>> for El<'ui, M> {
    fn from(c: Splitbody<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Splitbody<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Titlebar<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn titlebar(&self, text: impl AsRef<str>) -> Titlebar<'ui, M> {
        let c = Titlebar(self.el(sys::XTK_CTRL_TITLEBAR, &raw const sys::flux_ctrl_titlebar));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Titlebar<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn subtitle(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_SUBTITLE, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn iconimage(self, v: u64) -> Self {
        self.0.prop(sys::XTK_PROP_IMAGE_SOURCE, Val::Resource(v));
        self
    }
    pub fn showback(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SHOW_BACK, Val::Bool(v));
        self
    }
    pub fn backdisabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_BACK_DISABLED, Val::Bool(v));
        self
    }
    pub fn showtoggle(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SHOW_PANE_TOGGLE, Val::Bool(v));
        self
    }
    pub fn integrate(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_INTEGRATE_WINDOW, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_toggle(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_TOGGLE, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Titlebar<'ui, M>> for El<'ui, M> {
    fn from(c: Titlebar<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Titlebar<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Scrollbar<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn scrollbar(&self) -> Scrollbar<'ui, M> {
        let c = Scrollbar(self.el(sys::XTK_CTRL_SCROLLBAR, &raw const sys::flux_ctrl_scrollbar));
        c
    }
}

impl<'ui, M: 'static> Scrollbar<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn min(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_F64, Val::F64(v.f64()));
        self
    }
    pub fn max(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_F64, Val::F64(v.f64()));
        self
    }
    pub fn value(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_VALUE_F64, Val::F64(v.f64()));
        self
    }
    pub fn viewport(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_VIEWPORT_SIZE, Val::F64(v.f64()));
        self
    }
    pub fn smallchange(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SMALL_CHANGE, Val::F32(v.f32()));
        self
    }
    pub fn largechange(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_LARGE_CHANGE, Val::F32(v.f32()));
        self
    }
    pub fn indicator(self, v: ScrollBarIndicator) -> Self {
        self.0.prop(sys::XTK_PROP_INDICATOR_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(f64) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_F64, move |p| f(payload::f64_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Scrollbar<'ui, M>> for El<'ui, M> {
    fn from(c: Scrollbar<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Scrollbar<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Looping<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn looping(&self) -> Looping<'ui, M> {
        let c = Looping(self.el(sys::XTK_CTRL_LOOPING, &raw const sys::flux_ctrl_looping));
        c
    }
}

impl<'ui, M: 'static> Looping<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn itemh(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn itemw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn wrap(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SHOULD_LOOP, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<S: AsRef<str>>(self, items: impl IntoIterator<Item = S>) -> Self {
        self.0.model(|_| Model::Strings(items.into_iter().map(|s| s.as_ref().to_owned()).collect()));
        self
    }
}

impl<'ui, M: 'static> From<Looping<'ui, M>> for El<'ui, M> {
    fn from(c: Looping<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Looping<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Datepicker<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn datepicker(&self) -> Datepicker<'ui, M> {
        let c = Datepicker(self.el(sys::XTK_CTRL_DATEPICKER, &raw const sys::flux_ctrl_datepicker));
        c
    }
}

impl<'ui, M: 'static> Datepicker<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn header(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_HEADER, v.as_ref());
        self
    }
    pub fn date(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_DATE, Val::I32(v));
        self
    }
    pub fn minyear(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_YEAR, Val::I32(v));
        self
    }
    pub fn maxyear(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_YEAR, Val::I32(v));
        self
    }
    pub fn dayvisible(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_DAY_VISIBLE, Val::Bool(v));
        self
    }
    pub fn monthvisible(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_MONTH_VISIBLE, Val::Bool(v));
        self
    }
    pub fn yearvisible(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_YEAR_VISIBLE, Val::Bool(v));
        self
    }
    pub fn dayformat(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DAY_FORMAT, v.as_ref());
        self
    }
    pub fn monthformat(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_MONTH_FORMAT, v.as_ref());
        self
    }
    pub fn yearformat(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_YEAR_FORMAT, v.as_ref());
        self
    }
    pub fn calendarid(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_CALENDAR_ID, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_value(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_VALUE_CHANGED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Datepicker<'ui, M>> for El<'ui, M> {
    fn from(c: Datepicker<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Datepicker<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Timepicker<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn timepicker(&self) -> Timepicker<'ui, M> {
        let c = Timepicker(self.el(sys::XTK_CTRL_TIMEPICKER, &raw const sys::flux_ctrl_timepicker));
        c
    }
}

impl<'ui, M: 'static> Timepicker<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn header(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_HEADER, v.as_ref());
        self
    }
    pub fn time(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TIME, Val::I32(v));
        self
    }
    pub fn clock(self, v: Clock) -> Self {
        self.0.prop(sys::XTK_PROP_CLOCK, Val::Enum(v as u32));
        self
    }
    pub fn step(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MINUTE_INCREMENT, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_value(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_VALUE_CHANGED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Timepicker<'ui, M>> for El<'ui, M> {
    fn from(c: Timepicker<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Timepicker<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Calendar<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn calendar(&self) -> Calendar<'ui, M> {
        let c = Calendar(self.el(sys::XTK_CTRL_CALENDAR, &raw const sys::flux_ctrl_calendar));
        c
    }
}

impl<'ui, M: 'static> Calendar<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn date(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_DATE, Val::I32(v));
        self
    }
    pub fn mode(self, v: CalendarMode) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_MODE, Val::Enum(v as u32));
        self
    }
    pub fn display(self, v: CalendarDisplayMode) -> Self {
        self.0.prop(sys::XTK_PROP_DISPLAY_MODE, Val::Enum(v as u32));
        self
    }
    pub fn mindate(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_DATE, Val::I32(v));
        self
    }
    pub fn maxdate(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_DATE, Val::I32(v));
        self
    }
    pub fn firstday(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_FIRST_DAY, Val::I32(v));
        self
    }
    pub fn weeks(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_WEEKS_IN_VIEW, Val::I32(v));
        self
    }
    pub fn outofscope(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OUT_OF_SCOPE_ENABLED, Val::Bool(v));
        self
    }
    pub fn todayhighlighted(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TODAY_HIGHLIGHTED, Val::Bool(v));
        self
    }
    pub fn grouplabel(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_GROUP_LABEL_VISIBLE, Val::Bool(v));
        self
    }
    pub fn dayofweekformat(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DAY_OF_WEEK_FORMAT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn selecteddates(self, v: &[i32]) -> Self {
        self.0.arena().set_i32s(self.0.id, sys::XTK_PROP_SELECTED_DATES, v);
        self
    }
    pub fn blackoutdates(self, v: &[i32]) -> Self {
        self.0.arena().set_i32s(self.0.id, sys::XTK_PROP_BLACKOUT_DATES, v);
        self
    }
    pub fn densities(self, v: &[Density]) -> Self {
        self.0.arena().set_densities(self.0.id, sys::XTK_PROP_DENSITY_BARS, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_date(self, f: impl Fn(i32, bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DATE_SELECT, move |p| {
            let (a, b) = payload::index_bool(p);
            f(a, b)
        });
        self
    }
    pub fn on_displaychanged(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_DISPLAY_CHANGED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_visiblerange(self, f: impl Fn(i32, i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_REALIZE, move |p| {
            let (a, b) = payload::window(p);
            f(a, b)
        });
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Calendar<'ui, M>> for El<'ui, M> {
    fn from(c: Calendar<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Calendar<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Colorpicker<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn colorpicker(&self) -> Colorpicker<'ui, M> {
        let c = Colorpicker(self.el(sys::XTK_CTRL_COLORPICKER, &raw const sys::flux_ctrl_colorpicker));
        c
    }
}

impl<'ui, M: 'static> Colorpicker<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn color(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_COLOR, Val::Color(v));
        self
    }
    pub fn prevcolor(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_PREV_COLOR, Val::Color(v));
        self
    }
    pub fn hasprevcolor(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_HAS_PREV_COLOR, Val::Bool(v));
        self
    }
    pub fn alpha(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ALPHA_ENABLED, Val::Bool(v));
        self
    }
    pub fn morebutton(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_MORE_BUTTON_VISIBLE, Val::Bool(v));
        self
    }
    pub fn spectrumvis(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SPECTRUM_VISIBLE, Val::Bool(v));
        self
    }
    pub fn previewvis(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_COLOR_PREVIEW_VISIBLE, Val::Bool(v));
        self
    }
    pub fn slidervis(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_COLOR_SLIDER_VISIBLE, Val::Bool(v));
        self
    }
    pub fn alphaslidervis(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ALPHA_SLIDER_VISIBLE, Val::Bool(v));
        self
    }
    pub fn channelinputvis(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHANNEL_INPUT_VISIBLE, Val::Bool(v));
        self
    }
    pub fn alphainputvis(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ALPHA_INPUT_VISIBLE, Val::Bool(v));
        self
    }
    pub fn hexinputvis(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_HEX_INPUT_VISIBLE, Val::Bool(v));
        self
    }
    pub fn spectrum(self, v: Spectrum) -> Self {
        self.0.prop(sys::XTK_PROP_SPECTRUM, Val::Enum(v as u32));
        self
    }
    pub fn spectrumshape(self, v: SpectrumShape) -> Self {
        self.0.prop(sys::XTK_PROP_SPECTRUM_SHAPE, Val::Enum(v as u32));
        self
    }
    pub fn minhue(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_HUE, Val::I32(v));
        self
    }
    pub fn maxhue(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_HUE, Val::I32(v));
        self
    }
    pub fn minsat(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_SATURATION, Val::I32(v));
        self
    }
    pub fn maxsat(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_SATURATION, Val::I32(v));
        self
    }
    pub fn minval(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_VALUE, Val::I32(v));
        self
    }
    pub fn maxval(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_VALUE, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_value(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_VALUE_CHANGED, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Colorpicker<'ui, M>> for El<'ui, M> {
    fn from(c: Colorpicker<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Colorpicker<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Colheader<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn colheader(&self) -> Colheader<'ui, M> {
        let c = Colheader(self.el(sys::XTK_CTRL_COLHEADER, &raw const sys::flux_ctrl_colheader));
        c
    }
}

impl<'ui, M: 'static> Colheader<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn x(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SCROLL_X, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_scroll(self, f: impl Fn(ScrollPos) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SCROLL, move |p| f(payload::scroll(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Colheader<'ui, M>> for El<'ui, M> {
    fn from(c: Colheader<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Colheader<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Colitem<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn colitem(&self, text: impl AsRef<str>) -> Colitem<'ui, M> {
        let c = Colitem(self.el(sys::XTK_CTRL_COLITEM, &raw const sys::flux_ctrl_colitem));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Colitem<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn minw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MIN_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn maxw(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MAX_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn textalign(self, v: TextAlign) -> Self {
        self.0.prop(sys::XTK_PROP_TEXT_ALIGN, Val::Enum(v as u32));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn resizable(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_RESIZABLE, Val::Bool(v));
        self
    }
    pub fn sort(self, v: SortDirection) -> Self {
        self.0.prop(sys::XTK_PROP_SORT_DIRECTION, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_resize(self, f: impl Fn(f32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_RESIZE, move |p| f(payload::f32_(p)));
        self
    }
    pub fn on_fit(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_FIT, msg);
        self
    }
    pub fn on_reorder(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_REORDER, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Colitem<'ui, M>> for El<'ui, M> {
    fn from(c: Colitem<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Colitem<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Commandbar<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn commandbar(&self) -> Commandbar<'ui, M> {
        let c = Commandbar(self.el(sys::XTK_CTRL_COMMANDBAR, &raw const sys::flux_ctrl_commandbar));
        c
    }
}

impl<'ui, M: 'static> Commandbar<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn open(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_OPEN, Val::Bool(v));
        self
    }
    pub fn sticky(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_IS_STICKY, Val::Bool(v));
        self
    }
    pub fn mode(self, v: AppBarMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLOSED_DISPLAY_MODE, Val::Enum(v as u32));
        self
    }
    pub fn labels(self, v: LabelPosition) -> Self {
        self.0.prop(sys::XTK_PROP_DEFAULT_LABEL_POSITION, Val::Enum(v as u32));
        self
    }
    pub fn more(self, v: OverflowButton) -> Self {
        self.0.prop(sys::XTK_PROP_OVERFLOW_BUTTON_VISIBILITY, Val::Enum(v as u32));
        self
    }
    pub fn dynamic(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_DYNAMIC_OVERFLOW, Val::Bool(v));
        self
    }
    pub fn flat(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FLAT, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_open(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_OPEN, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_opening(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENING, msg);
        self
    }
    pub fn on_opened(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_OPENED, msg);
        self
    }
    pub fn on_closing(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSING, msg);
        self
    }
    pub fn on_closed(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_CLOSED, msg);
        self
    }
    pub fn on_overflowchanging(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_OVERFLOW_CHANGING, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Commandbar<'ui, M>> for El<'ui, M> {
    fn from(c: Commandbar<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Commandbar<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Appbarbutton<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn appbarbutton(&self, text: impl AsRef<str>) -> Appbarbutton<'ui, M> {
        let c = Appbarbutton(self.el(sys::XTK_CTRL_APPBARBUTTON, &raw const sys::flux_ctrl_appbarbutton));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Appbarbutton<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn labelpos(self, v: ElementLabel) -> Self {
        self.0.prop(sys::XTK_PROP_LABEL_POSITION, Val::Enum(v as u32));
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn secondary(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SECONDARY, Val::Bool(v));
        self
    }
    pub fn order(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_DYNAMIC_OVERFLOW_ORDER, Val::I32(v));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        let fly = self.0.fresh(sys::XTK_CTRL_MENUFLY, &raw const sys::flux_ctrl_menufly);
        items.attach(&fly);
        self.0.kid(fly.id);
        self
    }
}

impl<'ui, M: 'static> From<Appbarbutton<'ui, M>> for El<'ui, M> {
    fn from(c: Appbarbutton<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Appbarbutton<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Appbartoggle<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn appbartoggle(&self, text: impl AsRef<str>) -> Appbartoggle<'ui, M> {
        let c = Appbartoggle(self.el(sys::XTK_CTRL_APPBARTOGGLE, &raw const sys::flux_ctrl_appbartoggle));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Appbartoggle<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn labelpos(self, v: ElementLabel) -> Self {
        self.0.prop(sys::XTK_PROP_LABEL_POSITION, Val::Enum(v as u32));
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn secondary(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SECONDARY, Val::Bool(v));
        self
    }
    pub fn order(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_DYNAMIC_OVERFLOW_ORDER, Val::I32(v));
        self
    }
    pub fn clickmode(self, v: ClickMode) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_MODE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_change(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_CHANGE_BOOL, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Appbartoggle<'ui, M>> for El<'ui, M> {
    fn from(c: Appbartoggle<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Appbartoggle<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Appbarsep<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn appbarsep(&self) -> Appbarsep<'ui, M> {
        let c = Appbarsep(self.el(sys::XTK_CTRL_APPBARSEP, &raw const sys::flux_ctrl_appbarsep));
        c
    }
}

impl<'ui, M: 'static> Appbarsep<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn secondary(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SECONDARY, Val::Bool(v));
        self
    }
    pub fn order(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_DYNAMIC_OVERFLOW_ORDER, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Appbarsep<'ui, M>> for El<'ui, M> {
    fn from(c: Appbarsep<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Appbarsep<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Appbarelement<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn appbarelement(&self) -> Appbarelement<'ui, M> {
        let c = Appbarelement(self.el(sys::XTK_CTRL_APPBARELEMENT, &raw const sys::flux_ctrl_appbarelement));
        c
    }
}

impl<'ui, M: 'static> Appbarelement<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn pl(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn pt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self
    }
    pub fn pr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn pb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn secondary(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SECONDARY, Val::Bool(v));
        self
    }
    pub fn order(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_DYNAMIC_OVERFLOW_ORDER, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn p(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn px(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn py(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn padding(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_PADDING_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_PADDING_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Appbarelement<'ui, M>> for El<'ui, M> {
    fn from(c: Appbarelement<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Appbarelement<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Groupheader<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn groupheader(&self) -> Groupheader<'ui, M> {
        let c = Groupheader(self.el(sys::XTK_CTRL_GROUPHEADER, &raw const sys::flux_ctrl_groupheader));
        c
    }
}

impl<'ui, M: 'static> Groupheader<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Groupheader<'ui, M>> for El<'ui, M> {
    fn from(c: Groupheader<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Groupheader<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Navslot<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn navslot(&self) -> Navslot<'ui, M> {
        let c = Navslot(self.el(sys::XTK_CTRL_NAVSLOT, &raw const sys::flux_ctrl_navslot));
        c
    }
}

impl<'ui, M: 'static> Navslot<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn slot(self, v: NavSlot) -> Self {
        self.0.prop(sys::XTK_PROP_NAV_SLOT, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn titleslot(self, v: TitleBarSlot) -> Self {
        self.0.prop(sys::XTK_PROP_NAV_SLOT, Val::Enum(v as u32));
        self
    }
    pub fn settingsslot(self, v: SettingsSlot) -> Self {
        self.0.prop(sys::XTK_PROP_NAV_SLOT, Val::Enum(v as u32));
        self
    }
    pub fn tipslot(self, v: TipSlot) -> Self {
        self.0.prop(sys::XTK_PROP_NAV_SLOT, Val::Enum(v as u32));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Navslot<'ui, M>> for El<'ui, M> {
    fn from(c: Navslot<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Navslot<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Frame<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn frame(&self) -> Frame<'ui, M> {
        let c = Frame(self.el(sys::XTK_CTRL_FRAME, &raw const sys::flux_ctrl_frame));
        c
    }
}

impl<'ui, M: 'static> Frame<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn shrink(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_SHRINK, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn transition(self, v: NavTransitionKind) -> Self {
        self.0.prop(sys::XTK_PROP_FRAME_TRANSITION, Val::Enum(v as u32));
        self
    }
    pub fn is_back(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_FRAME_BACK, Val::Bool(v));
        self
    }
    pub fn page_key(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_FRAME_PAGE_KEY, Val::I32(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Frame<'ui, M>> for El<'ui, M> {
    fn from(c: Frame<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Frame<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Fonticon<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn fonticon(&self, text: impl AsRef<str>) -> Fonticon<'ui, M> {
        let c = Fonticon(self.el(sys::XTK_CTRL_FONTICON, &raw const sys::flux_ctrl_fonticon));
        c.0.text(sys::XTK_PROP_ICON, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Fonticon<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn fontfamily(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_FONT_FAMILY, v.as_ref());
        self
    }
    pub fn fontsize(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_FONT_SIZE, Val::F32(v.f32()));
        self
    }
    pub fn fontweight(self, v: FontWeight) -> Self {
        self.0.prop(sys::XTK_PROP_FONT_WEIGHT, Val::Enum(v as u32));
        self
    }
    pub fn fg(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_FOREGROUND, Val::Color(v));
        self
    }
    pub fn mirrorrtl(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_MIRROR_RTL, Val::Bool(v));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Fonticon<'ui, M>> for El<'ui, M> {
    fn from(c: Fonticon<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Fonticon<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Rectangle<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn rectangle(&self) -> Rectangle<'ui, M> {
        let c = Rectangle(self.el(sys::XTK_CTRL_RECTANGLE, &raw const sys::flux_ctrl_rectangle));
        c.0.prop(sys::XTK_PROP_SHAPE_STRETCH, Val::Enum(sys::XTK_STRETCH_FILL as u32));
        c
    }
}

impl<'ui, M: 'static> Rectangle<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn fill(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_FILL, Val::Color(v));
        self
    }
    pub fn stroke(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STROKE, Val::Color(v));
        self
    }
    pub fn strokewidth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn stretch(self, v: Stretch) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STRETCH, Val::Enum(v as u32));
        self
    }
    pub fn startcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_START_CAP, Val::Enum(v as u32));
        self
    }
    pub fn endcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_END_CAP, Val::Enum(v as u32));
        self
    }
    pub fn dashcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_CAP, Val::Enum(v as u32));
        self
    }
    pub fn linejoin(self, v: LineJoin) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_JOIN, Val::Enum(v as u32));
        self
    }
    pub fn miterlimit(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_MITER_LIMIT, Val::F32(v.f32()));
        self
    }
    pub fn dashoffset(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_OFFSET, Val::F32(v.f32()));
        self
    }
    pub fn rx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_RADIUS_X, Val::F32(v.f32()));
        self
    }
    pub fn ry(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_RADIUS_Y, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn fillgrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_FILL_GRAD, v);
        self
    }
    pub fn strokegrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_STROKE_GRAD, v);
        self
    }
    pub fn dasharray(self, v: &[f32]) -> Self {
        self.0.arena().set_f32s(self.0.id, sys::XTK_PROP_STROKE_DASH_ARRAY, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Rectangle<'ui, M>> for El<'ui, M> {
    fn from(c: Rectangle<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Rectangle<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Ellipse<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn ellipse(&self) -> Ellipse<'ui, M> {
        let c = Ellipse(self.el(sys::XTK_CTRL_ELLIPSE, &raw const sys::flux_ctrl_ellipse));
        c.0.prop(sys::XTK_PROP_SHAPE_STRETCH, Val::Enum(sys::XTK_STRETCH_FILL as u32));
        c
    }
}

impl<'ui, M: 'static> Ellipse<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn fill(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_FILL, Val::Color(v));
        self
    }
    pub fn stroke(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STROKE, Val::Color(v));
        self
    }
    pub fn strokewidth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn stretch(self, v: Stretch) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STRETCH, Val::Enum(v as u32));
        self
    }
    pub fn startcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_START_CAP, Val::Enum(v as u32));
        self
    }
    pub fn endcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_END_CAP, Val::Enum(v as u32));
        self
    }
    pub fn dashcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_CAP, Val::Enum(v as u32));
        self
    }
    pub fn linejoin(self, v: LineJoin) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_JOIN, Val::Enum(v as u32));
        self
    }
    pub fn miterlimit(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_MITER_LIMIT, Val::F32(v.f32()));
        self
    }
    pub fn dashoffset(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_OFFSET, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn fillgrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_FILL_GRAD, v);
        self
    }
    pub fn strokegrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_STROKE_GRAD, v);
        self
    }
    pub fn dasharray(self, v: &[f32]) -> Self {
        self.0.arena().set_f32s(self.0.id, sys::XTK_PROP_STROKE_DASH_ARRAY, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Ellipse<'ui, M>> for El<'ui, M> {
    fn from(c: Ellipse<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Ellipse<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Line<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn line(&self) -> Line<'ui, M> {
        let c = Line(self.el(sys::XTK_CTRL_LINE, &raw const sys::flux_ctrl_line));
        c
    }
}

impl<'ui, M: 'static> Line<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn fill(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_FILL, Val::Color(v));
        self
    }
    pub fn stroke(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STROKE, Val::Color(v));
        self
    }
    pub fn strokewidth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn stretch(self, v: Stretch) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STRETCH, Val::Enum(v as u32));
        self
    }
    pub fn startcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_START_CAP, Val::Enum(v as u32));
        self
    }
    pub fn endcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_END_CAP, Val::Enum(v as u32));
        self
    }
    pub fn dashcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_CAP, Val::Enum(v as u32));
        self
    }
    pub fn linejoin(self, v: LineJoin) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_JOIN, Val::Enum(v as u32));
        self
    }
    pub fn miterlimit(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_MITER_LIMIT, Val::F32(v.f32()));
        self
    }
    pub fn dashoffset(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_OFFSET, Val::F32(v.f32()));
        self
    }
    pub fn x1(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_LINE_X1, Val::F32(v.f32()));
        self
    }
    pub fn y1(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_LINE_Y1, Val::F32(v.f32()));
        self
    }
    pub fn x2(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_LINE_X2, Val::F32(v.f32()));
        self
    }
    pub fn y2(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_LINE_Y2, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn fillgrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_FILL_GRAD, v);
        self
    }
    pub fn strokegrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_STROKE_GRAD, v);
        self
    }
    pub fn dasharray(self, v: &[f32]) -> Self {
        self.0.arena().set_f32s(self.0.id, sys::XTK_PROP_STROKE_DASH_ARRAY, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Line<'ui, M>> for El<'ui, M> {
    fn from(c: Line<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Line<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Polyline<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn polyline(&self) -> Polyline<'ui, M> {
        let c = Polyline(self.el(sys::XTK_CTRL_POLYLINE, &raw const sys::flux_ctrl_polyline));
        c
    }
}

impl<'ui, M: 'static> Polyline<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn fill(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_FILL, Val::Color(v));
        self
    }
    pub fn stroke(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STROKE, Val::Color(v));
        self
    }
    pub fn strokewidth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn stretch(self, v: Stretch) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STRETCH, Val::Enum(v as u32));
        self
    }
    pub fn startcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_START_CAP, Val::Enum(v as u32));
        self
    }
    pub fn endcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_END_CAP, Val::Enum(v as u32));
        self
    }
    pub fn dashcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_CAP, Val::Enum(v as u32));
        self
    }
    pub fn linejoin(self, v: LineJoin) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_JOIN, Val::Enum(v as u32));
        self
    }
    pub fn miterlimit(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_MITER_LIMIT, Val::F32(v.f32()));
        self
    }
    pub fn dashoffset(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_OFFSET, Val::F32(v.f32()));
        self
    }
    pub fn fillrule(self, v: FillRule) -> Self {
        self.0.prop(sys::XTK_PROP_FILL_RULE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn fillgrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_FILL_GRAD, v);
        self
    }
    pub fn strokegrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_STROKE_GRAD, v);
        self
    }
    pub fn dasharray(self, v: &[f32]) -> Self {
        self.0.arena().set_f32s(self.0.id, sys::XTK_PROP_STROKE_DASH_ARRAY, v);
        self
    }
    pub fn points(self, v: &[(f32, f32)]) -> Self {
        self.0.arena().set_points(self.0.id, sys::XTK_PROP_SHAPE_POINTS, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Polyline<'ui, M>> for El<'ui, M> {
    fn from(c: Polyline<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Polyline<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Polygon<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn polygon(&self) -> Polygon<'ui, M> {
        let c = Polygon(self.el(sys::XTK_CTRL_POLYGON, &raw const sys::flux_ctrl_polygon));
        c
    }
}

impl<'ui, M: 'static> Polygon<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn fill(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_FILL, Val::Color(v));
        self
    }
    pub fn stroke(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STROKE, Val::Color(v));
        self
    }
    pub fn strokewidth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn stretch(self, v: Stretch) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STRETCH, Val::Enum(v as u32));
        self
    }
    pub fn startcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_START_CAP, Val::Enum(v as u32));
        self
    }
    pub fn endcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_END_CAP, Val::Enum(v as u32));
        self
    }
    pub fn dashcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_CAP, Val::Enum(v as u32));
        self
    }
    pub fn linejoin(self, v: LineJoin) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_JOIN, Val::Enum(v as u32));
        self
    }
    pub fn miterlimit(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_MITER_LIMIT, Val::F32(v.f32()));
        self
    }
    pub fn dashoffset(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_OFFSET, Val::F32(v.f32()));
        self
    }
    pub fn fillrule(self, v: FillRule) -> Self {
        self.0.prop(sys::XTK_PROP_FILL_RULE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn fillgrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_FILL_GRAD, v);
        self
    }
    pub fn strokegrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_STROKE_GRAD, v);
        self
    }
    pub fn dasharray(self, v: &[f32]) -> Self {
        self.0.arena().set_f32s(self.0.id, sys::XTK_PROP_STROKE_DASH_ARRAY, v);
        self
    }
    pub fn points(self, v: &[(f32, f32)]) -> Self {
        self.0.arena().set_points(self.0.id, sys::XTK_PROP_SHAPE_POINTS, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Polygon<'ui, M>> for El<'ui, M> {
    fn from(c: Polygon<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Polygon<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Path<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn path(&self, text: impl AsRef<str>) -> Path<'ui, M> {
        let c = Path(self.el(sys::XTK_CTRL_PATH, &raw const sys::flux_ctrl_path));
        c.0.text(sys::XTK_PROP_PATH_DATA, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Path<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn fill(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_FILL, Val::Color(v));
        self
    }
    pub fn stroke(self, v: u32) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STROKE, Val::Color(v));
        self
    }
    pub fn strokewidth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn stretch(self, v: Stretch) -> Self {
        self.0.prop(sys::XTK_PROP_SHAPE_STRETCH, Val::Enum(v as u32));
        self
    }
    pub fn startcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_START_CAP, Val::Enum(v as u32));
        self
    }
    pub fn endcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_END_CAP, Val::Enum(v as u32));
        self
    }
    pub fn dashcap(self, v: LineCap) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_CAP, Val::Enum(v as u32));
        self
    }
    pub fn linejoin(self, v: LineJoin) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_JOIN, Val::Enum(v as u32));
        self
    }
    pub fn miterlimit(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_MITER_LIMIT, Val::F32(v.f32()));
        self
    }
    pub fn dashoffset(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_STROKE_DASH_OFFSET, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn fillgrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_FILL_GRAD, v);
        self
    }
    pub fn strokegrad(self, v: LinearGrad) -> Self {
        self.0.arena().set_grad(self.0.id, sys::XTK_PROP_SHAPE_STROKE_GRAD, v);
        self
    }
    pub fn dasharray(self, v: &[f32]) -> Self {
        self.0.arena().set_f32s(self.0.id, sys::XTK_PROP_STROKE_DASH_ARRAY, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Path<'ui, M>> for El<'ui, M> {
    fn from(c: Path<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Path<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Segmented<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn segmented(&self) -> Segmented<'ui, M> {
        let c = Segmented(self.el(sys::XTK_CTRL_SEGMENTED, &raw const sys::flux_ctrl_segmented));
        c
    }
}

impl<'ui, M: 'static> Segmented<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn sel(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED_INDEX, Val::I32(v));
        self
    }
    pub fn nitem(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(v));
        self
    }
    pub fn dir(self, v: StackDirection) -> Self {
        self.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(v as u32));
        self
    }
    pub fn mode(self, v: ListSelMode) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTION_MODE, Val::Enum(v as u32));
        self
    }
    pub fn style(self, v: SegmentedStyle) -> Self {
        self.0.prop(sys::XTK_PROP_SEGMENTED_STYLE, Val::Enum(v as u32));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn selranges(self, v: &[SelRange]) -> Self {
        self.0.arena().set_selranges(self.0.id, sys::XTK_PROP_SELECTED_RANGES, v);
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_select(self, f: impl Fn(i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT, move |p| f(payload::i32_(p)));
        self
    }
    pub fn on_selectranges(self, f: impl Fn(Vec<SelRange>, i32) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_SELECT_RANGES, move |p| {
            let (a, b) = payload::ranges(p);
            f(a, b)
        });
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
    pub fn items<T: Into<Segment>>(self, items: impl IntoIterator<Item = T>) -> Self {
        self.0.model(|_| Model::Segments(items.into_iter().map(Into::into).collect()));
        self
    }
}

impl<'ui, M: 'static> From<Segmented<'ui, M>> for El<'ui, M> {
    fn from(c: Segmented<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Segmented<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Segitem<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn segitem(&self, text: impl AsRef<str>) -> Segitem<'ui, M> {
        let c = Segitem(self.el(sys::XTK_CTRL_SEGITEM, &raw const sys::flux_ctrl_segitem));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Segitem<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn selected(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_SELECTED, Val::Bool(v));
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn checked(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CHECKED, Val::Bool(v));
        self
    }
    pub fn menukind(self, v: MenuItemKind) -> Self {
        self.0.prop(sys::XTK_PROP_MENU_ITEM_KIND, Val::Enum(v as u32));
        self
    }
    pub fn groupname(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_GROUP_NAME, v.as_ref());
        self
    }
    pub fn accel(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACCELERATOR_TEXT, v.as_ref());
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Segitem<'ui, M>> for El<'ui, M> {
    fn from(c: Segitem<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Segitem<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Settingscard<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn settingscard(&self, text: impl AsRef<str>) -> Settingscard<'ui, M> {
        let c = Settingscard(self.el(sys::XTK_CTRL_SETTINGSCARD, &raw const sys::flux_ctrl_settingscard));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Settingscard<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn description(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DESCRIPTION, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn clickable(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_CLICK_ENABLED, Val::Bool(v));
        self
    }
    pub fn actionicon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACTION_ICON, v.as_ref());
        self
    }
    pub fn actiontip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ACTION_TOOLTIP, v.as_ref());
        self
    }
    pub fn actionvisible(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ACTION_VISIBLE, Val::Bool(v));
        self
    }
    pub fn align(self, v: SettingsAlign) -> Self {
        self.0.prop(sys::XTK_PROP_CONTENT_ALIGN, Val::Enum(v as u32));
        self
    }
    pub fn wrapwidth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP_THRESHOLD, Val::F32(v.f32()));
        self
    }
    pub fn noiconwidth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP_NO_ICON_THRESHOLD, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_invoke(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_INVOKE, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Settingscard<'ui, M>> for El<'ui, M> {
    fn from(c: Settingscard<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Settingscard<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

pub struct Settingsexpander<'ui, M: 'static>(pub(crate) El<'ui, M>);

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn settingsexpander(&self, text: impl AsRef<str>) -> Settingsexpander<'ui, M> {
        let c = Settingsexpander(self.el(sys::XTK_CTRL_SETTINGSEXPANDER, &raw const sys::flux_ctrl_settingsexpander));
        c.0.text(sys::XTK_PROP_TEXT, text.as_ref());
        c
    }
}

impl<'ui, M: 'static> Settingsexpander<'ui, M> {
    pub fn key(self, key: impl Hash) -> Self {
        self.0.key(crate::ui::hash(key));
        self
    }
    pub fn focus(self, token: impl Hash) -> Self {
        self.0.focus(crate::ui::hash(token));
        self
    }
    pub fn child(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn children(self, kids: impl Kids<'ui, M>) -> Self {
        kids.attach(&self.0);
        self
    }
    pub fn context_menu<K: Kids<'ui, M>>(self, items: K) -> Self {
        self.0.push_context_menu(items);
        self
    }
    pub fn popup(self, popup: impl Kids<'ui, M>) -> Self {
        popup.attach(&self.0);
        self
    }
    pub fn extend<K: Kids<'ui, M>>(self, kids: impl IntoIterator<Item = K>) -> Self {
        for kid in kids {
            kid.attach(&self.0);
        }
        self
    }
    pub fn w(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WIDTH, Val::F32(v.f32()));
        self
    }
    pub fn h(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_HEIGHT, Val::F32(v.f32()));
        self
    }
    pub fn grow(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_GROW, Val::F32(v.f32()));
        self
    }
    pub fn alignself(self, v: FlexAlign) -> Self {
        self.0.prop(sys::XTK_PROP_ALIGN_SELF, Val::Enum(v as u32));
        self
    }
    pub fn ml(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self
    }
    pub fn mt(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self
    }
    pub fn mr(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn mb(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn tip(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_TOOLTIP, v.as_ref());
        self
    }
    pub fn lang(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_LANG, v.as_ref());
        self
    }
    pub fn icon(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_ICON, v.as_ref());
        self
    }
    pub fn description(self, v: impl AsRef<str>) -> Self {
        self.0.text(sys::XTK_PROP_DESCRIPTION, v.as_ref());
        self
    }
    pub fn enabled(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_ENABLED, Val::Bool(v));
        self
    }
    pub fn expanded(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_EXPANDED, Val::Bool(v));
        self
    }
    pub fn wrapwidth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP_THRESHOLD, Val::F32(v.f32()));
        self
    }
    pub fn noiconwidth(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_WRAP_NO_ICON_THRESHOLD, Val::F32(v.f32()));
        self
    }
    pub fn tabstop(self, v: bool) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_STOP, Val::Bool(v));
        self
    }
    pub fn tabindex(self, v: i32) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_INDEX, Val::I32(v));
        self
    }
    pub fn tabnav(self, v: TabNav) -> Self {
        self.0.prop(sys::XTK_PROP_TAB_NAV, Val::Enum(v as u32));
        self
    }
    pub fn m(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn mx(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(v.f32()));
        self
    }
    pub fn my(self, v: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(v.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(v.f32()));
        self
    }
    pub fn margin(self, l: impl Num, t: impl Num, r: impl Num, b: impl Num) -> Self {
        self.0.prop(sys::XTK_PROP_MARGIN_LEFT, Val::F32(l.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_TOP, Val::F32(t.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_RIGHT, Val::F32(r.f32()));
        self.0.prop(sys::XTK_PROP_MARGIN_BOTTOM, Val::F32(b.f32()));
        self
    }
    pub fn a11y(self, a11y: A11y) -> Self {
        self.0.a11y(a11y);
        self
    }
    pub fn on_toggle(self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.0.on(sys::XTK_EVENT_TOGGLE, move |p| f(payload::bool_(p)));
        self
    }
    pub fn on_expanding(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_EXPANDING, msg);
        self
    }
    pub fn on_collapsed(self, msg: M) -> Self
    where
        M: Clone,
    {
        self.0.on_value(sys::XTK_EVENT_COLLAPSED, msg);
        self
    }
    pub fn on_keydown(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_DOWN, f);
        self
    }
    pub fn on_keyup(self, f: impl Fn(KeyEvent) -> Option<M> + 'static) -> Self {
        self.0.on_key(sys::XTK_EVENT_KEY_UP, f);
        self
    }
}

impl<'ui, M: 'static> From<Settingsexpander<'ui, M>> for El<'ui, M> {
    fn from(c: Settingsexpander<'ui, M>) -> Self {
        c.0
    }
}

impl<'ui, M: 'static> Kids<'ui, M> for Settingsexpander<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.0.id);
    }
}

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn row(&self) -> Container<'ui, M> {
        let c = Container(self.el(sys::XTK_CTRL_CONTAINER, &raw const sys::flux_ctrl_container));
        c.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(sys::XTK_STACK_ROW as u32));
        c.0.prop(sys::XTK_PROP_FILL, Val::Bool(false));
        c
    }
}

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn column(&self) -> Container<'ui, M> {
        let c = Container(self.el(sys::XTK_CTRL_CONTAINER, &raw const sys::flux_ctrl_container));
        c.0.prop(sys::XTK_PROP_ORIENTATION, Val::Enum(sys::XTK_STACK_COLUMN as u32));
        c.0.prop(sys::XTK_PROP_FILL, Val::Bool(false));
        c
    }
}

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn iconbutton(&self) -> Button<'ui, M> {
        let c = Button(self.el(sys::XTK_CTRL_BUTTON, &raw const sys::flux_ctrl_button));
        c
    }
}

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn icontoggle(&self) -> Toggle<'ui, M> {
        let c = Toggle(self.el(sys::XTK_CTRL_TOGGLE, &raw const sys::flux_ctrl_toggle));
        c
    }
}

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn iconappbarbutton(&self) -> Appbarbutton<'ui, M> {
        let c = Appbarbutton(self.el(sys::XTK_CTRL_APPBARBUTTON, &raw const sys::flux_ctrl_appbarbutton));
        c
    }
}

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn iconappbartoggle(&self) -> Appbartoggle<'ui, M> {
        let c = Appbartoggle(self.el(sys::XTK_CTRL_APPBARTOGGLE, &raw const sys::flux_ctrl_appbartoggle));
        c
    }
}

impl<'ui, M: 'static> Ui<'ui, M> {
    pub fn menusep(&self) -> Menuitem<'ui, M> {
        Menuitem(self.el(sys::XTK_CTRL_MENUITEM, &raw const sys::flux_ctrl_menuitem))
    }
}
