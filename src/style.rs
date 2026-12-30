use std::{env, fs, path::PathBuf};

pub const PRESETS: [(&str, u32); 6] = [
    ("青岚", 0x00877e),
    ("海蓝", 0x2766ce),
    ("紫藤", 0x7852c4),
    ("玫瑰", 0xc44776),
    ("琥珀", 0xda741e),
    ("松林", 0x318456),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style {
    pub rgb: u32,
    pub wide: bool,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            rgb: PRESETS[0].1,
            wide: true,
        }
    }
}
pub fn mix(a: u32, b: u32, percent: u32) -> u32 {
    [0, 8, 16]
        .into_iter()
        .map(|shift| {
            let channel = |v: u32| (v >> shift) & 255u32;
            ((channel(a) * (100 - percent) + channel(b) * percent) / 100) << shift
        })
        .sum()
}
pub fn contrast(rgb: u32) -> u32 {
    let linear = |shift: u32| {
        let c = ((rgb >> shift) & 255) as f64 / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    if linear(16) * 0.2126 + linear(8) * 0.7152 + linear(0) * 0.0722 > 0.179 {
        0
    } else {
        0xffffff
    }
}
impl Style {
    fn path() -> Option<PathBuf> {
        let root = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(root.join("qinglan/appearance"))
    }
    fn parse(s: &str) -> Option<Self> {
        let (hex, mode) = s.trim().split_once(' ')?;
        if hex.len() != 6 {
            return None;
        }
        Some(Self {
            rgb: u32::from_str_radix(hex, 16).ok()?,
            wide: mode.parse().ok()?,
        })
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| Self::parse(&s))
            .unwrap_or_default()
    }
    pub fn save(self) -> std::io::Result<()> {
        if let Some(p) = Self::path() {
            fs::create_dir_all(p.parent().unwrap())?;
            let tmp = p.with_extension(std::process::id().to_string());
            fs::write(&tmp, format!("{:06X} {}\n", self.rgb, self.wide))?;
            fs::rename(tmp, p)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences() {
        assert!(Style::default().wide);
        assert!(!Style::parse("00877E false").unwrap().wide);
        assert_eq!(
            Style::parse("FFAA00 true\n"),
            Some(Style {
                rgb: 0xffaa00,
                wide: true
            })
        );
        assert!(Style::parse("12345678 true").is_none());
        assert_eq!(mix(0xff0000, 0x0000ff, 50), 0x7f007f);
        assert_eq!(contrast(0xffffff), 0);
        assert_eq!(contrast(0), 0xffffff);
    }
}
