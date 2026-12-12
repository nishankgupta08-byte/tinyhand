#[allow(dead_code)]
pub fn x11_available() -> bool {
    std::env::var_os("DISPLAY").is_some()
}
