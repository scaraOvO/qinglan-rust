use crate::{input::Output, sys::*};
use std::ptr::null;
pub struct Desktop(Ptr);
impl Desktop {
    pub fn open() -> Option<Self> {
        let d = unsafe { XOpenDisplay(null()) };
        (!d.is_null()).then_some(Self(d))
    }
    fn key(&self, sym: u64, down: bool) {
        unsafe {
            let code = XKeysymToKeycode(self.0, sym as _);
            if code != 0 {
                XTestFakeKeyEvent(self.0, code.into(), down as i32, 0);
            }
        }
    }
    // GTK serves the paste asynchronously. Leave time for the recipient to request it.
    pub fn send(&self, out: Output) -> u64 {
        let mut delay = 5;
        let (modifier, key) = match out {
            Output::Tab => (0, 0xff09),
            Output::Esc => (0, 0xff1b),
            Output::Delete => (0, 0xffff),
            Output::Up => (0, 0xff52),
            Output::Down => (0, 0xff54),
            Output::Back => (0, 0xff08),
            Output::Left => (0, 0xff51),
            Output::Right => (0, 0xff53),
            Output::Enter => (0, 0xff0d),
            Output::Text(t) if t.len() == 1 && t.is_ascii() => {
                let ch = t.as_bytes()[0];
                // US layout. XKeysymToKeycode alone does not press Shift.
                let shifted = br#"~!@#$%^&*()_+{}|:"<>?"#;
                let base = br#"`1234567890-=[]\;',./"#;
                if let Some(index) = shifted.iter().position(|c| *c == ch) {
                    (0xffe1, base[index] as u64)
                } else {
                    (
                        if ch.is_ascii_uppercase() { 0xffe1 } else { 0 },
                        ch.to_ascii_lowercase() as u64,
                    )
                }
            }
            Output::Text(t) => {
                unsafe {
                    let clipboard =
                        gtk_clipboard_get(gdk_atom_intern_static_string(c"CLIPBOARD".as_ptr()));
                    gtk_clipboard_set_text(clipboard, t.as_ptr().cast(), t.len() as i32);
                }
                delay = 100;
                (0xffe3, b'v' as u64)
            }
        };
        if modifier != 0 {
            self.key(modifier, true)
        }
        self.key(key, true);
        self.key(key, false);
        if modifier != 0 {
            self.key(modifier, false)
        }
        unsafe {
            XFlush(self.0);
        }
        delay
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        unsafe {
            XCloseDisplay(self.0);
        }
    }
}
