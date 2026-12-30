// Minimal GTK 3, Pango, Cairo and X11 ABI used by the single GTK main thread.
use std::ffi::{c_char, c_void};
pub type Ptr = *mut c_void;
pub type Str = *const c_char;
extern "C" {
    pub fn gtk_init_check(argc: Ptr, argv: Ptr) -> i32;
    pub fn gtk_main();
    pub fn gtk_main_quit();
    pub fn gtk_window_new(t: i32) -> Ptr;
    pub fn gtk_window_set_title(w: Ptr, s: Str);
    pub fn gtk_window_set_default_size(w: Ptr, x: i32, y: i32);
    pub fn gtk_window_set_accept_focus(w: Ptr, b: i32);
    pub fn gtk_window_set_focus_on_map(w: Ptr, b: i32);
    pub fn gtk_window_set_keep_above(w: Ptr, b: i32);
    pub fn gtk_window_set_skip_taskbar_hint(w: Ptr, b: i32);
    pub fn gtk_window_set_decorated(w: Ptr, b: i32);
    pub fn gtk_widget_hide(w: Ptr);
    pub fn gtk_widget_input_shape_combine_region(w: Ptr, region: Ptr);
    pub fn cairo_region_create_rectangle(rect: *const [i32; 4]) -> Ptr;
    pub fn cairo_region_destroy(region: Ptr);
    pub fn gtk_widget_queue_draw_area(w: Ptr, x: i32, y: i32, width: i32, height: i32);
    pub fn gtk_window_resize(w: Ptr, width: i32, height: i32);
    pub fn gtk_window_move(w: Ptr, x: i32, y: i32);
    pub fn gtk_window_get_position(w: Ptr, x: *mut i32, y: *mut i32);
    pub fn gtk_widget_set_visual(w: Ptr, v: Ptr);
    pub fn gtk_widget_set_app_paintable(w: Ptr, b: i32);
    pub fn gtk_widget_set_size_request(w: Ptr, x: i32, y: i32);
    pub fn gtk_widget_get_allocated_width(w: Ptr) -> i32;
    pub fn gtk_widget_get_allocated_height(w: Ptr) -> i32;
    pub fn gtk_widget_add_events(w: Ptr, mask: i32);
    pub fn gtk_widget_queue_draw(w: Ptr);
    pub fn gtk_widget_show(w: Ptr);
    pub fn g_signal_connect_data(
        w: Ptr,
        name: Str,
        cb: Ptr,
        data: Ptr,
        destroy: Ptr,
        flags: i32,
    ) -> std::ffi::c_ulong;
    pub fn g_timeout_add(ms: u32, cb: extern "C" fn(Ptr) -> i32, data: Ptr) -> u32;
    pub fn gdk_screen_get_default() -> Ptr;
    pub fn gdk_screen_get_rgba_visual(s: Ptr) -> Ptr;
    pub fn gdk_screen_get_width(s: Ptr) -> i32;
    pub fn gdk_screen_get_height(s: Ptr) -> i32;
    pub fn gdk_event_get_coords(e: Ptr, x: *mut f64, y: *mut f64) -> i32;
    pub fn gdk_event_get_root_coords(e: Ptr, x: *mut f64, y: *mut f64) -> i32;
    pub fn gdk_event_get_event_type(e: Ptr) -> i32;
    pub fn gdk_event_get_keyval(e: Ptr, v: *mut u32) -> i32;
    pub fn gdk_keyval_to_unicode(v: u32) -> u32;
    pub fn gdk_atom_intern_static_string(s: Str) -> Ptr;
    pub fn gtk_clipboard_get(atom: Ptr) -> Ptr;
    pub fn gtk_clipboard_set_text(c: Ptr, s: Str, len: i32);
    pub fn XOpenDisplay(s: Str) -> Ptr;
    pub fn XKeysymToKeycode(d: Ptr, s: std::ffi::c_ulong) -> u8;
    pub fn XTestFakeKeyEvent(d: Ptr, k: u32, b: i32, t: std::ffi::c_ulong) -> i32;
    pub fn XFlush(d: Ptr) -> i32;
    pub fn XCloseDisplay(d: Ptr) -> i32;
    pub fn g_object_unref(o: Ptr);
    pub fn cairo_save(c: Ptr);
    pub fn cairo_restore(c: Ptr);
    pub fn cairo_set_operator(c: Ptr, op: i32);
    pub fn cairo_translate(c: Ptr, x: f64, y: f64);
    pub fn cairo_scale(c: Ptr, x: f64, y: f64);
    pub fn cairo_set_source_rgba(c: Ptr, r: f64, g: f64, b: f64, a: f64);
    pub fn cairo_rectangle(c: Ptr, x: f64, y: f64, w: f64, h: f64);
    pub fn cairo_clip(c: Ptr);
    pub fn cairo_move_to(c: Ptr, x: f64, y: f64);
    pub fn cairo_new_path(c: Ptr);
    pub fn cairo_arc(c: Ptr, x: f64, y: f64, r: f64, a: f64, b: f64);
    pub fn cairo_fill(c: Ptr);
    pub fn cairo_paint(c: Ptr);
    pub fn cairo_set_source_surface(c: Ptr, s: Ptr, x: f64, y: f64);
    pub fn cairo_image_surface_create_from_png_stream(
        read: extern "C" fn(Ptr, *mut u8, u32) -> i32,
        data: Ptr,
    ) -> Ptr;
    pub fn cairo_surface_destroy(s: Ptr);
    pub fn pango_cairo_create_layout(c: Ptr) -> Ptr;
    pub fn pango_cairo_show_layout(c: Ptr, l: Ptr);
    pub fn pango_font_description_from_string(s: Str) -> Ptr;
    pub fn pango_font_description_set_absolute_size(f: Ptr, size: f64);
    pub fn pango_font_description_free(f: Ptr);
    pub fn pango_layout_set_font_description(l: Ptr, f: Ptr);
    pub fn pango_layout_set_text(l: Ptr, s: Str, len: i32);
    pub fn pango_layout_get_pixel_size(l: Ptr, w: *mut i32, h: *mut i32);
    pub fn rsvg_handle_new_from_data(data: *const u8, n: usize, err: Ptr) -> Ptr;
    pub fn rsvg_handle_render_cairo(handle: Ptr, c: Ptr) -> i32;
}
