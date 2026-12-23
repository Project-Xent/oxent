use core::ffi::CStr;
use oxent_sys::*;

fn main() {
    let desc = unsafe { &*xtk_catalog_control(XTK_CTRL_BUTTON) };
    let name = unsafe { CStr::from_ptr(desc.name) };
    let words = unsafe { core::slice::from_raw_parts(desc.properties, XTK_PROP_STANDARD_COUNT as usize / 32 + 1) };
    let props: u32 = words.iter().map(|w| w.count_ones()).sum();
    println!("{} props={} events={}", name.to_str().unwrap(), props, desc.event_count);
}
