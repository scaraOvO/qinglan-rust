// A terminal kept alive across compositor restarts can inherit a stale display.
use std::{
    env, fs,
    os::unix::{
        fs::{FileTypeExt, MetadataExt},
        net::UnixStream,
    },
    path::{Path, PathBuf},
};
extern "C" {
    fn geteuid() -> u32;
}
fn local(path: &Path, uid: u32) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.uid() == uid && m.file_type().is_socket())
}
fn live(path: &Path, uid: u32) -> bool {
    local(path, uid) && UnixStream::connect(path).is_ok()
}
fn niri_display(name: &str) -> Option<&str> {
    let (display, pid) = name
        .strip_prefix("niri.")?
        .strip_suffix(".sock")?
        .rsplit_once('.')?;
    pid.parse::<u32>().ok()?;
    (display.starts_with("wayland-") && !display.contains('/')).then_some(display)
}
fn session_var(name: &str) -> String {
    env::var(name).unwrap_or_default()
}

pub fn prepare() -> bool {
    let uid = unsafe { geteuid() };
    let display = session_var("WAYLAND_DISPLAY");
    let niri = PathBuf::from(session_var("NIRI_SOCKET"));
    let session = session_var("XDG_SESSION_TYPE");
    let wayland =
        session == "wayland" || !display.is_empty() || env::var_os("WAYLAND_SOCKET").is_some();
    if env::var_os("SSH_CONNECTION").is_some() || env::var_os("WAYLAND_SOCKET").is_some() {
        return wayland;
    }
    let trusted = |p: &PathBuf| {
        p.is_absolute()
            && fs::symlink_metadata(p)
                .is_ok_and(|m| m.is_dir() && m.uid() == uid && m.mode() & 0o077 == 0)
    };
    let Some(dir) = [
        PathBuf::from(session_var("XDG_RUNTIME_DIR")),
        niri.parent().unwrap_or(Path::new("")).to_owned(),
        PathBuf::from(format!("/run/user/{uid}")),
    ]
    .into_iter()
    .find(trusted) else {
        return wayland;
    };
    env::set_var("XDG_RUNTIME_DIR", &dir);
    if !display.is_empty() && live(&dir.join(&display), uid) {
        return true;
    }
    let hint = niri
        .file_name()
        .and_then(|v| v.to_str())
        .and_then(niri_display);
    let desktop = session_var("XDG_CURRENT_DESKTOP").to_lowercase();
    let local_niri = hint.is_some() || desktop.split(':').any(|d| d == "niri");
    if !wayland && !local_niri && (session == "x11" || !session_var("DISPLAY").is_empty()) {
        return false;
    }
    // Use the compositor's matching IPC socket before scanning for a unique display.
    let preferred =
        hint.filter(|d| niri.parent() == Some(&dir) && live(&niri, uid) && live(&dir.join(d), uid));
    let selected = preferred.map(str::to_owned).or_else(|| {
        let mut names = fs::read_dir(&dir).ok()?.flatten().filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            name.strip_prefix("wayland-")?.parse::<u32>().ok()?;
            live(&entry.path(), uid).then_some(name)
        });
        let first = names.next()?;
        names.next().is_none().then_some(first)
    });
    if let Some(name) = selected {
        env::set_var("WAYLAND_DISPLAY", &name);
        eprintln!("已自动识别 Wayland 显示器 {name}");
        return true;
    }
    wayland || local_niri
}
pub fn report() {
    for key in [
        "XDG_SESSION_TYPE",
        "XDG_CURRENT_DESKTOP",
        "XDG_RUNTIME_DIR",
        "WAYLAND_DISPLAY",
        "DISPLAY",
        "NIRI_SOCKET",
        "GDK_BACKEND",
    ] {
        eprintln!("{key}={:?}", session_var(key));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_niri() {
        assert_eq!(niri_display("niri.wayland-1.5979.sock"), Some("wayland-1"));
        assert_eq!(niri_display("niri.wayland-1.invalid.sock"), None);
        assert_eq!(niri_display("niri.wayland-1/other.123.sock"), None);
    }
}
