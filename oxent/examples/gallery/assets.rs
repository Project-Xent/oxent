use std::path::Path;

const WALLPAPER: &str = r"C:\Windows\Web\Wallpaper\Windows\img0.jpg";

pub fn asset(name: &str) -> u64 {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join("gallery").join("assets").join(name);
    oxent::image_source(&path.to_string_lossy())
}

pub fn wallpaper() -> u64 {
    if Path::new(WALLPAPER).exists() { oxent::image_source(WALLPAPER) } else { asset("frame.png") }
}
