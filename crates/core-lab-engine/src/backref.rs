//! `\1` 되돌려 참조가 든 `grep`·`sed` 패턴. `regex` crate에는 없어 작은 되돌아가기 엔진으로 맞춘다.
//! 되돌아가기는 폭발할 수 있어 시도 횟수와 반복 횟수에 상한이 있다.
use regex::{Regex, RegexBuilder};
use std::cell::Cell;

const MAX_STEPS: usize = 200_000;
/// 묶음 `( )`이 되풀이되는 횟수.
const MAX_GROUP_REPEATS: usize = 256;
/// 되돌아가기가 겹치는 깊이. 스택을 넘기지 않게.
const MAX_DEPTH: usize = 300;

/// 맞은 범위들. 0번은 전체.
pub(crate) type Caps = Vec<Option<(usize, usize)>>;

pub(crate) enum Re {
    Fast(Regex),
    Back(BackRe),
}

impl Re {
    pub fn captures_len(&self) -> usize {
        match self {
            Self::Fast(re) => re.captures_len(),
            Self::Back(re) => re.groups + 1,
        }
    }

    /// `at` 뒤에서 처음 맞는 범위.
    pub fn find_at(&self, text: &str, at: usize) -> Option<(usize, usize)> {
        match self {
            Self::Fast(re) => re.find_at(text, at).map(|m| (m.start(), m.end())),
            Self::Back(re) => re.captures_at(text, at)?[0],
        }
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.find_at(text, 0).is_some()
    }

    /// 겹치지 않는 모든 일치.
    pub fn all(&self, text: &str) -> Vec<Caps> {
        let re = match self {
            Self::Fast(re) => {
                return re
                    .captures_iter(text)
                    .map(|c| c.iter().map(|m| m.map(|m| (m.start(), m.end()))).collect())
                    .collect();
            }
            Self::Back(re) => re,
        };
        let (mut out, mut at, mut last_end) = (Vec::new(), 0, None);
        while at <= text.len() {
            let Some(caps) = re.captures_at(text, at) else {
                break;
            };
            let Some((from, to)) = caps[0] else { break };
            let next = to + text[to..].chars().next().map_or(1, char::len_utf8);
            if from == to {
                if last_end != Some(to) {
                    out.push(caps);
                }
                at = next;
            } else {
                out.push(caps);
                (at, last_end) = (to, Some(to));
            }
        }
        out
    }
}

enum Node {
    Char(char),
    /// 글자 하나에 맞는 것: `.`, `[…]`, `\w`.
    One(Regex),
    /// 자리에 맞는 것: `^`, `$`, `\b`.
    At(Regex),
    Group(Option<usize>, Vec<Vec<Node>>),
    Back(usize),
    Repeat(Box<Node>, usize, usize),
}

pub(crate) struct BackRe {
    alts: Vec<Vec<Node>>,
    groups: usize,
    ci: bool,
}

struct Parser<'a> {
    s: &'a [char],
    i: usize,
    groups: usize,
    ci: bool,
}

const INVALID: &str = "Invalid regular expression";

impl Parser<'_> {
    fn class(&self, pattern: &str) -> Result<Regex, &'static str> {
        RegexBuilder::new(pattern)
            .case_insensitive(self.ci)
            .size_limit(1 << 16)
            .build()
            .map_err(|_| INVALID)
    }

    fn alts(&mut self) -> Result<Vec<Vec<Node>>, &'static str> {
        let mut alts = vec![Vec::new()];
        while let Some(&c) = self.s.get(self.i) {
            if c == ')' {
                break;
            }
            self.i += 1;
            let seq: &mut Vec<Node> = alts.last_mut().ok_or(INVALID)?;
            let node = match c {
                '|' => {
                    alts.push(Vec::new());
                    continue;
                }
                '*' | '+' | '?' | '{' => {
                    let (min, max) = match c {
                        '*' => (0, usize::MAX),
                        '+' => (1, usize::MAX),
                        '?' => (0, 1),
                        _ => self.interval()?,
                    };
                    let node = seq.pop().ok_or(INVALID)?;
                    seq.push(Node::Repeat(Box::new(node), min, max));
                    continue;
                }
                '(' => {
                    let plain = self.s[self.i..].starts_with(&['?', ':']);
                    let index = if plain {
                        self.i += 2;
                        None
                    } else {
                        self.groups += 1;
                        Some(self.groups)
                    };
                    let inner = self.alts()?;
                    self.i += 1;
                    Node::Group(index, inner)
                }
                '^' | '$' => Node::At(self.class(&c.to_string())?),
                '.' => Node::One(self.class("^(?s:.)$")?),
                '[' => {
                    let from = self.i - 1;
                    let mut depth = 1;
                    while depth > 0 {
                        match self.s.get(self.i).ok_or(INVALID)? {
                            '\\' => self.i += 1,
                            '[' => depth += 1,
                            ']' => depth -= 1,
                            _ => {}
                        }
                        self.i += 1;
                    }
                    let text: String = self.s[from..self.i].iter().collect();
                    Node::One(self.class(&format!("^(?:{text})$"))?)
                }
                '\\' => {
                    let n = *self.s.get(self.i).ok_or(INVALID)?;
                    self.i += 1;
                    match n {
                        '1'..='9' => Node::Back(n as usize - '0' as usize),
                        'w' | 'W' | 's' | 'S' => Node::One(self.class(&format!("^\\{n}$"))?),
                        'b' | 'B' | '<' | '>' => Node::At(self.class(&format!("\\{n}"))?),
                        n => Node::Char(n),
                    }
                }
                c => Node::Char(c),
            };
            seq.push(node);
        }
        Ok(alts)
    }

    fn interval(&mut self) -> Result<(usize, usize), &'static str> {
        let end = self.i
            + self.s[self.i..]
                .iter()
                .position(|c| *c == '}')
                .ok_or(INVALID)?;
        let body: String = self.s[self.i..end].iter().collect();
        self.i = end + 1;
        let number = |t: &str| t.parse::<usize>().map_err(|_| INVALID);
        match body.split_once(',') {
            None => Ok((number(&body)?, number(&body)?)),
            Some((a, "")) => Ok((number(a)?, usize::MAX)),
            Some((a, b)) => Ok((if a.is_empty() { 0 } else { number(a)? }, number(b)?)),
        }
    }
}

/// `pattern`은 `grep`의 변환을 거친 글이다(`\1`만 그대로 남아 있다).
pub(crate) fn compile(pattern: &str, ci: bool) -> Result<BackRe, &'static str> {
    let s: Vec<char> = pattern.chars().collect();
    let mut p = Parser {
        s: &s,
        i: 0,
        groups: 0,
        ci,
    };
    let alts = p.alts()?;
    if p.i < s.len() {
        return Err(INVALID);
    }
    let highest = s
        .windows(2)
        .filter(|w| w[0] == '\\')
        .filter_map(|w| w[1].to_digit(10))
        .max();
    if highest.is_some_and(|n| n as usize > p.groups) {
        return Err("Invalid back reference");
    }
    Ok(BackRe {
        alts,
        groups: p.groups,
        ci,
    })
}

type Then<'a> = &'a dyn Fn(usize, &mut Caps) -> bool;

struct Run<'a> {
    text: &'a str,
    ci: bool,
    steps: Cell<usize>,
    depth: Cell<usize>,
}

impl Run<'_> {
    fn same(&self, a: char, b: char) -> bool {
        a == b || (self.ci && a.to_lowercase().eq(b.to_lowercase()))
    }

    /// 글자 하나짜리 노드가 `pos`에서 맞으면 다음 위치.
    fn one(&self, node: &Node, pos: usize) -> Option<usize> {
        let c = self.text[pos..].chars().next()?;
        let ok = match node {
            Node::Char(want) => self.same(*want, c),
            Node::One(re) => re.is_match(c.encode_utf8(&mut [0; 4])),
            _ => false,
        };
        ok.then_some(pos + c.len_utf8())
    }

    fn alts(&self, alts: &[Vec<Node>], pos: usize, caps: &mut Caps, k: Then) -> bool {
        alts.iter().any(|seq| self.seq(seq, pos, caps, k))
    }

    fn seq(&self, nodes: &[Node], pos: usize, caps: &mut Caps, k: Then) -> bool {
        self.steps.set(self.steps.get() + 1);
        if self.steps.get() > MAX_STEPS || self.depth.get() >= MAX_DEPTH {
            return false;
        }
        self.depth.set(self.depth.get() + 1);
        let found = self.node(nodes, pos, caps, k);
        self.depth.set(self.depth.get() - 1);
        found
    }

    fn node(&self, nodes: &[Node], pos: usize, caps: &mut Caps, k: Then) -> bool {
        let Some((node, rest)) = nodes.split_first() else {
            return k(pos, caps);
        };
        match node {
            Node::Char(_) | Node::One(_) => self
                .one(node, pos)
                .is_some_and(|next| self.seq(rest, next, caps, k)),
            Node::At(re) => {
                re.find_at(self.text, pos).is_some_and(|m| m.start() == pos)
                    && self.seq(rest, pos, caps, k)
            }
            Node::Back(n) => {
                let Some((from, to)) = caps.get(*n).copied().flatten() else {
                    return false;
                };
                let mut at = pos;
                for want in self.text[from..to].chars() {
                    match self.text[at..].chars().next() {
                        Some(c) if self.same(want, c) => at += c.len_utf8(),
                        _ => return false,
                    }
                }
                self.seq(rest, at, caps, k)
            }
            Node::Group(index, inner) => self.alts(inner, pos, caps, &|end, caps: &mut Caps| {
                let mut caps2 = caps.clone();
                if let Some(i) = index {
                    caps2[*i] = Some((pos, end));
                }
                self.seq(rest, end, &mut caps2, k)
            }),
            Node::Repeat(inner, min, max) => match &**inner {
                // 글자 하나의 반복은 깊어지지 않게 돌려서 센다.
                Node::Char(_) | Node::One(_) => {
                    let mut ends = vec![pos];
                    while ends.len() <= *max {
                        let Some(next) = self.one(inner, *ends.last().unwrap_or(&pos)) else {
                            break;
                        };
                        ends.push(next);
                    }
                    ends.iter()
                        .skip(*min)
                        .rev()
                        .any(|&end| self.seq(rest, end, caps, k))
                }
                _ => self.repeat(
                    inner,
                    *min,
                    (*max).min(MAX_GROUP_REPEATS),
                    pos,
                    caps,
                    &|end, caps: &mut Caps| self.seq(rest, end, caps, k),
                ),
            },
        }
    }

    fn repeat(
        &self,
        node: &Node,
        min: usize,
        max: usize,
        pos: usize,
        caps: &mut Caps,
        k: Then,
    ) -> bool {
        if max > 0
            && self.seq(
                std::slice::from_ref(node),
                pos,
                caps,
                &|end, caps: &mut Caps| {
                    end > pos && self.repeat(node, min.saturating_sub(1), max - 1, end, caps, k)
                },
            )
        {
            return true;
        }
        min == 0 && k(pos, caps)
    }
}

impl BackRe {
    fn captures_at(&self, text: &str, at: usize) -> Option<Caps> {
        let run = Run {
            text,
            ci: self.ci,
            steps: Cell::new(0),
            depth: Cell::new(0),
        };
        let starts = (at..=text.len()).filter(|i| text.is_char_boundary(*i));
        for start in starts {
            let found = Cell::new(None);
            let result = std::cell::RefCell::new(Vec::new());
            let mut caps: Caps = vec![None; self.groups + 1];
            let hit = run.alts(&self.alts, start, &mut caps, &|end, caps: &mut Caps| {
                found.set(Some(end));
                result.replace(caps.clone());
                true
            });
            if hit {
                let mut caps = result.into_inner();
                caps[0] = Some((start, found.get()?));
                return Some(caps);
            }
            if run.steps.get() > MAX_STEPS {
                return None;
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_back_references_and_gives_up_on_blowups() {
        let hit = |p: &str, t: &str| {
            let re = Re::Back(compile(p, false).unwrap());
            re.find_at(t, 0).map(|(a, b)| t[a..b].to_string())
        };
        assert_eq!(hit(r"(.)\1", "abccd").as_deref(), Some("cc"));
        assert_eq!(hit(r"^(a+)b\1$", "aabaa").as_deref(), Some("aabaa"));
        assert_eq!(hit(r"(ab|cd)-\1", "ab-cd cd-cd").as_deref(), Some("cd-cd"));
        assert_eq!(hit(r"(.)\1", "abc"), None);
        assert!(compile(r"(a)\2", false).is_err());
        let started = std::time::Instant::now();
        assert_eq!(hit(r"((a|a)*)*b\1", &"a".repeat(2000)), None);
        assert!(started.elapsed().as_secs() < 5);
    }
}
