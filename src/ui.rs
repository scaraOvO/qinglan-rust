use crate::style::{contrast, mix, PRESETS};
use crate::{
    input::{
        Input,
        Key::{self, *},
        Layout,
    },
    paint::{Canvas, Rect as R},
};

pub const LETTERS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
const HINTS: [&str; 3] = ["1234567890", "@#$%&-+()", "!?;:/.,"];
pub fn shortcut(c: char) -> Option<char> {
    LETTERS.iter().zip(HINTS).find_map(|(row, hints)| {
        row.find(c.to_ascii_lowercase())
            .map(|j| hints.as_bytes()[j] as char)
    })
}
const NUMBERS: [&str; 3] = ["1234567890", "!@#$%^&*()", "-_=+\\|/"];
const ASCII: [&str; 3] = [r#"[]{}<>:;"'"#, r#"/\|?`~.,_-"#, "+=()*&#"];
const OTHER: [&str; 3] = ["！？，。；：、…—·", "“”‘’《》【】（）", "￥€£×÷±√"];
const TRACK: f64 = 154.;
const LENGTH: f64 = 550.;
pub fn adjust(rgb: &mut u32, shift: u32, x: f64) {
    let v = (((x - TRACK) / LENGTH).clamp(0., 1.) * 255.).round() as u32;
    *rgb = (*rgb & !(255 << shift)) | (v << shift);
}
pub struct Ui<'a, 'b> {
    pub c: Canvas<'a>,
    pub state: &'b Input,
    pub buttons: &'b mut Vec<(R, Key)>,
    pub pressed: Option<Key>,
}
impl Ui<'_, '_> {
    fn col(&self, a: u32, b: u32) -> u32 {
        if self.state.night {
            b
        } else {
            a
        }
    }
    fn ink(&self) -> u32 {
        self.col(0x16343e, 0xebf7fa)
    }
    fn muted(&self) -> u32 {
        self.col(0x56727a, 0xa8c1ca)
    }
    fn accent(&self) -> u32 {
        mix(
            self.state.style.rgb,
            self.col(0, 0xffffff),
            self.col(38, 55),
        )
    }
    fn press(&self) -> u32 {
        self.tint(43)
    }
    fn tint(&self, amount: u32) -> u32 {
        let rgb = self.state.style.rgb;
        let base = if self.state.night {
            mix(0x17222e, mix(rgb, 0x99b6c9, 38), amount)
        } else {
            mix(0xffffff, mix(rgb, 0x607480, 18), amount)
        };
        base
    }
    fn palette(&mut self) {
        let rgb = self.state.style.rgb;
        for (i, (label, color)) in PRESETS.into_iter().enumerate() {
            let x = 44. + 187. * i as f64;
            let r = R(x, 380., 175., 69.);
            self.buttons.push((r, Color(color)));
            if color == rgb {
                self.c.fill(r, 16., self.accent(), 1.)
            }
            self.c.fill(
                R(x + 3., 383., 169., 63.),
                13.,
                self.col(0xffffff, 0x344958),
                1.,
            );
            self.c.dot(x + 39.5, 414.5, 17.5, color);
            self.c
                .text(R(x + 58., 380., 100., 69.), label, 23., self.ink(), true);
        }
        self.c.fill(
            R(44., 465., 790., 247.),
            20.,
            self.col(0xffffff, 0x273946),
            1.,
        );
        for (i, (label, shift)) in [("红", 16), ("绿", 8), ("蓝", 0)].into_iter().enumerate() {
            let y = 512. + 76. * i as f64;
            let v = (rgb >> shift) & 255;
            self.buttons
                .push((R(TRACK - 26., y - 35., LENGTH + 52., 70.), Channel(shift)));
            self.c
                .text(R(56., y - 25., 74., 50.), label, 22., self.ink(), true);
            self.c.text(
                R(740., y - 25., 74., 50.),
                &v.to_string(),
                22.,
                self.ink(),
                false,
            );
            let base = rgb & !(255 << shift);
            for j in 0..128 {
                self.c.fill(
                    R(
                        TRACK + LENGTH * j as f64 / 128.,
                        y - 10.,
                        LENGTH / 128. + 1.,
                        20.,
                    ),
                    0.,
                    base | ((j * 2) << shift),
                    1.,
                );
            }
            let x = TRACK + LENGTH * v as f64 / 255.;
            for (rad, color) in [(20., 0x263447), (18., 0xffffff), (13., rgb)] {
                self.c.dot(x, y, rad, color);
            }
        }
        self.c.fill(R(854., 465., 302., 132.), 18., rgb, 1.);
        self.c.text(
            R(854., 475., 302., 52.),
            "强调色",
            21.,
            contrast(rgb),
            false,
        );
        self.c.text(
            R(854., 521., 302., 60.),
            &format!("#{rgb:06X}"),
            32.,
            contrast(rgb),
            true,
        );
        self.key(R(854., 613., 302., 96.), Settings, "完成");
    }
    fn lang(&self) -> &'static str {
        if self.state.zh {
            "简体拼音"
        } else {
            "English"
        }
    }
    fn action(&mut self, r: R, k: Key, name: &'static str, size: f64, fill: bool) {
        self.buttons.push((r, k));
        if self.pressed == Some(k) {
            self.c.fill(r, r.3 / 2., self.press(), 1.)
        } else if fill {
            self.c.fill(r, r.3 / 2., self.col(0xffffff, 0x415867), 0.74)
        }
        self.c.icon(r, name, size, self.ink())
    }
    fn header(&mut self) {
        let s = self.state;
        self.c.fill(R(48., 35., 46., 46.), 15., 0x098f85, 1.);
        self.c.icon(R(48., 37., 46., 46.), "logo", 34., 0xffffff);
        self.c
            .text(R(106., 30., 62., 54.), "青岚", 27., self.ink(), true);
        self.c.fill(
            R(184., 48., 1.5, 21.),
            0.7,
            self.col(0xabcac8, 0x648697),
            1.,
        );
        self.c.text(
            R(202., 32., 101., 50.),
            "触屏输入法",
            20.,
            self.muted(),
            false,
        );
        self.action(R(1040., 31., 54., 54.), Clear, "clear", 25., true);
        self.action(
            R(1108., 31., 54., 54.),
            Theme,
            if s.night { "sun" } else { "moon" },
            25.,
            true,
        );
        self.c.clip(R(48., 108., 710., 128.));
        let a = self.c.width(&s.before, 47., true);
        let b = self.c.width(&s.form, 43., false);
        let x = 54. - (a + b - 680.).max(0.);
        if s.before.is_empty() && s.form.is_empty() && s.after.is_empty() {
            self.c.text(
                R(x, 127., 378., 78.),
                "轻触键盘，开始输入",
                39.,
                self.muted(),
                false,
            );
        }
        self.c
            .text(R(x, 127., a, 78.), &s.before, 47., self.ink(), true);
        if b > 0. {
            self.c
                .text(R(x + a, 129., b, 78.), &s.form, 43., self.accent(), false);
            self.c.fill(R(x + a, 201., b, 2.5), 1., self.accent(), 1.);
        }
        self.c
            .fill(R(x + a + b + 3., 143., 3., 52.), 1.5, self.accent(), 1.);
        self.c.text(
            R(
                x + a + b + 10.,
                127.,
                self.c.width(&s.after, 47., true),
                78.,
            ),
            &s.after,
            47.,
            self.ink(),
            true,
        );
        self.c.restore();
    }
    fn bar(&mut self) {
        let s = self.state;
        if s.desktop && !s.layer && !s.style.wide {
            self.buttons.push((R(260., 282., 680., 26.), Drag))
        }
        if s.form.is_empty() {
            self.action(
                R(47., 310., 58., 56.),
                Theme,
                if s.night { "sun" } else { "moon" },
                26.,
                false,
            );
            if s.settings {
                self.mode_button(
                    R(955., 310., 115., 56.),
                    if s.style.wide { "悬浮" } else { "铺满" },
                );
                self.c.text(
                    R(110., 310., 240., 56.),
                    if s.palette {
                        "配色与调色板"
                    } else {
                        "键盘设置"
                    },
                    25.,
                    self.ink(),
                    true,
                );
                let r = R(377., 310., 155., 56.);
                self.buttons
                    .push((r, if s.palette { Palette } else { Settings }));
                self.c.fill(r, 15., self.tint(17), 1.);
                self.c.text(
                    r,
                    if s.palette {
                        "返回设置"
                    } else {
                        "返回键盘"
                    },
                    21.,
                    self.ink(),
                    true,
                );
            } else {
                self.c.text(
                    R(110., 310., 100., 56.),
                    self.lang(),
                    21.,
                    self.muted(),
                    false,
                );
                if s.desktop {
                    for (i, (key, name)) in [
                        (Esc, "Esc"),
                        (Tab, "Tab"),
                        (Delete, "Del"),
                        (Settings, "设置"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let r = R(220. + 85. * i as f64, 315., 76., 46.);
                        self.buttons.push((r, key));
                        self.c.fill(
                            r,
                            12.,
                            if self.pressed == Some(key) {
                                self.press()
                            } else {
                                self.tint(15)
                            },
                            1.,
                        );
                        self.c.text(r, name, 21., self.ink(), true);
                    }
                }
                for (i, (key, glyph)) in
                    [(Left, "left"), (Up, "up"), (Down, "down"), (Right, "right")]
                        .into_iter()
                        .enumerate()
                {
                    if !s.desktop && matches!(key, Up | Down) {
                        continue;
                    }
                    self.action(
                        R(723. + 72. * i as f64, 310., 64., 56.),
                        key,
                        glyph,
                        26.,
                        false,
                    );
                }
                if s.desktop && !s.style.wide {
                    self.mode_button(R(995., 310., 85., 56.), "铺满");
                }
            }
        } else {
            let mut x = 46.;
            if s.desktop {
                let form = &s.form[s.form.len().saturating_sub(19)..];
                let w = (self.c.width(form, 21., false) + 26.).min(260.);
                self.c
                    .text(R(x, 311., w, 55.), form, 21., self.accent(), false);
                x += w + 10.;
            }
            for (n, (word, _)) in s.choices.iter().enumerate() {
                let w = (44. + self.c.width(word, 30., true))
                    .max(83.)
                    .min(if n == 0 { 470. } else { 620. });
                if x + w > if s.more { 803. } else { 925. } {
                    break;
                }
                let r = R(x, 311., w, 55.);
                self.buttons.push((r, Word(n)));
                if self.pressed == Some(Word(n)) {
                    self.c.fill(r, 15., self.press(), 1.)
                } else if n == 0 {
                    self.c.fill(r, 15., self.tint(14), 1.)
                }
                self.c.text(
                    r,
                    word,
                    30.,
                    if n == 0 { self.accent() } else { self.ink() },
                    n == 0,
                );
                x += w + 9.;
            }
            if s.choices.is_empty() {
                self.c.text(
                    R(x, 309., 240., 56.),
                    "回车输入原文",
                    20.,
                    self.muted(),
                    false,
                )
            } else {
                self.action(
                    R(1004., 310., 62., 56.),
                    More,
                    if s.more { "up" } else { "down" },
                    29.,
                    false,
                )
            }
        }
        if s.desktop && !(s.settings && s.style.wide) {
            let r = R(577., 310., 108., 56.);
            let r = if s.form.is_empty() {
                r
            } else {
                R(931., 310., 68., 56.)
            };
            if s.style.wide {
                self.mode_button(r, "悬浮");
            } else {
                self.c.fill(
                    r,
                    18.,
                    if self.pressed == Some(Drag) {
                        self.press()
                    } else {
                        self.tint(24)
                    },
                    1.,
                );
                self.buttons.push((r, Drag));
                self.c.icon(r, "drag", 31., self.ink());
            }
        }
        self.c.fill(
            R(1081., 323., 1.6, 30.),
            0.8,
            self.col(0xcadcdf, 0x47606a),
            1.,
        );
        self.action(R(1094., 307., 63., 62.), Hide, "hide", 29., false);
    }
    fn mode_button(&mut self, r: R, label: &str) {
        self.buttons.push((r, Width));
        self.c.fill(
            r,
            16.,
            if self.pressed == Some(Width) {
                self.press()
            } else {
                self.tint(18)
            },
            1.,
        );
        self.c.text(r, label, 21., self.ink(), true);
    }
    fn key(&mut self, mut r: R, k: Key, label: &str) {
        self.buttons.push((r, k));
        let active = k == Enter || (k == Shift && self.state.upper);
        let special = matches!(k, Shift | Back | Faces | Num | Alt | Lang);
        let color = if self.pressed == Some(k) {
            r = r.shift(0., 2.);
            self.press()
        } else if active {
            self.state.style.rgb
        } else if special {
            self.tint(19)
        } else {
            self.col(0xffffff, 0x344958)
        };
        let ink = if active {
            contrast(self.state.style.rgb)
        } else {
            self.ink()
        };
        self.c.fill(r.shift(0., 3.), 15., self.tint(28), 1.);
        self.c.fill(r, 15., color, 1.);
        match k {
            Shift if self.state.caps => self.c.text(r, "CAPS", 23., ink, true),
            Word(_) => self
                .c
                .text(R(r.0 + 8., r.1, r.2 - 16., r.3), label, 26., ink, true),
            Shift | Back | Enter | Faces => self.c.icon(
                r,
                match k {
                    Shift => "shift",
                    Back => "back",
                    Enter => "enter",
                    _ => "smile",
                },
                33.,
                ink,
            ),
            Space => {
                self.c.text(r, self.lang(), 21., self.muted(), false);
                self.c.icon(r.shift(-150., 0.), "left", 18., self.muted());
                self.c.icon(r.shift(150., 0.), "right", 18., self.muted());
            }
            Lang => {
                self.c.icon(r.shift(-18., 0.), "globe", 25., ink);
                self.c.text(
                    r.shift(16., 0.),
                    if self.state.zh { "中" } else { "EN" },
                    22.,
                    ink,
                    true,
                )
            }
            Period | Comma => self.c.text(
                r.shift(
                    if self.state.zh && self.state.layout == Layout::Abc {
                        8.
                    } else {
                        0.
                    },
                    -3.,
                ),
                label,
                34.,
                ink,
                true,
            ),
            _ => {
                let multi = label.chars().count() > 1;
                self.c
                    .text(r, label, if multi { 27. } else { 33. }, ink, multi)
            }
        }
    }
    pub fn draw(&mut self) {
        self.buttons.clear();
        let s = self.state;
        if !s.desktop {
            self.header()
        }
        if s.hidden {
            self.action(R(548., 626., 104., 78.), Hide, "hide", 40., true);
            return;
        }
        if s.style.wide {
            self.c.fill(R(0., 280., 1200., 480.), 0., self.tint(9), 1.);
        } else {
            for i in 1..=14 {
                let t = i as f64;
                self.c.fill(
                    R(22. - t, 290. - t, 1156. + 2. * t, 454. + 2. * t),
                    31. + t,
                    0x0a313b,
                    if i > 6 { 0.012 } else { 0.024 },
                );
            }
            self.c
                .fill(R(22., 285., 1156., 454.), 31., self.tint(9), 1.);
        }
        if s.desktop && !s.layer && !s.style.wide {
            self.c.fill(
                R(571., 296., 58., 5.),
                2.5,
                self.col(0xc2d7d9, 0x506774),
                1.,
            );
        }
        self.bar();
        if s.settings && s.palette {
            self.palette();
            return;
        }
        if s.settings {
            use crate::input::OptionKey::*;
            for (i, (opt, title, desc)) in [
                (Smart, "智能组句", "连续输入多个词的完整拼音"),
                (Short, "简拼", "输入 wsm 选「为什么」"),
                (Correct, "拼写纠错", "修正相邻字母顺序错误"),
                (Fuzzy, "模糊音", "兼容平翘舌、前后鼻音与 n / l"),
                (Learn, "本次选词记忆", "仅记手动选词，关闭或退出即清空"),
            ]
            .into_iter()
            .enumerate()
            {
                let (x, y) = (44. + 562. * (i % 2) as f64, 380. + 113. * (i / 2) as f64);
                let r = R(x, y, 548., 100.);
                let on = s.options[opt as usize];
                self.buttons.push((r, Toggle(opt)));
                self.c.fill(
                    r,
                    18.,
                    if self.pressed == Some(Toggle(opt)) {
                        self.press()
                    } else {
                        self.col(0xffffff, 0x344958)
                    },
                    1.,
                );
                self.c
                    .text(R(x + 12., y + 12., 380., 34.), title, 24., self.ink(), true);
                self.c.text(
                    R(x + 12., y + 48., 380., 36.),
                    desc,
                    19.,
                    self.muted(),
                    false,
                );
                self.c.fill(
                    R(x + 430., y + 30., 76., 40.),
                    20.,
                    if on {
                        self.accent()
                    } else {
                        self.col(0xb4c8ce, 0x627986)
                    },
                    1.,
                );
                self.c.fill(
                    R(x + if on { 470. } else { 434. }, y + 34., 32., 32.),
                    16.,
                    0xffffff,
                    1.,
                );
            }
            self.key(R(606., 606., 548., 100.), Palette, "配色与调色板");
            return;
        }
        if s.more {
            for (j, (word, _)) in s.choices.iter().skip(s.page * 20).take(20).enumerate() {
                self.key(
                    R(
                        44. + (j % 5) as f64 * 224.,
                        381. + (j / 5) as f64 * 85.,
                        212.,
                        73.,
                    ),
                    Word(s.page * 20 + j),
                    word,
                )
            }
            self.action(R(805., 310., 55., 56.), Prev, "left", 24., true);
            self.action(R(866., 310., 55., 56.), Next, "right", 24., true);
            return;
        }
        let rows = match s.layout {
            Layout::Abc => LETTERS,
            Layout::Num => NUMBERS,
            Layout::Extra => ASCII,
            Layout::Other => OTHER,
            Layout::Faces => ["☺☻♡♥★☆✿☀☁☂", "☃☾♪♫☕✈⚑⚡✌", "✔✘∞◉◎△◇"],
        };
        for (i, row) in rows.iter().enumerate() {
            for (j, ch) in row.chars().enumerate() {
                let ch = if s.upper { ch.to_ascii_uppercase() } else { ch };
                let x = 44. + (10 - row.chars().count()) as f64 * 56.2 + j as f64 * 112.4;
                self.key(
                    R(x, 380. + 88. * i as f64, 100.4, 76.),
                    Char(ch),
                    &ch.to_string(),
                );
                if s.layout == Layout::Abc {
                    self.c.text(
                        R(x + 71., 384. + 88. * i as f64, 24., 24.),
                        &shortcut(ch).unwrap().to_string(),
                        16.,
                        self.muted(),
                        false,
                    )
                }
            }
        }
        let abc = s.layout == Layout::Abc;
        self.key(
            R(44., 556., 156.6, 76.),
            if abc { Shift } else { Alt },
            match s.layout {
                Layout::Num => "#+=",
                Layout::Extra => "更多",
                _ => "123",
            },
        );
        self.key(R(999.4, 556., 156.6, 76.), Back, "");
        for (x, w, k, title) in [
            (44., 142., Num, if abc { "123" } else { "ABC" }),
            (198., 95., Faces, ""),
            (305., 90., Comma, if s.zh && abc { "，" } else { "," }),
            (407., 384., Space, ""),
            (803., 90., Period, if s.zh && abc { "。" } else { "." }),
            (905., 104., Lang, ""),
            (1021., 135., Enter, ""),
        ] {
            self.key(R(x, 644., w, 76.), k, title)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_ascii() {
        let keys = [NUMBERS, ASCII].concat().join("");
        for c in '!'..='~' {
            if c.is_ascii_punctuation() {
                assert!(keys.contains(c), "{c}")
            }
        }
        for rows in [NUMBERS, ASCII, OTHER] {
            for (row, max) in rows.iter().zip([10, 10, 7]) {
                assert!(row.chars().count() <= max)
            }
        }
    }
}
