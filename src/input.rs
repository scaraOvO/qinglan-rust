use std::collections::{HashMap, HashSet, VecDeque};

const WORDS: &str = include_str!(concat!(env!("OUT_DIR"), "/words.txt"));
type Candidate = (String, usize);
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OptionKey {
    Smart,
    Short,
    Correct,
    Fuzzy,
    Learn,
}
use OptionKey::*;
#[derive(Default)]
struct History(HashMap<String, Vec<String>>);
impl History {
    fn remember(&mut self, code: &str, word: &str) {
        if self.0.len() >= 1024 && !self.0.contains_key(code) {
            return;
        }
        let recent = self.0.entry(code.into()).or_default();
        recent.retain(|w| w != word);
        recent.insert(0, word.into());
        recent.truncate(5);
    }
}

struct Dict {
    index: HashMap<&'static str, &'static str>,
    sounds: HashSet<&'static str>,
}
impl Dict {
    fn new() -> Self {
        let index: HashMap<_, _> = WORDS.lines().filter_map(|l| l.split_once(' ')).collect();
        let sounds = index
            .iter()
            .filter_map(|(&key, &s)| {
                (key.len() <= 6 && s.split_whitespace().any(|w| w.chars().count() == 1))
                    .then_some(key)
            })
            .collect();
        Self { index, sounds }
    }
    fn words<'a>(&'a self, code: &'a str, short: bool) -> impl Iterator<Item = &'static str> + 'a {
        let preferred = match code {
            "zms" => Some("怎么说"),
            "ql" | "qinglan" => Some("青岚"),
            "woai" => Some("我爱"),
            "woxihuan" => Some("我喜欢"),
            "woxiang" => Some("我想"),
            _ => None,
        };
        let all = short || self.sounds.contains(code);
        preferred
            .into_iter()
            .chain(
                self.index
                    .get(code)
                    .into_iter()
                    .flat_map(|v| v.split_whitespace()),
            )
            .filter(move |w| all || w.chars().count() < code.len())
    }
    // Backward dynamic programming. Prefer fewer words, then longer initial matches.
    fn sentence(&self, s: &str, history: &History) -> Option<String> {
        let n = s.len();
        let mut best = vec![None; n + 1];
        best[n] = Some((0, String::new()));
        for i in (0..n).rev() {
            for j in (i + 1..=n.min(i + 24)).rev() {
                let Some((cost, tail)) = &best[j] else {
                    continue;
                };
                if best[i].as_ref().is_some_and(|(c, _)| *c <= cost + 1) {
                    continue;
                }
                let code = &s[i..j];
                let word = history
                    .0
                    .get(code)
                    .and_then(|v| v.first())
                    .map(String::as_str)
                    .filter(|w| w.chars().count() < code.len() || self.sounds.contains(code))
                    .or_else(|| self.words(code, false).next());
                if let Some(w) = word {
                    best[i] = Some((cost + 1, format!("{w}{tail}")))
                }
            }
        }
        best[0].take().map(|(_, text)| text)
    }
    // Only lowercase ASCII keys enter this buffer. Prefer the fewest complete syllables.
    fn lookup(&self, s: &str, options: &[bool; 5], history: &History) -> (String, Vec<Candidate>) {
        let n = s.len();
        let mut cost = vec![(0, 0, 0); n + 1];
        for i in (0..n).rev() {
            cost[i] = (n - i, 1, 0);
            for j in i + 1..=n.min(i + 6) {
                if self.sounds.contains(&s[i..j]) {
                    cost[i] = cost[i].min((cost[j].0, cost[j].1 + 1, n - j));
                }
            }
        }
        let mut pieces = vec![];
        let mut i = 0;
        while i < n {
            let j = n - cost[i].2;
            pieces.push(&s[i..j]);
            i = j;
        }
        let mut choices = vec![];
        let mut seen = HashSet::new();
        let mut add = |word: &str, used| {
            if choices.len() < 80 && seen.insert(word.to_owned()) {
                choices.push((word.to_owned(), used))
            }
            choices.len()
        };
        let short = options[Short as usize];
        let mut count = 0;
        if let Some(recent) = history.0.get(s) {
            for w in recent {
                if short || self.sounds.contains(s) || w.chars().count() < n {
                    count = add(w, n)
                }
            }
        }
        for w in self.words(s, short).take(44) {
            count = add(w, n)
        }
        if n >= 4 && count == 0 {
            if options[Smart as usize] {
                if let Some(phrase) = self.sentence(s, history) {
                    count = add(&phrase, n)
                }
            }
            if options[Correct as usize] {
                let mut bytes = s.as_bytes().to_vec();
                for j in (1..n).rev() {
                    bytes.swap(j - 1, j);
                    for w in self
                        .words(std::str::from_utf8(&bytes).unwrap(), false)
                        .take(2)
                    {
                        count = add(w, n)
                    }
                    bytes.swap(j - 1, j);
                    if count >= 8 {
                        break;
                    }
                }
            }
        }
        if options[Fuzzy as usize] {
            for (a, b) in [
                ("z", "zh"),
                ("c", "ch"),
                ("s", "sh"),
                ("n", "l"),
                ("an", "ang"),
                ("en", "eng"),
                ("in", "ing"),
            ] {
                for (from, to) in [(a, b), (b, a)] {
                    let alt = s.replace(from, to);
                    if alt != s {
                        for w in self.words(&alt, false).take(4) {
                            count = add(w, n)
                        }
                    }
                }
            }
        }
        for j in (1..n).rev() {
            if count >= 80 {
                break;
            }
            for w in self.words(&s[..j], false).take(24) {
                count = add(w, j)
            }
        }
        (pieces.join("'"), choices)
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Layout {
    #[default]
    Abc,
    Num,
    Extra,
    Other,
    Faces,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Char(char),
    Word(usize),
    Settings,
    Toggle(OptionKey),
    Space,
    Back,
    Enter,
    Shift,
    Lang,
    Num,
    Alt,
    Faces,
    Comma,
    Period,
    Left,
    Right,
    Esc,
    Tab,
    Delete,
    Up,
    Down,
    More,
    Next,
    Prev,
    Theme,
    Clear,
    Hide,
    Width,
    Palette,
    Color(u32),
    Channel(u32),
    Drag,
    Cancel,
}
#[derive(Debug, PartialEq)]
pub enum Output {
    Text(String),
    Left,
    Right,
    Esc,
    Tab,
    Delete,
    Up,
    Down,
    Back,
    Enter,
}
pub struct Input {
    dict: Dict,
    pub desktop: bool,
    pub layer: bool,
    pub night: bool,
    pub style: crate::style::Style,
    pub palette: bool,
    pub hidden: bool,
    pub zh: bool,
    pub upper: bool,
    pub caps: bool,
    last_shift: Option<std::time::Instant>,
    pub settings: bool,
    pub options: [bool; 5],
    history: History,
    pub more: bool,
    pub page: usize,
    pub layout: Layout,
    pub before: String,
    pub after: String,
    raw: String,
    pub form: String,
    pub choices: Vec<Candidate>,
    pub queue: VecDeque<Output>,
}
impl Input {
    pub fn new(desktop: bool) -> Self {
        Self {
            dict: Dict::new(),
            desktop,
            layer: false,
            zh: true,
            night: false,
            style: crate::style::Style {
                wide: desktop,
                ..Default::default()
            },
            palette: false,
            hidden: false,
            upper: false,
            caps: false,
            last_shift: None,
            settings: false,
            options: [true, true, true, false, false],
            history: History::default(),
            more: false,
            page: 0,
            layout: Layout::Abc,
            before: String::new(),
            after: String::new(),
            raw: String::new(),
            form: String::new(),
            choices: vec![],
            queue: VecDeque::new(),
        }
    }
    fn emit(&mut self, out: Output) {
        if self.desktop {
            self.queue.push_back(out);
            return;
        }
        match out {
            Output::Esc | Output::Tab | Output::Delete | Output::Up | Output::Down => {}
            Output::Text(s) => self.before.push_str(&s),
            Output::Back => {
                self.before.pop();
            }
            Output::Left => {
                if let Some(c) = self.before.pop() {
                    self.after.insert(0, c)
                }
            }
            Output::Right => {
                if !self.after.is_empty() {
                    self.before.push(self.after.remove(0))
                }
            }
            Output::Enter => {
                self.before.clear();
                self.after.clear();
            }
        }
    }
    fn refresh(&mut self) {
        (self.form, self.choices) = self.dict.lookup(&self.raw, &self.options, &self.history)
    }
    fn choose(&mut self, k: usize) {
        if let Some((word, n)) = self.choices.get(k).cloned() {
            self.emit(Output::Text(word));
            self.raw.drain(..n);
        } else if !self.raw.is_empty() {
            let s = std::mem::take(&mut self.raw);
            self.emit(Output::Text(s));
        }
        self.refresh()
    }
    fn commit(&mut self) {
        while !self.raw.is_empty() {
            self.choose(0)
        }
    }
    pub fn run(&mut self, key: Key) {
        use Key::*;
        if key != Shift {
            self.last_shift = None
        }
        if matches!(key, Lang | Num | Alt | Faces) {
            self.caps = false;
            self.upper = false
        }
        if !matches!(key, More | Next | Prev) {
            self.more = false;
            self.page = 0;
        }
        match key {
            Char(c) if self.zh && c.is_ascii_lowercase() => {
                if self.raw.len() >= 32 {
                    self.commit()
                }
                self.raw.push(c);
                self.refresh();
            }
            Char(c) => {
                self.commit();
                self.emit(Output::Text(c.into()));
                self.upper = self.caps;
            }
            Comma | Period => {
                self.commit();
                self.emit(Output::Text(
                    match (key, self.zh && self.layout == Layout::Abc) {
                        (Comma, true) => "，",
                        (Comma, false) => ",",
                        (_, true) => "。",
                        _ => ".",
                    }
                    .into(),
                ))
            }
            Space => {
                if self.raw.is_empty() {
                    self.emit(Output::Text(" ".into()))
                } else {
                    self.choose(0)
                }
            }
            Word(i) => {
                if self.options[Learn as usize] {
                    if let Some((word, n)) = self.choices.get(i) {
                        self.history.remember(&self.raw[..*n], word)
                    }
                }
                self.choose(i)
            }
            Settings => {
                self.settings = !self.settings;
                self.palette = false
            }
            Toggle(opt) => {
                let value = &mut self.options[opt as usize];
                *value = !*value;
                if opt == Learn && !*value {
                    self.history.0.clear()
                }
                self.refresh();
            }
            Enter => {
                if self.raw.is_empty() {
                    self.emit(Output::Enter)
                } else {
                    let s = std::mem::take(&mut self.raw);
                    self.emit(Output::Text(s));
                    self.refresh();
                }
            }
            Back => {
                if self.raw.pop().is_none() {
                    self.emit(Output::Back)
                } else {
                    self.refresh()
                }
            }
            Esc | Tab | Delete | Up | Down => {
                self.commit();
                self.emit(match key {
                    Esc => Output::Esc,
                    Tab => Output::Tab,
                    Delete => Output::Delete,
                    Up => Output::Up,
                    _ => Output::Down,
                });
            }
            Left | Right => {
                self.commit();
                self.emit(if key == Left {
                    Output::Left
                } else {
                    Output::Right
                })
            }
            Clear | Cancel => {
                self.raw.clear();
                self.refresh();
                if key == Clear {
                    self.before.clear();
                    self.after.clear();
                }
            }
            Shift => {
                self.commit();
                let now = std::time::Instant::now();
                self.caps = !self.caps
                    && self.upper
                    && self
                        .last_shift
                        .is_some_and(|t| now.duration_since(t).as_millis() < 400);
                self.upper = self.caps || !self.upper;
                self.last_shift = Some(now);
            }
            Lang => {
                self.commit();
                self.zh = !self.zh;
                self.upper = self.caps;
                self.layout = Layout::Abc
            }
            Num | Alt | Faces => {
                self.commit();
                self.layout = match (key, self.layout) {
                    (Num, Layout::Abc) => Layout::Num,
                    (Alt, Layout::Num) => Layout::Extra,
                    (Alt, Layout::Extra) => Layout::Other,
                    (Alt, _) => Layout::Num,
                    (Faces, l) if l != Layout::Faces => Layout::Faces,
                    _ => Layout::Abc,
                };
            }
            More => {
                self.page = 0;
                self.more = !self.more
            }
            Next => {
                if (self.page + 1) * 20 < self.choices.len() {
                    self.page += 1
                }
            }
            Prev => self.page = self.page.saturating_sub(1),
            Theme => self.night = !self.night,
            Width => self.style.wide = !self.style.wide,
            Palette => self.palette = !self.palette,
            Color(rgb) => self.style.rgb = rgb,
            Channel(_) => {}
            Hide => self.hidden = !self.hidden,
            Drag => {}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::{Input, Key::*, Output};
    fn type_in(i: &mut Input, s: &str) {
        for c in s.chars() {
            i.run(Char(c))
        }
    }
    #[test]
    fn android_samples() {
        let mut i = Input::new(false);
        for (s, w) in [
            ("woxihuan", "我喜欢"),
            ("woxihuanqinglan", "我喜欢青岚"),
            ("shurufa", "输入法"),
            ("wsm", "为什么"),
            ("zms", "怎么说"),
            ("nihoa", "你好"),
            ("jintiantianqi", "今天天气"),
            ("woaizhongguo", "我爱中国"),
            ("nihaoshijie", "你好世界"),
            ("nihao", "你好"),
            ("qinglan", "青岚"),
        ] {
            type_in(&mut i, s);
            assert_eq!(i.choices[0], (w.into(), s.len()), "{s}");
            i.run(Cancel)
        }
        i.run(Toggle(super::Fuzzy));
        type_in(&mut i, "zongguo");
        assert!(i.choices.iter().any(|(w, _)| w == "中国"));
        i.run(Cancel);
        i.run(Toggle(super::Short));
        type_in(&mut i, "wsm");
        assert!(!i.choices.iter().any(|(w, _)| w == "为什么"));
    }
    #[test]
    fn memory_and_caps() {
        let mut i = Input::new(false);
        i.run(Toggle(super::Learn));
        type_in(&mut i, "chengdu");
        i.run(Word(1));
        type_in(&mut i, "chengdu");
        assert_eq!(i.choices[0].0, "程度");
        i.run(Toggle(super::Learn));
        assert_eq!(i.choices[0].0, "成都");
        i.run(Cancel);
        i.run(Shift);
        i.run(Shift);
        i.run(Char('A'));
        assert!(i.upper && i.caps);
        i.run(Shift);
        assert!(!i.upper && !i.caps);
    }
    #[test]
    fn pinyin() {
        let mut i = Input::new(false);
        type_in(&mut i, "xiayizhan");
        i.run(Space);
        i.run(Comma);
        type_in(&mut i, "chengdu");
        assert_eq!(i.form, "cheng'du");
        assert_eq!(i.choices[1].0, "程度");
        i.run(Word(0));
        assert_eq!(i.before, "下一站，成都");
        i.run(Left);
        i.run(Back);
        i.run(Right);
        assert_eq!(i.before, "下一站，都");
        type_in(&mut i, "shi");
        i.run(More);
        i.run(Next);
        assert_eq!(i.page, 1);
        i.run(Prev);
        i.run(Space);
        assert_eq!(i.before, "下一站，都是");
    }
    #[test]
    fn desktop() {
        let mut i = Input::new(true);
        type_in(&mut i, "nihao");
        i.run(Space);
        i.run(Comma);
        i.run(Lang);
        i.run(Shift);
        i.run(Char('Q'));
        i.run(Back);
        assert_eq!(
            i.queue.into_iter().collect::<Vec<_>>(),
            [
                Output::Text("你好".into()),
                Output::Text("，".into()),
                Output::Text("Q".into()),
                Output::Back
            ]
        );
    }
    #[test]
    fn partial() {
        let mut i = Input::new(false);
        type_in(&mut i, "nihaox");
        i.run(Space);
        assert_eq!(i.before, "你好");
        assert_eq!(i.form, "x");
        i.run(Enter);
        assert_eq!(i.before, "你好x")
    }
}
