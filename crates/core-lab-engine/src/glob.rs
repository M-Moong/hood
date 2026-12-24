//! 와일드카드 펼치기와 Tab 완성. 둘 다 가상 파일시스템의 이름만 읽는다.
use crate::cmds::COMMANDS;
use crate::parse::Pattern;
use crate::session::Session;
use crate::vfs::{self, Node};

/// Tab 한 번의 결과.
#[derive(Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Completion {
    /// 커서 자리에 넣을 글자.
    pub insert: String,
    /// 후보가 여럿일 때 보여 줄 이름.
    pub options: Vec<String>,
}

/// `[abc]`, `[a-z]`, `[!a]`가 `c`를 받는가와 `]` 다음 위치. 닫는 `]`가 없으면 `None`.
fn class(pattern: &[(char, bool)], open: usize, c: char) -> Option<(bool, usize)> {
    let mut i = open + 1;
    let negated = matches!(pattern.get(i), Some(('!' | '^', _)));
    i += usize::from(negated);
    let (mut hit, mut first) = (false, true);
    loop {
        let &(from, _) = pattern.get(i)?;
        if from == ']' && !first {
            return Some((hit != negated, i + 1));
        }
        first = false;
        match (pattern.get(i + 1), pattern.get(i + 2)) {
            (Some(('-', _)), Some(&(to, _))) if to != ']' => {
                hit |= (from..=to).contains(&c);
                i += 3;
            }
            _ => {
                hit |= from == c;
                i += 1;
            }
        }
    }
}

/// `*`는 아무 글자열, `?`는 글자 하나. 되돌아가기는 마지막 `*` 하나만 해서 지수 시간이 없다.
pub(crate) fn matches(pattern: &[(char, bool)], name: &str) -> bool {
    let name: Vec<char> = name.chars().collect();
    let (mut p, mut n, mut star) = (0, 0, None);
    while n < name.len() {
        if pattern.get(p) == Some(&('*', true)) {
            star = Some((p, n));
            p += 1;
            continue;
        }
        let next = match pattern.get(p) {
            Some(('?', true)) => Some(p + 1),
            Some(('[', true)) => match class(pattern, p, name[n]) {
                Some((hit, end)) => hit.then_some(end),
                None => (name[n] == '[').then_some(p + 1),
            },
            Some(&(c, _)) => (c == name[n]).then_some(p + 1),
            None => None,
        };
        match next {
            Some(next) => (p, n) = (next, n + 1),
            None => {
                let Some((sp, sn)) = star else {
                    return false;
                };
                (p, n, star) = (sp + 1, sn + 1, Some((sp, sn + 1)));
            }
        }
    }
    pattern[p..].iter().all(|&c| c == ('*', true))
}

impl Session {
    fn node(&self, path: &str) -> Option<&Node> {
        let p = vfs::normalize(&self.cwd, path, self.limits.max_depth).ok()?;
        self.fs.get(&p, &self.acc.cred(self.uid)).ok()
    }

    /// `dir` 안의 이름. 숨김 파일은 `hidden`일 때만. 읽을 수 없으면 비어 있다.
    fn names(&self, dir: &str, hidden: bool) -> Vec<(String, bool)> {
        let dir = if dir.is_empty() { "." } else { dir };
        let Ok(p) = vfs::normalize(&self.cwd, dir, self.limits.max_depth) else {
            return Vec::new();
        };
        let Ok(kids) = self.fs.list(&p, &self.acc.cred(self.uid)) else {
            return Vec::new();
        };
        kids.iter()
            .filter(|(n, _)| hidden || !n.starts_with('.'))
            .map(|(n, node)| {
                let dir = node.is_dir()
                    || (!node.is_file()
                        && self
                            .fs
                            .get(
                                &[p.clone(), vec![n.clone()]].concat(),
                                &self.acc.cred(self.uid),
                            )
                            .is_ok_and(Node::is_dir));
                (n.clone(), dir)
            })
            .collect()
    }

    /// 패턴에 맞는 경로. 적은 모양(상대·절대, 끝의 `/`)을 지킨다.
    pub(crate) fn glob(&self, pattern: &Pattern) -> Vec<String> {
        let parts: Vec<_> = pattern.split(|c| c.0 == '/').collect();
        let mut found = vec![String::new()];
        for (i, part) in parts.iter().enumerate() {
            let sep = if i + 1 < parts.len() { "/" } else { "" };
            let text: String = part.iter().map(|c| c.0).collect();
            let wild = part.iter().any(|c| c.1);
            let mut next = Vec::new();
            for base in &found {
                if !wild {
                    next.push(format!("{base}{text}{sep}"));
                    continue;
                }
                for (name, dir) in self.names(base, text.starts_with('.')) {
                    if matches(part, &name) && (dir || sep.is_empty()) {
                        next.push(format!("{base}{name}{sep}"));
                    }
                }
            }
            // `*/../*/../*`처럼 곱으로 불어나는 패턴의 상한.
            next.truncate(4096);
            found = next;
        }
        found.retain(|p| {
            self.node(p)
                .is_some_and(|n| !p.ends_with('/') || n.is_dir())
        });
        found
    }

    /// `before`(커서 앞의 글)의 마지막 낱말을 명령 이름이나 파일 경로로 완성한다.
    pub fn complete(&self, before: &str) -> Completion {
        if before.len() > self.limits.max_line {
            return Completion::default();
        }
        // 마지막 낱말(따옴표를 벗긴 값), 열린 따옴표, 명령 자리인가.
        let (mut word, mut quote, mut command, mut in_word) = (String::new(), None, true, false);
        let mut tilde = false;
        let mut chars = before.chars().peekable();
        while let Some(c) = chars.next() {
            if let Some(q) = quote {
                match c {
                    c if c == q => quote = None,
                    '\\' if q == '"' && matches!(chars.peek(), Some('"' | '\\')) => {
                        word.extend(chars.next());
                    }
                    c => word.push(c),
                }
                continue;
            }
            match c {
                ' ' | '\t' | '|' | ';' | '&' | '>' | '<' => {
                    if in_word {
                        // `sudo ` 뒤도 명령 자리다.
                        command = command && word == "sudo";
                    }
                    match c {
                        '|' | ';' | '&' => command = true,
                        '>' | '<' => command = false,
                        _ => {}
                    }
                    word.clear();
                    (in_word, tilde) = (false, false);
                    continue;
                }
                '\'' | '"' => quote = Some(c),
                '\\' => word.extend(chars.next()),
                c => {
                    tilde |= c == '~' && !in_word;
                    word.push(c);
                }
            }
            in_word = true;
        }

        let (dir, prefix) = match word.rfind('/') {
            Some(i) => word.split_at(i + 1),
            None => ("", word.as_str()),
        };
        let found: Vec<(String, bool)> = if command && dir.is_empty() {
            if prefix.is_empty() {
                return Completion::default();
            }
            let curl = (!self.http.is_empty()).then_some(&"curl");
            let sqlite = self.sqlite.is_some().then_some(&"sqlite3");
            let net: &[&str] = if self.net.is_some() {
                crate::net::COMMANDS
            } else {
                &[]
            };
            COMMANDS
                .iter()
                .chain(curl)
                .chain(sqlite)
                .chain(net)
                .map(|c| (c.to_string(), false))
                .collect()
        } else {
            let dir = match dir.strip_prefix("~/") {
                Some(rest) if tilde => format!("{}/{rest}", vfs::display(&self.home)),
                _ => dir.to_string(),
            };
            self.names(&dir, prefix.starts_with('.'))
        };
        let mut found: Vec<_> = found
            .into_iter()
            .filter(|(n, _)| n.starts_with(prefix))
            .collect();
        found.sort();
        let Some(((first, is_dir), rest)) = found.split_first() else {
            return Completion::default();
        };
        let common = rest.iter().fold(first.as_str(), |common, (n, _)| {
            let end = common
                .char_indices()
                .zip(n.chars())
                .find(|((_, a), b)| a != b)
                .map_or(common.len().min(n.len()), |((i, _), _)| i);
            &common[..end]
        });
        let special = match quote {
            Some('\'') => "",
            Some(_) => "\"\\",
            None => " '\"\\|<>&;()$`*?[]{}#!",
        };
        let mut insert = String::new();
        for c in common[prefix.len()..].chars() {
            if special.contains(c) {
                insert.push('\\');
            }
            insert.push(c);
        }
        let mut options = Vec::new();
        if !rest.is_empty() {
            options = found
                .iter()
                .map(|(n, dir)| format!("{n}{}", if *dir { "/" } else { "" }))
                .collect();
        } else if *is_dir {
            insert.push('/');
        } else {
            insert.extend(quote);
            insert.push(' ');
        }
        Completion { insert, options }
    }
}
