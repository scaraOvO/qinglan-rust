// The compositor owns focus. Keyboard taps must never move it to the panel.
use crate::{input::Output, sys::*};
use std::{
    error::Error,
    fs::File,
    io::Write,
    os::fd::{AsFd, FromRawFd},
    time::Instant,
};
use wayland_client::{
    delegate_noop,
    protocol::{wl_registry, wl_seat::WlSeat},
    Connection, Dispatch, QueueHandle,
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1 as Manager,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1 as Virtual,
};

extern "C" {
    fn gtk_layer_is_supported() -> i32;
    fn gtk_layer_init_for_window(window: Ptr);
    fn gtk_layer_set_namespace(window: Ptr, name: Str);
    fn gtk_layer_set_layer(window: Ptr, layer: i32);
    fn gtk_layer_set_anchor(window: Ptr, edge: i32, anchored: i32);
    fn gtk_layer_set_keyboard_mode(window: Ptr, mode: i32);
    fn gtk_layer_set_exclusive_zone(window: Ptr, zone: i32);
}
pub unsafe fn attach(win: Ptr) -> Result<Keyboard, String> {
    if gtk_layer_is_supported() == 0 {
        return Err("当前 Wayland 桌面不支持 layer-shell，无法停靠屏幕键盘。".into());
    }
    let keyboard = Keyboard::connect().map_err(|e| e.to_string())?;
    gtk_layer_init_for_window(win);
    gtk_layer_set_namespace(win, c"qinglan".as_ptr());
    gtk_layer_set_layer(win, 3); // overlay; keep the panel's reserved space available
    for edge in 0..4 {
        gtk_layer_set_anchor(win, edge, 1);
    }
    gtk_layer_set_keyboard_mode(win, 0); // never take keyboard focus
    gtk_layer_set_exclusive_zone(win, 0);
    Ok(keyboard)
}

#[derive(Default)]
struct Globals {
    seat: Option<WlSeat>,
    manager: Option<Manager>,
}
impl Dispatch<wl_registry::WlRegistry, ()> for Globals {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        q: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name, interface, ..
        } = event
        {
            match interface.as_str() {
                "wl_seat" if state.seat.is_none() => {
                    state.seat = Some(registry.bind(name, 1, q, ()))
                }
                "zwp_virtual_keyboard_manager_v1" => {
                    state.manager = Some(registry.bind(name, 1, q, ()))
                }
                _ => {}
            }
        }
    }
}
delegate_noop!(Globals: ignore WlSeat);
delegate_noop!(Globals: ignore Manager);
delegate_noop!(Globals: ignore Virtual);

pub struct Keyboard {
    connection: Connection,
    device: Virtual,
    start: Instant,
}
extern "C" {
    fn memfd_create(name: Str, flags: u32) -> i32;
}
impl Keyboard {
    fn connect() -> Result<Self, Box<dyn Error>> {
        let connection = Connection::connect_to_env()?;
        let mut queue = connection.new_event_queue::<Globals>();
        let q = queue.handle();
        let _registry = connection.display().get_registry(&q, ());
        let mut state = Globals::default();
        queue.roundtrip(&mut state)?;
        let device = state
            .manager
            .as_ref()
            .ok_or("桌面缺少 virtual-keyboard-v1 支持")?
            .create_virtual_keyboard(state.seat.as_ref().ok_or("Wayland 缺少输入设备")?, &q, ());
        let keyboard = Self {
            connection,
            device,
            start: Instant::now(),
        };
        keyboard.map(&[])?;
        keyboard.device.modifiers(0, 0, 0, 0);
        queue.roundtrip(&mut state)?;
        Ok(keyboard)
    }
    // Retain ordinary evdev codes for navigation, shortcuts and ASCII.
    // A separate group of 12 unused function keys carries Unicode text.
    fn map(&self, chars: &[char]) -> Result<(), Box<dyn Error>> {
        let mut text = String::from(
            r#"xkb_keymap {
            xkb_keycodes { include "evdev+aliases(qwerty)" };
            xkb_types { include "complete" };
            xkb_compatibility { include "complete" };
            xkb_symbols { include "pc+us"
        "#,
        );
        for (i, ch) in chars.iter().enumerate() {
            text.push_str(&format!(
                "replace key <FK{}> {{ [ U{:04X} ] }};\n",
                13 + i,
                *ch as u32
            ));
        }
        text.push_str("}; };\0");
        let fd = unsafe { memfd_create(c"qinglan-xkb".as_ptr(), 1) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let mut file = unsafe { File::from_raw_fd(fd) };
        file.write_all(text.as_bytes())?;
        self.device.keymap(1, file.as_fd(), text.len() as u32);
        Ok(())
    }
    fn tap(&self, code: u32) {
        let t = self.start.elapsed().as_millis() as u32;
        self.device.key(t, code, 1);
        self.device.key(t, code, 0);
    }
    pub fn send(&mut self, out: Output) -> Result<(), Box<dyn Error>> {
        let code = match out {
            Output::Esc => 1,
            Output::Tab => 15,
            Output::Back => 14,
            Output::Enter => 28,
            Output::Left => 105,
            Output::Right => 106,
            Output::Up => 103,
            Output::Down => 108,
            Output::Delete => 111,
            Output::Text(t) => {
                if let Some(code) = ascii_code(&t) {
                    self.tap(code)
                } else {
                    for chunk in t.chars().collect::<Vec<_>>().chunks(12) {
                        self.map(chunk)?;
                        for i in 0..chunk.len() {
                            self.tap(183 + i as u32)
                        }
                    }
                }
                self.connection.flush()?;
                return Ok(());
            }
        };
        self.tap(code);
        self.connection.flush()?;
        Ok(())
    }
}
fn ascii_code(text: &str) -> Option<u32> {
    if text.len() != 1 {
        return None;
    }
    for (start, keys) in [
        (2, "1234567890"),
        (16, "qwertyuiop"),
        (30, "asdfghjkl"),
        (44, "zxcvbnm"),
        (57, " "),
    ] {
        if let Some(index) = keys.find(text) {
            return Some(start + index as u32);
        }
    }
    None
}
