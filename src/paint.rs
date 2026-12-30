use crate::sys::*;
use std::{collections::HashMap, f64::consts::FRAC_PI_2 as Q, ptr::null_mut};

#[derive(Clone, Copy)]
pub struct Rect(pub f64, pub f64, pub f64, pub f64);
impl Rect {
    pub fn shift(self, x: f64, y: f64) -> Self {
        Self(self.0 + x, self.1 + y, self.2, self.3)
    }
    pub fn hit(self, x: f64, y: f64) -> bool {
        x >= self.0 && y >= self.1 && x < self.0 + self.2 && y < self.1 + self.3
    }
}
extern "C" fn read_png(data: Ptr, p: *mut u8, size: u32) -> i32 {
    unsafe {
        let buf = &mut *data.cast::<&[u8]>();
        let n = size as usize;
        if n > buf.len() {
            return 10;
        }
        std::ptr::copy_nonoverlapping(buf.as_ptr(), p, n);
        *buf = &buf[n..];
        0
    }
}
pub struct Art {
    backgrounds: [Ptr; 2],
    icons: HashMap<(&'static str, u32), Ptr>,
}
impl Art {
    pub fn new() -> Self {
        let png = |mut s: &[u8]| unsafe {
            cairo_image_surface_create_from_png_stream(read_png, (&mut s as *mut &[u8]).cast())
        };
        Self {
            backgrounds: [
                png(include_bytes!("../assets/day.png")),
                png(include_bytes!("../assets/night.png")),
            ],
            icons: HashMap::new(),
        }
    }
}
impl Drop for Art {
    fn drop(&mut self) {
        unsafe {
            for b in self.backgrounds {
                cairo_surface_destroy(b)
            }
            for &i in self.icons.values() {
                g_object_unref(i)
            }
        }
    }
}
pub struct Canvas<'a> {
    c: Ptr,
    l: Ptr,
    aspect: f64,
    art: &'a mut Art,
}
impl Drop for Canvas<'_> {
    fn drop(&mut self) {
        unsafe {
            g_object_unref(self.l);
            cairo_restore(self.c)
        }
    }
}
impl<'a> Canvas<'a> {
    pub unsafe fn new(c: Ptr, art: &'a mut Art, scale: (f64, f64), dock: bool, dark: bool) -> Self {
        cairo_save(c);
        let l = pango_cairo_create_layout(c);
        cairo_scale(c, scale.0, scale.1);
        if dock {
            cairo_translate(c, 0., -280.);
            cairo_set_operator(c, 0);
            cairo_paint(c);
            cairo_set_operator(c, 2);
        } else {
            cairo_save(c);
            cairo_scale(c, 2. / 3., 2. / 3.);
            cairo_set_source_surface(c, art.backgrounds[dark as usize], 0., 0.);
            cairo_paint(c);
            cairo_restore(c);
        }
        Self {
            c,
            l,
            aspect: scale.1 / scale.0,
            art,
        }
    }
    fn color(&self, v: u32, a: f64) {
        unsafe {
            cairo_set_source_rgba(
                self.c,
                (v >> 16) as f64 / 255.,
                ((v >> 8) & 255) as f64 / 255.,
                (v & 255) as f64 / 255.,
                a,
            )
        }
    }
    pub fn clip(&self, Rect(x, y, w, h): Rect) {
        unsafe {
            cairo_save(self.c);
            cairo_rectangle(self.c, x, y, w, h);
            cairo_clip(self.c)
        }
    }
    pub fn restore(&self) {
        unsafe { cairo_restore(self.c) }
    }
    // Keep swatches and slider thumbs circular when the keyboard spans a wide display.
    pub fn dot(&self, x: f64, y: f64, r: f64, color: u32) {
        self.color(color, 1.);
        unsafe {
            cairo_save(self.c);
            cairo_translate(self.c, x, y);
            cairo_scale(self.c, self.aspect, 1.);
            cairo_new_path(self.c);
            cairo_arc(self.c, 0., 0., r, 0., 4. * Q);
            cairo_fill(self.c);
            cairo_restore(self.c);
        }
    }
    pub fn fill(&self, Rect(x, y, w, h): Rect, r: f64, color: u32, alpha: f64) {
        self.color(color, alpha);
        unsafe {
            cairo_new_path(self.c);
            for (i, (a, b)) in [
                (x + w - r, y + r),
                (x + w - r, y + h - r),
                (x + r, y + h - r),
                (x + r, y + r),
            ]
            .into_iter()
            .enumerate()
            {
                cairo_arc(self.c, a, b, r, (i as f64 - 1.) * Q, i as f64 * Q)
            }
            cairo_fill(self.c)
        }
    }
    pub fn icon(&mut self, Rect(x, y, w, h): Rect, name: &'static str, size: f64, color: u32) {
        let handle=*self.art.icons.entry((name,color)).or_insert_with(||{
        let path=include_str!("../assets/icons.txt").lines().filter_map(|l|l.split_once(' ')).find(|(n,_)|*n==name).unwrap().1;
        let svg=format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><path d="{path}" stroke="#{color:06x}" stroke-width="1.8" fill="none" stroke-linecap="round" stroke-linejoin="round"/></svg>"##);
        unsafe{rsvg_handle_new_from_data(svg.as_ptr(),svg.len(),null_mut())}
    });
        unsafe {
            cairo_save(self.c);
            cairo_translate(
                self.c,
                x + (w - size * self.aspect) / 2.,
                y + (h - size) / 2.,
            );
            cairo_scale(self.c, size * self.aspect / 24., size / 24.);
            rsvg_handle_render_cairo(handle, self.c);
            cairo_restore(self.c)
        }
    }
    fn layout(&self, text: &str, size: f64, bold: bool) -> (f64, f64) {
        unsafe {
            let fonts = if bold {
                c"Open Sans,Noto Sans CJK SC Semi-Bold"
            } else {
                c"Open Sans,Noto Sans CJK SC"
            };
            let font = pango_font_description_from_string(fonts.as_ptr());
            pango_font_description_set_absolute_size(font, size * 1024.);
            pango_layout_set_font_description(self.l, font);
            pango_font_description_free(font);
            pango_layout_set_text(self.l, text.as_ptr().cast(), text.len() as i32);
            let (mut w, mut h) = (0, 0);
            pango_layout_get_pixel_size(self.l, &mut w, &mut h);
            (w as f64, h as f64)
        }
    }
    pub fn width(&self, s: &str, size: f64, bold: bool) -> f64 {
        self.layout(s, size, bold).0 * self.aspect
    }
    pub fn text(&self, Rect(x, y, w, h): Rect, s: &str, size: f64, color: u32, bold: bool) {
        if s.is_empty() {
            return;
        }
        let (mut a, mut b) = self.layout(s, size, bold);
        let w = w / self.aspect;
        if a > w {
            (a, b) = self.layout(s, (size * w / a).max(13.), bold)
        }
        self.color(color, 1.);
        unsafe {
            cairo_save(self.c);
            cairo_scale(self.c, self.aspect, 1.);
            cairo_move_to(self.c, x / self.aspect + (w - a) / 2., y + (h - b) / 2.);
            pango_cairo_show_layout(self.c, self.l);
            cairo_restore(self.c)
        }
    }
}
