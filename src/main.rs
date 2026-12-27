mod desktop;
mod input;
mod paint;
mod sys;
mod ui;
mod wayland;
use crate::{
    desktop::Desktop,
    input::{Input, Key},
    paint::{Art, Canvas, Rect},
    sys::*,
    ui::Ui,
};
use std::{
    cell::RefCell,
    ptr::null_mut as nil,
    time::{Duration, Instant},
};

struct Press {
    key: Key,
    x: f64,
    y: f64,
    offset: (f64, f64),
    consumed: bool,
    repeat: Instant,
}
struct App {
    win: Ptr,
    art: Art,
    model: Input,
    buttons: Vec<(Rect, Key)>,
    press: Option<Press>,
    desktop: Option<Desktop>,
    virtual_keys: Option<wayland::Keyboard>,
    next_output: Instant,
}
impl App {
    fn scale(&self) -> (f64, f64) {
        if self.model.hidden && self.model.desktop {
            return (1., 1.);
        }
        unsafe {
            (
                gtk_widget_get_allocated_width(self.win) as f64 / 1200.,
                gtk_widget_get_allocated_height(self.win) as f64
                    / if self.model.desktop { 480. } else { 760. },
            )
        }
    }
    fn refresh(&self) {
        unsafe { gtk_widget_queue_draw(self.win) }
    }
    fn run(&mut self, k: Key) {
        self.model.run(k);
        if k == Key::Hide && self.model.layer {
            unsafe {
                let (w, h) = if self.model.hidden {
                    (104, 52)
                } else {
                    panel_size(gdk_screen_get_default())
                };
                gtk_widget_set_size_request(self.win, w, h);
                gtk_window_resize(self.win, w, h);
            }
        }
        if k == Key::Close {
            unsafe { gtk_main_quit() }
        }
        self.refresh()
    }
    fn point(&mut self, kind: i32, x: f64, y: f64, rx: f64, ry: f64) {
        let (sx, sy) = self.scale();
        let (x, y) = (x / sx, y / sy + if self.model.desktop { 280. } else { 0. });
        match kind {
            4 => {
                if let Some(&(_, key)) = self.buttons.iter().rev().find(|(r, _)| r.hit(x, y)) {
                    let (mut a, mut b) = (0, 0);
                    if key == Key::Drag {
                        unsafe { gtk_window_get_position(self.win, &mut a, &mut b) }
                    }
                    self.press = Some(Press {
                        key,
                        x,
                        y,
                        offset: (rx - a as f64, ry - b as f64),
                        consumed: false,
                        repeat: Instant::now() + Duration::from_millis(440),
                    });
                    self.refresh()
                }
            }
            3 => {
                if let Some(p) = &mut self.press {
                    match p.key {
                        Key::Drag => unsafe {
                            let screen = gdk_screen_get_default();
                            let w = gdk_screen_get_width(screen)
                                - gtk_widget_get_allocated_width(self.win);
                            let h = gdk_screen_get_height(screen)
                                - gtk_widget_get_allocated_height(self.win);
                            gtk_window_move(
                                self.win,
                                ((rx - p.offset.0) as i32).clamp(0, w.max(0)),
                                ((ry - p.offset.1) as i32).clamp(0, h.max(0)),
                            )
                        },
                        Key::Space if (x - p.x).abs() > 25. => {
                            let k = if x > p.x { Key::Right } else { Key::Left };
                            p.x = x;
                            p.consumed = true;
                            self.run(k)
                        }
                        _ if (x - p.x).abs() + (y - p.y).abs() > 65. => {
                            self.press = None;
                            self.refresh()
                        }
                        _ => {}
                    }
                }
            }
            7 => {
                if let Some(p) = self.press.take() {
                    if !p.consumed {
                        self.run(p.key)
                    } else {
                        self.refresh()
                    }
                }
            }
            _ => {}
        }
    }
    fn tick(&mut self) {
        let now = Instant::now();
        if let Some(p) = &mut self.press {
            if now >= p.repeat {
                match p.key {
                    Key::Back => {
                        p.repeat = now + Duration::from_millis(69);
                        p.consumed = true;
                        self.run(Key::Back)
                    }
                    Key::Char(c) if !p.consumed => {
                        if let Some(j) = ui::LETTERS[0].find(c.to_ascii_lowercase()) {
                            p.consumed = true;
                            self.run(Key::Char(b"1234567890"[j] as char))
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(vk) = &mut self.virtual_keys {
            while let Some(out) = self.model.queue.pop_front() {
                if let Err(e) = vk.send(out) {
                    eprintln!("Wayland 输入失败：{e}");
                    break;
                }
            }
        }
        if let Some(d) = &self.desktop {
            if now >= self.next_output {
                if let Some(out) = self.model.queue.pop_front() {
                    self.next_output = now + Duration::from_millis(d.send(out));
                }
            }
        }
    }
}
// The GTK main loop owns all UI state. Avoid re-entering a mutable borrow from GTK signals.
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
fn with_app(f: impl FnOnce(&mut App)) {
    APP.with(|slot| {
        if let Ok(mut a) = slot.try_borrow_mut() {
            if let Some(app) = a.as_mut() {
                f(app)
            }
        }
    })
}
extern "C" fn draw(_: Ptr, c: Ptr, _: Ptr) -> i32 {
    with_app(|a| {
        let scale = a.scale();
        let canvas = unsafe { Canvas::new(c, &mut a.art, scale, a.model.desktop, a.model.night) };
        Ui {
            c: canvas,
            state: &a.model,
            buttons: &mut a.buttons,
            pressed: a.press.as_ref().map(|p| p.key),
        }
        .draw()
    });
    1
}
extern "C" fn pointer(_: Ptr, e: Ptr, _: Ptr) -> i32 {
    let (mut x, mut y, mut rx, mut ry) = (0., 0., 0., 0.);
    unsafe {
        gdk_event_get_coords(e, &mut x, &mut y);
        gdk_event_get_root_coords(e, &mut rx, &mut ry);
        let kind = gdk_event_get_event_type(e);
        with_app(|a| a.point(kind, x, y, rx, ry));
    }
    1
}
extern "C" fn keyboard(_: Ptr, e: Ptr, _: Ptr) -> i32 {
    let mut sym = 0;
    unsafe {
        gdk_event_get_keyval(e, &mut sym);
    }
    with_app(|a| {
        let key = match sym {
            0xff1b if a.model.form.is_empty() => {
                unsafe { gtk_main_quit() }
                return;
            }
            0xff1b => Key::Cancel,
            0xff08 => Key::Back,
            0xff0d | 0xff8d => Key::Enter,
            0xff51 => Key::Left,
            0xff53 => Key::Right,
            32 => Key::Space,
            _ => match char::from_u32(unsafe { gdk_keyval_to_unicode(sym) }) {
                Some(ch) if !ch.is_control() => Key::Char(ch),
                _ => return,
            },
        };
        a.run(key);
    });
    1
}
extern "C" fn quit(_: Ptr, _: Ptr) {
    unsafe { gtk_main_quit() }
}
extern "C" fn tick(_: Ptr) -> i32 {
    with_app(App::tick);
    1
}
unsafe fn panel_size(screen: Ptr) -> (i32, i32) {
    let (sw, sh) = (gdk_screen_get_width(screen), gdk_screen_get_height(screen));
    let w = 1200.min(sw).min(sh * 3 / 2);
    (w, (w * 2 / 5).min(sh * 42 / 100))
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args
        .iter()
        .any(|a| !matches!(a.as_str(), "--desktop" | "--demo" | "--dark"))
    {
        println!("qinglan [--dark] [--demo]\n默认打开屏幕键盘，--demo 仅供试打。");
        return;
    }
    let dock = !args.iter().any(|a| a == "--demo");
    let layer = dock
        && (std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland")
            || std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()));
    if dock {
        std::env::set_var("GDK_BACKEND", if layer { "wayland" } else { "x11" });
    }
    unsafe {
        if gtk_init_check(nil(), nil()) == 0 {
            eprintln!("无法连接图形桌面");
            std::process::exit(1)
        }
        let desktop = if dock && !layer {
            Some(Desktop::open().expect("无法连接 X11"))
        } else {
            None
        };
        let mut model = Input::new(dock);
        model.layer = layer;
        model.night = args.iter().any(|a| a == "--dark");
        let win = gtk_window_new(0);
        let screen = gdk_screen_get_default();
        let (sw, sh) = (gdk_screen_get_width(screen), gdk_screen_get_height(screen));
        gtk_window_set_title(win, c"青岚 · 触屏输入法".as_ptr());
        gtk_widget_set_app_paintable(win, 1);
        let mut virtual_keys = None;
        if dock {
            if layer {
                virtual_keys = Some(wayland::attach(win).unwrap_or_else(|err| {
                    eprintln!("{err}");
                    let _ = std::process::Command::new("notify-send")
                        .args(["青岚屏幕键盘", &err])
                        .status();
                    std::process::exit(1);
                }));
            }
            let visual = gdk_screen_get_rgba_visual(screen);
            if !visual.is_null() {
                gtk_widget_set_visual(win, visual)
            }
            gtk_window_set_accept_focus(win, 0);
            gtk_window_set_focus_on_map(win, 0);
            gtk_window_set_keep_above(win, 1);
            gtk_window_set_decorated(win, 0);
            gtk_window_set_skip_taskbar_hint(win, 1);
            let (w, h) = panel_size(screen);
            gtk_window_set_default_size(win, w, h);
            if layer {
                gtk_widget_set_size_request(win, w, h)
            } else {
                gtk_window_move(win, (sw - w) / 2, sh - h)
            }
        } else {
            let w = 1200.min(sw).min((sh - 50) * 30 / 19);
            gtk_window_set_default_size(win, w, w * 19 / 30);
            gtk_widget_set_size_request(win, 680, 431)
        }
        gtk_widget_add_events(win, (1 << 2) | (1 << 8) | (1 << 9));
        for (name, cb) in [
            (c"draw", draw as Ptr),
            (c"destroy", quit as Ptr),
            (c"button-press-event", pointer as Ptr),
            (c"button-release-event", pointer as Ptr),
            (c"motion-notify-event", pointer as Ptr),
            (c"key-press-event", keyboard as Ptr),
        ] {
            g_signal_connect_data(win, name.as_ptr(), cb, nil(), nil(), 0);
        }
        APP.with(|slot| {
            *slot.borrow_mut() = Some(App {
                win,
                model,
                desktop,
                virtual_keys,
                art: Art::new(),
                buttons: vec![],
                press: None,
                next_output: Instant::now(),
            })
        });
        g_timeout_add(12, tick, nil());
        gtk_widget_show(win);
        gtk_main();
        APP.with(|slot| slot.take());
    }
}
