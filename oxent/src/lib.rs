mod channel;
mod controls;
mod ffi;
#[doc(hidden)]
pub mod hot;
mod platform;
mod reconcile;
mod ui;

pub use channel::Channel;
pub use controls::*;
pub use oxent_macros::Model;
pub use oxent_sys as sys;
pub use platform::{
    PixelFormat, animations_enabled, image_pixels, image_pixels_free, image_pixels_update, image_source,
    nav_transition, set_animations, set_backdrop, system_dark,
};
pub use reconcile::invalidate;
pub use ui::{A11y, Dl, El, Kids, MotionOpts, Num, StrokeStyle, Style, Ui, connected, connected_coord, motion, styled};

pub trait App: Sized + 'static {
    type Msg: Clone + 'static;
    fn update(&mut self, msg: Self::Msg);
    fn view<'ui>(&'ui self, ui: &Ui<'ui, Self::Msg>) -> impl Into<El<'ui, Self::Msg>>;
}

#[derive(Clone, Debug)]
pub enum Value {
    Bool(bool),
    I32(i32),
    F32(f32),
    F64(f64),
    Enum(u32),
    Color(u32),
    Str(String),
    Resource(u64),
    Bytes(Vec<u8>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelRange {
    pub first: i32,
    pub last: i32,
}

impl SelRange {
    pub const fn new(first: i32, last: i32) -> Self {
        SelRange { first, last }
    }

    pub fn has(&self, index: i32) -> bool {
        index >= self.first && index <= self.last
    }
}

pub fn selranges_has(ranges: &[SelRange], index: i32) -> bool {
    ranges
        .binary_search_by(|r| {
            if index < r.first {
                core::cmp::Ordering::Greater
            } else if index > r.last {
                core::cmp::Ordering::Less
            } else {
                core::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

pub fn selranges_count(ranges: &[SelRange]) -> usize {
    ranges.iter().map(|r| if r.last >= r.first { (r.last - r.first + 1) as usize } else { 0 }).sum()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearGrad {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub s0: f32,
    pub s1: f32,
    pub c0: u32,
    pub c1: u32,
}

impl LinearGrad {
    pub const fn new(x0: f32, y0: f32, x1: f32, y1: f32, c0: u32, c1: u32) -> Self {
        LinearGrad { x0, y0, x1, y1, s0: 0.0, s1: 1.0, c0, c1 }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeNode {
    pub text: String,
    pub icon: Option<String>,
    pub expanded: bool,
    pub disabled: bool,
    pub checked: bool,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(text: impl Into<String>) -> Self {
        TreeNode { text: text.into(), ..Default::default() }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn expanded(mut self, v: bool) -> Self {
        self.expanded = v;
        self
    }

    pub fn children(mut self, kids: Vec<TreeNode>) -> Self {
        self.children = kids;
        self
    }
}

pub type Key = KeyCode;

pub mod key_mod {
    pub const NONE: u32 = oxent_sys::XTK_KEY_MOD_NONE as u32;
    pub const SHIFT: u32 = oxent_sys::XTK_KEY_MOD_SHIFT as u32;
    pub const CTRL: u32 = oxent_sys::XTK_KEY_MOD_CTRL as u32;
    pub const ALT: u32 = oxent_sys::XTK_KEY_MOD_ALT as u32;
    pub const META: u32 = oxent_sys::XTK_KEY_MOD_META as u32;
    pub const REPEAT: u32 = oxent_sys::XTK_KEY_MOD_REPEAT as u32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    pub code: KeyCode,
    pub mods: u32,
}

impl KeyEvent {
    pub(crate) fn from_raw(code: u32, mods: u32) -> Self {
        let key = if code <= KeyCode::Grave as u32 {
            unsafe { core::mem::transmute::<u32, KeyCode>(code) }
        } else {
            KeyCode::None
        };
        KeyEvent { code: key, mods }
    }

    pub fn ctrl(&self) -> bool {
        (self.mods & key_mod::CTRL) != 0
    }

    pub fn shift(&self) -> bool {
        (self.mods & key_mod::SHIFT) != 0
    }

    pub fn alt(&self) -> bool {
        (self.mods & key_mod::ALT) != 0
    }

    pub fn meta(&self) -> bool {
        (self.mods & key_mod::META) != 0
    }

    pub fn repeat(&self) -> bool {
        (self.mods & key_mod::REPEAT) != 0
    }
}

impl Value {
    fn reset(&self, id: u32, ty: u32) -> Value {
        match self {
            Value::F32(_) if id == sys::XTK_PROP_WIDTH || id == sys::XTK_PROP_HEIGHT => Value::F32(f32::NAN),
            Value::Bool(_) if id == sys::XTK_PROP_TAB_STOP => Value::Bool(unsafe { sys::xtk_catalog_tabstop(ty) }),
            Value::Bool(_) => Value::Bool(id == sys::XTK_PROP_ENABLED),
            Value::I32(_) if id == sys::XTK_PROP_TAB_INDEX => Value::I32(i32::MAX),
            Value::I32(_) => Value::I32(0),
            Value::F32(_) => Value::F32(0.0),
            Value::F64(_) => Value::F64(0.0),
            Value::Enum(_) => Value::Enum(0),
            Value::Color(_) => Value::Color(0),
            Value::Str(_) => Value::Str(String::new()),
            Value::Resource(_) => Value::Resource(0),
            Value::Bytes(_) => Value::Bytes(Vec::new()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollPos {
    pub x: f32,
    pub y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl ScrollPos {
    pub fn at_end(&self) -> bool {
        self.y >= self.max_y - 1.0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Backdrop {
    None,
    #[default]
    Mica,
    MicaAlt,
    Acrylic,
}

pub struct Window<'a> {
    pub title: &'a str,
    pub width: i32,
    pub height: i32,
    pub theme: Theme,
    pub backdrop: Backdrop,
}

impl Default for Window<'_> {
    fn default() -> Self {
        Window { title: "oxent", width: 960, height: 640, theme: Theme::System, backdrop: Backdrop::Mica }
    }
}

pub fn run<A: App>(window: Window<'_>, app: A) -> i32 {
    reconcile::run(window, app)
}

#[doc(hidden)]
pub fn launch<A: App>(window: Window<'_>, init: fn() -> A, name: &str, dir: &str) -> i32 {
    #[cfg(feature = "hot")]
    {
        let _ = init;
        hot::host(window, name, dir)
    }
    #[cfg(not(feature = "hot"))]
    {
        let _ = (name, dir);
        run(window, init())
    }
}

#[macro_export]
macro_rules! app {
    ($model:ty, $init:expr, $window:expr) => {
        struct __OxentInit;

        impl $crate::hot::Init<$model> for __OxentInit {
            fn init() -> $model {
                $init
            }
        }

        static __OXENT_HOT: $crate::hot::Desc = $crate::hot::desc::<$model, __OxentInit>();

        #[unsafe(no_mangle)]
        pub extern "C" fn oxent_hot_module() -> *const $crate::hot::Desc {
            &__OXENT_HOT
        }

        #[allow(dead_code)]
        fn main() {
            let init: fn() -> $model = <__OxentInit as $crate::hot::Init<$model>>::init;
            ::std::process::exit($crate::launch($window, init, env!("CARGO_CRATE_NAME"), env!("CARGO_MANIFEST_DIR")));
        }
    };
}
