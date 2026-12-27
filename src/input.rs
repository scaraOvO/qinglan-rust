use std::collections::{HashMap, HashSet, VecDeque};

const WORDS: &str = include_str!(concat!(env!("OUT_DIR"), "/words.txt"));
type Candidate = (&'static str, usize);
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
    // Only lowercase ASCII keys enter this buffer. Prefer the fewest complete syllables.
    fn lookup(&self, s: &str) -> (String, Vec<Candidate>) {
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
        let mut ends = vec![];
        let mut pieces = vec![];
        let mut i = 0;
        while i < n {
            let j = n - cost[i].2;
            pieces.push(&s[i..j]);
            ends.push(j);
            i = j;
        }
        let mut choices = vec![];
        let mut seen = HashSet::new();
        for j in ends.into_iter().rev().chain((1..n).rev()) {
            if let Some(words) = self.index.get(&s[..j]) {
                for w in words.split_whitespace() {
                    if seen.insert(w) {
                        choices.push((w, j))
                    }
                }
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
    Close,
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
    pub hidden: bool,
    pub zh: bool,
    pub upper: bool,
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
            hidden: false,
            upper: false,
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
        (self.form, self.choices) = self.dict.lookup(&self.raw)
    }
    fn choose(&mut self, k: usize) {
        if let Some(&(word, n)) = self.choices.get(k) {
            self.emit(Output::Text(word.into()));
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
                self.upper = false;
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
            Word(i) => self.choose(i),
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
                self.upper = !self.upper
            }
            Lang => {
                self.commit();
                self.zh = !self.zh;
                self.upper = false;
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
            Close => {}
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
