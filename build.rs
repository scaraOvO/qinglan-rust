use std::{env, fs::File, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/words.gz");
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("words.txt");
    let status = Command::new("gzip")
        .args(["-dc", "assets/words.gz"])
        .stdout(File::create(path).unwrap())
        .status()
        .expect("需要 gzip");
    assert!(status.success(), "词典解压失败");
    for lib in [
        "gtk-layer-shell.so.0",
        "gtk-3.so.0",
        "gdk-3.so.0",
        "gdk_pixbuf-2.0.so.0",
        "glib-2.0.so.0",
        "gio-2.0.so.0",
        "gobject-2.0.so.0",
        "cairo.so.2",
        "pango-1.0.so.0",
        "pangocairo-1.0.so.0",
        "rsvg-2.so.2",
        "X11.so.6",
        "Xtst.so.6",
    ] {
        println!("cargo:rustc-link-arg=-l:lib{lib}");
    }
}
