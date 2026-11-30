use oxent::Backdrop;
use std::path::PathBuf;

pub const DEFAULT: i32 = 1;

fn path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty()).map(|d| PathBuf::from(d).join("fluxent-gallery.ini"))
}

pub fn load() -> i32 {
    let Some(text) = path().and_then(|p| std::fs::read_to_string(p).ok()) else { return DEFAULT };
    let Some(digits) = text.strip_prefix("backdrop=") else { return DEFAULT };
    match digits.trim().parse::<i32>() {
        Ok(v) if (0..=3).contains(&v) => v,
        _ => DEFAULT,
    }
}

pub fn from_index(index: i32) -> Backdrop {
    match index {
        0 => Backdrop::None,
        2 => Backdrop::MicaAlt,
        3 => Backdrop::Acrylic,
        _ => Backdrop::Mica,
    }
}

pub fn apply(index: i32) {
    oxent::set_backdrop(from_index(index));
    if let Some(p) = path() {
        let _ = std::fs::write(p, format!("backdrop={index}\n"));
    }
}
