use crate::Backdrop;
use core::ffi::{c_char, c_int, c_void};
use oxent_sys as sys;
use std::ffi::CString;

unsafe extern "C" {
    fn flux_image_respath(path: *const c_char) -> u64;
    fn flux_image_respixels(pixels: *const c_void, width: u32, height: u32, stride: u32, format: c_int) -> u64;
    fn flux_image_resupdate(
        res: u64,
        pixels: *const c_void,
        width: u32,
        height: u32,
        stride: u32,
        format: c_int,
    ) -> bool;
    fn flux_image_resfree(res: u64);
    fn flux_animations_enabled() -> bool;
    fn flux_anim_override(mode: c_int);
    fn flux_theme_systemdark() -> bool;
    fn flux_app_window(app: *mut sys::FluxApp) -> *mut c_void;
    fn flux_window_setbackdrop(win: *mut c_void, backdrop: c_int);
    fn xtk_nav_transition(prev: c_int, next: c_int, mode: c_int) -> c_int;
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PixelFormat {
    #[default]
    Bgra8 = 0,
    Rgba8 = 1,
    Bgra8Premul = 2,
    Rgba8Premul = 3,
}

fn valid_pixels(pixels: &[u8], width: u32, height: u32, stride: u32) -> bool {
    if width == 0 || height == 0 {
        return false;
    }
    let Some(row) = (width as usize).checked_mul(4) else { return false };
    let s = if stride == 0 { row } else { stride as usize };
    if s < row {
        return false;
    }
    let Some(need) = (height as usize - 1).checked_mul(s).and_then(|n| n.checked_add(row)) else { return false };
    pixels.len() >= need
}

pub fn image_source(path: &str) -> u64 {
    match CString::new(path) {
        Ok(p) => unsafe { flux_image_respath(p.as_ptr()) },
        Err(_) => 0,
    }
}

pub fn image_pixels(pixels: &[u8], width: u32, height: u32, stride: u32, format: PixelFormat) -> u64 {
    if !valid_pixels(pixels, width, height, stride) {
        return 0;
    }
    unsafe { flux_image_respixels(pixels.as_ptr().cast(), width, height, stride, format as c_int) }
}

pub fn image_pixels_update(res: u64, pixels: &[u8], width: u32, height: u32, stride: u32, format: PixelFormat) -> bool {
    if !valid_pixels(pixels, width, height, stride) {
        return false;
    }
    unsafe { flux_image_resupdate(res, pixels.as_ptr().cast(), width, height, stride, format as c_int) }
}

pub fn image_pixels_free(res: u64) {
    unsafe { flux_image_resfree(res) }
}

pub fn animations_enabled() -> bool {
    unsafe { flux_animations_enabled() }
}

pub fn set_animations(mode: i32) {
    unsafe { flux_anim_override(mode) }
}

pub fn system_dark() -> bool {
    unsafe { flux_theme_systemdark() }
}

pub fn set_backdrop(backdrop: Backdrop) -> bool {
    let app = crate::reconcile::live_app();
    if app.is_null() {
        return false;
    }
    unsafe { flux_window_setbackdrop(flux_app_window(app), backdrop as c_int) };
    true
}

pub fn nav_transition(prev: i32, next: i32, mode: crate::NavPaneMode) -> crate::NavTransitionKind {
    use crate::NavTransitionKind as K;
    match unsafe { xtk_nav_transition(prev, next, mode as c_int) } as u32 {
        x if x == K::SlideRight as u32 => K::SlideRight,
        x if x == K::SlideLeft as u32 => K::SlideLeft,
        x if x == K::SlideBottom as u32 => K::SlideBottom,
        x if x == K::DrillIn as u32 => K::DrillIn,
        x if x == K::Suppress as u32 => K::Suppress,
        _ => K::Entrance,
    }
}
