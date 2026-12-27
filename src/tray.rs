// StatusNotifierItem on the GTK main context. Keep the registration alive
// even when the panel is restarted. The well-known name also gates instances.
use crate::sys::{Ptr, Str};
use std::ffi::CStr;
use std::ptr::null_mut as nil;

const NAME: &CStr = c"org.qinglan.Keyboard";
const PATH: &CStr = c"/StatusNotifierItem";
const IFACE: &CStr = c"org.kde.StatusNotifierItem";
const WATCHER: &CStr = c"org.kde.StatusNotifierWatcher";
const XML:&CStr=c"<node><interface name='org.kde.StatusNotifierItem'>
<method name='Activate'><arg type='i' direction='in'/><arg type='i' direction='in'/></method>
<method name='SecondaryActivate'><arg type='i' direction='in'/><arg type='i' direction='in'/></method>
<method name='ContextMenu'><arg type='i' direction='in'/><arg type='i' direction='in'/></method>
<method name='Scroll'><arg type='i' direction='in'/><arg type='s' direction='in'/></method>
<method name='Show'/><method name='Hide'/><method name='Toggle'/><method name='Quit'/>
<property name='Category' type='s' access='read'/>
<property name='Id' type='s' access='read'/>
<property name='Title' type='s' access='read'/>
<property name='Status' type='s' access='read'/>
<property name='WindowId' type='u' access='read'/>
<property name='IconPixmap' type='a(iiay)' access='read'/>
<property name='IconName' type='s' access='read'/>
<property name='ItemIsMenu' type='b' access='read'/>
<property name='ToolTip' type='(sa(iiay)ss)' access='read'/>
</interface></node>";

#[repr(C)]
struct VTable {
    method: extern "C" fn(Ptr, Str, Str, Str, Str, Ptr, Ptr, Ptr),
    get: extern "C" fn(Ptr, Str, Str, Str, Str, Ptr, Ptr) -> Ptr,
    unused: [usize; 9],
}
static TABLE: VTable = VTable {
    method,
    get,
    unused: [0; 9],
};
extern "C" {
    fn g_variant_new_fixed_array(ty: Str, ptr: *const u8, count: usize, size: usize) -> Ptr;
    fn g_variant_new_array(ty: Ptr, children: *const Ptr, n: usize) -> Ptr;
    fn rsvg_handle_get_pixbuf(handle: Ptr) -> Ptr;
    fn gdk_pixbuf_get_pixels(pixbuf: Ptr) -> *const u8;
    fn gdk_pixbuf_get_rowstride(pixbuf: Ptr) -> i32;
    fn gdk_pixbuf_get_width(pixbuf: Ptr) -> i32;
    fn gdk_pixbuf_get_height(pixbuf: Ptr) -> i32;
    fn gdk_pixbuf_get_n_channels(pixbuf: Ptr) -> i32;
    fn gtk_window_set_icon(win: Ptr, pixbuf: Ptr);
    fn g_bus_get_sync(kind: i32, cancel: Ptr, error: Ptr) -> Ptr;
    fn g_variant_new(format: Str, ...) -> Ptr;
    fn g_variant_get_child_value(v: Ptr, n: usize) -> Ptr;
    fn g_variant_get_uint32(v: Ptr) -> u32;
    fn g_variant_unref(v: Ptr);
    fn g_dbus_node_info_new_for_xml(s: Str, err: Ptr) -> Ptr;
    fn g_dbus_node_info_lookup_interface(info: Ptr, name: Str) -> Ptr;
    fn g_dbus_node_info_unref(info: Ptr);
    fn g_dbus_connection_register_object(
        conn: Ptr,
        path: Str,
        interface: Ptr,
        table: *const VTable,
        data: Ptr,
        free: Ptr,
        err: Ptr,
    ) -> u32;
    fn g_dbus_method_invocation_return_value(call: Ptr, value: Ptr);
    fn g_dbus_connection_call_sync(
        conn: Ptr,
        dest: Str,
        path: Str,
        iface: Str,
        method: Str,
        args: Ptr,
        ty: Ptr,
        flags: u32,
        timeout: i32,
        cancel: Ptr,
        error: Ptr,
    ) -> Ptr;
    fn g_dbus_connection_call(
        conn: Ptr,
        dest: Str,
        path: Str,
        iface: Str,
        method: Str,
        args: Ptr,
        ty: Ptr,
        flags: u32,
        timeout: i32,
        cancel: Ptr,
        callback: Ptr,
        data: Ptr,
    );
    fn g_bus_watch_name_on_connection(
        conn: Ptr,
        name: Str,
        flags: u32,
        appeared: extern "C" fn(Ptr, Str, Str, Ptr),
        vanished: Ptr,
        data: Ptr,
        destroy: Ptr,
    ) -> u32;
}
unsafe fn pixbuf() -> Ptr {
    let svg = include_bytes!("../assets/qinglan.svg");
    let handle = crate::sys::rsvg_handle_new_from_data(svg.as_ptr(), svg.len(), nil());
    let pix = rsvg_handle_get_pixbuf(handle);
    crate::sys::g_object_unref(handle);
    pix
}
pub unsafe fn set_icon(win: Ptr) {
    let pix = pixbuf();
    gtk_window_set_icon(win, pix);
    crate::sys::g_object_unref(pix);
}
// SNI expects unpremultiplied ARGB in network byte order, even on ARM.
unsafe fn icon_pixmap() -> Ptr {
    let pix = pixbuf();
    let (w, h) = (gdk_pixbuf_get_width(pix), gdk_pixbuf_get_height(pix));
    let stride = gdk_pixbuf_get_rowstride(pix) as usize;
    let channels = gdk_pixbuf_get_n_channels(pix) as usize;
    let data = gdk_pixbuf_get_pixels(pix);
    let mut argb = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as usize {
        let row = std::slice::from_raw_parts(data.add(y * stride), w as usize * channels);
        for p in row.chunks_exact(channels) {
            argb.extend_from_slice(&[p.get(3).copied().unwrap_or(255), p[0], p[1], p[2]]);
        }
    }
    crate::sys::g_object_unref(pix);
    let bytes = g_variant_new_fixed_array(c"y".as_ptr(), argb.as_ptr(), argb.len(), 1);
    let item = g_variant_new(c"(ii@ay)".as_ptr(), w, h, bytes);
    g_variant_new_array(nil(), &item, 1)
}
extern "C" fn method(_: Ptr, _: Str, _: Str, _: Str, name: Str, _: Ptr, call: Ptr, _: Ptr) {
    unsafe {
        let method = CStr::from_ptr(name).to_bytes();
        g_dbus_method_invocation_return_value(call, nil());
        match method {
            b"Quit" => crate::sys::gtk_main_quit(),
            b"Show" => crate::with_app(|a| a.visible(true)),
            b"Hide" => crate::with_app(|a| a.visible(false)),
            b"Toggle" | b"Activate" | b"SecondaryActivate" | b"ContextMenu" => {
                crate::with_app(|a| a.visible(!a.shown))
            }
            _ => {}
        }
    }
}
extern "C" fn get(_: Ptr, _: Str, _: Str, _: Str, prop: Str, _: Ptr, _: Ptr) -> Ptr {
    unsafe {
        let s = match CStr::from_ptr(prop).to_bytes() {
            b"Category" => c"Hardware",
            b"Id" => c"qinglan",
            b"Title" => c"青岚屏幕键盘",
            b"Status" => c"Active",
            b"IconPixmap" => return icon_pixmap(),
            b"IconName" => c"qinglan-rust",
            b"WindowId" => return g_variant_new(c"u".as_ptr(), 0u32),
            b"ItemIsMenu" => return g_variant_new(c"b".as_ptr(), 0i32),
            b"ToolTip" => {
                return g_variant_new(
                    c"(sa(iiay)ss)".as_ptr(),
                    c"qinglan-rust".as_ptr(),
                    nil::<std::ffi::c_void>(),
                    c"青岚屏幕键盘".as_ptr(),
                    c"点击显示或隐藏".as_ptr(),
                )
            }
            _ => return nil(),
        };
        g_variant_new(c"s".as_ptr(), s.as_ptr())
    }
}
extern "C" fn register(conn: Ptr, _: Str, _: Str, _: Ptr) {
    unsafe {
        g_dbus_connection_call(
            conn,
            WATCHER.as_ptr(),
            c"/StatusNotifierWatcher".as_ptr(),
            WATCHER.as_ptr(),
            c"RegisterStatusNotifierItem".as_ptr(),
            g_variant_new(c"(s)".as_ptr(), NAME.as_ptr()),
            nil(),
            0,
            3000,
            nil(),
            nil(),
            nil(),
        );
    }
}
// Return false after forwarding a command to an existing instance.
pub fn start(command: &CStr) -> Result<bool, &'static str> {
    unsafe {
        let conn = g_bus_get_sync(2, nil(), nil());
        if conn.is_null() {
            return Err("无法连接 D-Bus 会话，请在桌面会话中运行。");
        }
        let dbus = c"org.freedesktop.DBus".as_ptr();
        let reply = g_dbus_connection_call_sync(
            conn,
            dbus,
            c"/org/freedesktop/DBus".as_ptr(),
            dbus,
            c"RequestName".as_ptr(),
            g_variant_new(c"(su)".as_ptr(), NAME.as_ptr(), 4u32),
            nil(),
            0,
            3000,
            nil(),
            nil(),
        );
        if reply.is_null() {
            return Err("无法注册青岚 D-Bus 名称");
        }
        let id = g_variant_get_child_value(reply, 0);
        let first = g_variant_get_uint32(id) == 1;
        g_variant_unref(id);
        g_variant_unref(reply);
        if !first {
            let result = g_dbus_connection_call_sync(
                conn,
                NAME.as_ptr(),
                PATH.as_ptr(),
                IFACE.as_ptr(),
                command.as_ptr(),
                nil(),
                nil(),
                0,
                3000,
                nil(),
                nil(),
            );
            if result.is_null() {
                return Err("已运行的青岚没有响应");
            }
            g_variant_unref(result);
            return Ok(false);
        }
        if command == c"Quit" || command == c"Hide" {
            return Ok(false);
        }
        let info = g_dbus_node_info_new_for_xml(XML.as_ptr(), nil());
        if info.is_null() {
            return Err("无法初始化托盘接口");
        }
        let iface = g_dbus_node_info_lookup_interface(info, IFACE.as_ptr());
        let registered = g_dbus_connection_register_object(
            conn,
            PATH.as_ptr(),
            iface,
            &TABLE,
            nil(),
            nil(),
            nil(),
        );
        g_dbus_node_info_unref(info);
        if registered == 0 {
            return Err("无法注册托盘图标");
        }
        g_bus_watch_name_on_connection(conn, WATCHER.as_ptr(), 0, register, nil(), nil(), nil());
        Ok(true)
    }
}
