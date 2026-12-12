#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Session {
    X11,
    Wayland,
    Windows,
    MacOS,
    Unknown,
}

pub fn session() -> Session {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return Session::Wayland;
        }
        if std::env::var_os("DISPLAY").is_some() {
            return Session::X11;
        }
    }
    #[cfg(target_os = "windows")]
    {
        return Session::Windows;
    }
    #[cfg(target_os = "macos")]
    {
        return Session::MacOS;
    }
    #[allow(unreachable_code)]
    Session::Unknown
}

pub fn capability_note() -> &'static str {
    match session() {
        Session::X11 => "X11 detected. Native click-through and global input hooks are pending.",
        Session::Wayland => "Wayland detected. Global input interception is compositor-restricted.",
        Session::Windows => {
            "Windows detected. Layered-window and global-hotkey integration is pending."
        }
        Session::MacOS => {
            "Rust preview on macOS; the existing Swift app remains the supported release."
        }
        Session::Unknown => "Unknown desktop session.",
    }
}
