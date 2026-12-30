mod desktop;
mod input;
mod paint;
mod session;
mod style;
mod sys;
mod tray;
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
    shown: bool,
    timer_active: bool,
    panel: [i32; 4],
    floating: Option<(i32, i32)>,
    art: Art,
    model: Input,
    buttons: Vec<(Rect, Key)>,
    press: Option<Press>,
    desktop: Option<Desktop>,
    virtual_keys: Option<wayland::Keyboard>,
    next_output: Instant,
}
impl App {
    fn schedule(&mut self) {
        if !self.timer_active {
            self.timer_active = true;
            unsafe {
                g_timeout_add(12, tick, nil());
            }
        }
    }
    fn visible(&mut self, show: bool) {
        self.press = None;
        self.shown = show;
        unsafe {
            if show {
                gtk_widget_show(self.win);
                self.refresh()
            } else {
                gtk_widget_hide(self.win)
            }
        }
    }
    fn scale(&self) -> (f64, f64) {
        if self.model.layer {
            return (self.panel[2] as f64 / 1200., self.panel[3] as f64 / 480.);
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
        unsafe {
            let [x, y, w, h] = self.panel;
            if self.model.layer && w > 0 {
                gtk_widget_queue_draw_area(self.win, x, y, w, h)
            } else {
                gtk_widget_queue_draw(self.win)
            }
        }
    }
    // Wayland reports surface-local coordinates. Keep one stable coordinate system
    // while moving, and let the compositor forward every outside event to other apps.
    fn place(&mut self, pos: Option<(i32, i32)>) {
        unsafe {
            let sw = gtk_widget_get_allocated_width(self.win);
            let sh = gtk_widget_get_allocated_height(self.win);
            let (w, h) = panel_size(sw, sh);
            let old_w = self.panel[2];
            let default = ((sw - w) / 2, sh - h);
            let (x, y) = pos.unwrap_or_else(|| *self.floating.get_or_insert(default));
            let rect = if self.model.style.wide {
                [0, sh - h, sw, h]
            } else {
                let xy = (x.clamp(0, sw - w), y.clamp(0, sh - h));
                self.floating = Some(xy);
                [xy.0, xy.1, w, h]
            };
            if self.panel == rect && pos.is_none() {
                return;
            }
            if old_w != 0 {
                self.refresh()
            }
            self.panel = rect;
            let [x, y, w, h] = rect;
            let bounds = if self.model.style.wide {
                rect
            } else {
                [
                    x + w * 22 / 1200,
                    y + h * 5 / 480,
                    w * 1156 / 1200,
                    h * 454 / 480,
                ]
            };
            let region = cairo_region_create_rectangle(&bounds);
            gtk_widget_input_shape_combine_region(self.win, region);
            cairo_region_destroy(region);
            self.refresh()
        }
    }
    fn run(&mut self, k: Key) {
        if self.model.desktop && k == Key::Hide {
            self.visible(false);
            return;
        }
        self.model.run(k);
        if !self.model.queue.is_empty() {
            self.schedule()
        }
        if k == Key::Width {
            if self.model.layer {
                self.place(Some(self.floating.unwrap_or_default()))
            } else {
                unsafe {
                    let screen = gdk_screen_get_default();
                    let (sw, sh) = (gdk_screen_get_width(screen), gdk_screen_get_height(screen));
                    let (w, h) = panel_size(sw, sh);
                    if self.model.style.wide {
                        let (mut x, mut y) = (0, 0);
                        gtk_window_get_position(self.win, &mut x, &mut y);
                        self.floating = Some((x, y));
                        gtk_window_resize(self.win, sw, h);
                        gtk_window_move(self.win, 0, sh - h);
                    } else {
                        let (x, y) = self.floating.unwrap_or(((sw - w) / 2, sh - h));
                        gtk_window_resize(self.win, w, h);
                        gtk_window_move(self.win, x.clamp(0, sw - w), y.clamp(0, sh - h));
                    }
                }
            }
        }
        if matches!(k, Key::Width | Key::Color(_) | Key::Channel(_)) {
            if let Err(err) = self.model.style.save() {
                eprintln!("保存外观失败：{err}")
            }
        }
        self.refresh()
    }
    fn point(&mut self, kind: i32, x: f64, y: f64, rx: f64, ry: f64) {
        let (sx, sy) = self.scale();
        let (px, py) = (x, y);
        let (x, y) = (x - self.panel[0] as f64, y - self.panel[1] as f64);
        let (x, y) = (x / sx, y / sy + if self.model.desktop { 280. } else { 0. });
        match kind {
            4 => {
                if let Some(&(_, key)) = self.buttons.iter().rev().find(|(r, _)| r.hit(x, y)) {
                    let (mut a, mut b) = (0, 0);
                    if key == Key::Drag && !self.model.layer {
                        unsafe { gtk_window_get_position(self.win, &mut a, &mut b) }
                    }
                    if let Key::Channel(shift) = key {
                        ui::adjust(&mut self.model.style.rgb, shift, x)
                    }
                    self.schedule();
                    self.press = Some(Press {
                        key,
                        x,
                        y,
                        offset: if self.model.layer {
                            (x * sx, (y - 280.) * sy)
                        } else {
                            (rx - a as f64, ry - b as f64)
                        },
                        consumed: false,
                        repeat: Instant::now() + Duration::from_millis(440),
                    });
                    self.refresh()
                }
            }
            3 => {
                if let Some(p) = &mut self.press {
                    match p.key {
                        Key::Channel(shift) => {
                            ui::adjust(&mut self.model.style.rgb, shift, x);
                            self.refresh()
                        }
                        Key::Drag if self.model.layer => {
                            let (dx, dy) = p.offset;
                            self.place(Some(((px - dx).round() as i32, (py - dy).round() as i32)));
                        }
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
                        Key::Char(c)
                            if !p.consumed
                                && p.y - y > 30.
                                && (x - p.x).abs() < 42.
                                && ui::shortcut(c).is_some() =>
                        {
                            p.consumed = true;
                            self.run(Key::Char(ui::shortcut(c).unwrap()))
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
                    k
                    @ (Key::Back | Key::Left | Key::Right | Key::Up | Key::Down | Key::Delete) => {
                        p.repeat = now + Duration::from_millis(69);
                        p.consumed = true;
                        self.run(k)
                    }
                    Key::Char(c) if !p.consumed => {
                        if let Some(symbol) = ui::shortcut(c) {
                            p.consumed = true;
                            self.run(Key::Char(symbol))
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
        if a.model.layer {
            a.place(None);
            unsafe {
                cairo_set_operator(c, 0);
                cairo_paint(c);
                cairo_set_operator(c, 2);
                cairo_translate(c, a.panel[0] as f64, a.panel[1] as f64);
            }
        }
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
    let mut keep = true;
    with_app(|a| {
        a.tick();
        keep = a.press.is_some() || !a.model.queue.is_empty();
        a.timer_active = keep;
    });
    keep as i32
}
fn panel_size(sw: i32, sh: i32) -> (i32, i32) {
    let w = 1100
        .min(sw.min((sw * 83 / 100).max(780)))
        .min(sh * 3 / 2)
        .max(1);
    (w, (w * 2 / 5).min(sh * 42 / 100).max(1))
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version") {
        println!(
            "qinglan {} {}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::ARCH
        );
        return;
    }
    if args.iter().any(|a| {
        !matches!(
            a.as_str(),
            "--diagnose"
                | "--desktop"
                | "--demo"
                | "--dark"
                | "--show"
                | "--toggle"
                | "--hide"
                | "--quit"
        )
    }) {
        println!("qinglan 0.6.1 [--show|--toggle|--hide|--quit] [--dark] [--demo] [--diagnose]\n默认仅驻留托盘，点击键盘图标显示或隐藏。");
        return;
    }
    let dock = !args.iter().any(|a| a == "--demo");
    let flag = |name: &str| args.iter().any(|s| s == name);
    let shown = !dock || flag("--show") || flag("--toggle") || flag("--desktop");
    let diagnose = flag("--diagnose");
    if diagnose {
        eprintln!("启动环境");
        session::report();
    }
    let layer = dock && session::prepare();
    if dock {
        std::env::set_var("GDK_BACKEND", if layer { "wayland" } else { "x11" });
    }
    if dock && !diagnose {
        let command = if flag("--quit") {
            c"Quit"
        } else if flag("--hide") {
            c"Hide"
        } else if flag("--show") || flag("--desktop") {
            c"Show"
        } else {
            c"Toggle"
        };
        match tray::start(command) {
            Ok(false) => return,
            Err(msg) if !shown => {
                eprintln!("{msg} 无托盘时请用 qinglan --show");
                std::process::exit(1)
            }
            Err(msg) => eprintln!("{msg}"),
            Ok(true) => {}
        }
    }
    unsafe {
        if gtk_init_check(nil(), nil()) == 0 {
            eprintln!("无法连接图形桌面。请在当前图形会话内启动，检查以下环境变量。");
            session::report();
            if layer {
                eprintln!("Niri 用户可尝试 niri msg action spawn -- ~/.local/bin/qinglan --show");
            }
            std::process::exit(1)
        }
        if diagnose {
            session::report();
            eprintln!("GTK 图形连接成功");
            if layer {
                if let Err(msg) = wayland::attach(gtk_window_new(0)) {
                    eprintln!("{msg}");
                    std::process::exit(1)
                }
                eprintln!("Wayland 悬浮层和虚拟键盘可用");
            }
            return;
        }
        let desktop = if dock && !layer {
            Some(Desktop::open().expect("无法连接 X11"))
        } else {
            None
        };
        let mut model = Input::new(dock);
        model.layer = layer;
        if dock {
            model.style = style::Style::load()
        }
        model.night = args.iter().any(|a| a == "--dark");
        let win = gtk_window_new(0);
        let screen = gdk_screen_get_default();
        let (sw, sh) = (gdk_screen_get_width(screen), gdk_screen_get_height(screen));
        tray::set_icon(win);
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
            if !layer {
                let (w, h) = panel_size(sw, sh);
                let w = if model.style.wide { sw } else { w };
                gtk_window_set_default_size(win, w, h);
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
                shown,
                timer_active: false,
                panel: [0; 4],
                floating: None,
                model,
                desktop,
                virtual_keys,
                art: Art::new(),
                buttons: vec![],
                press: None,
                next_output: Instant::now(),
            })
        });

        if shown {
            gtk_widget_show(win)
        }
        gtk_main();
        APP.with(|slot| slot.take());
    }
}
