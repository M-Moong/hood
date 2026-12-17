//! 와일드카드 펼치기와 Tab 완성. 둘 다 가상 파일시스템의 이름만 읽는다.
use crate::cmds::COMMANDS;
use crate::parse::{Pattern, Stage};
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

/// `*`는 아무 글자열, `?`는 글자 하나. 되돌아가기는 마지막 `*` 하나만 해서 지수 시간이 없다.
fn matches(pattern: &[(char, bool)], name: &str) -> bool {
    let name: Vec<char> = name.chars().collect();
    let (mut p, mut n, mut star) = (0, 0, None);
    while n < name.len() {
        match pattern.get(p) {
            Some(('*', true)) => {
                star = Some((p, n));
                p += 1;
            }
            Some(&(c, wild)) if c == name[n] || (wild && c == '?') => {
                p += 1;
                n += 1;
            }
            _ => {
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
            .map(|(n, node)| (n.clone(), node.is_dir()))
            .collect()
    }

    /// 패턴에 맞는 경로. 적은 모양(상대·절대, 끝의 `/`)을 지킨다.
    fn glob(&self, pattern: &Pattern) -> Vec<String> {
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
            found = next;
        }
        found.retain(|p| {
            self.node(p)
                .is_some_and(|n| !p.ends_with('/') || n.is_dir())
        });
        found
    }

    /// 한 단계의 낱말을 펼친다. 맞는 파일이 없으면 안내 문장이 오류다(`echo`는 bash처럼 글자 그대로).
    pub(crate) fn expand(&self, stage: &Stage) -> Result<Vec<String>, String> {
        let mut words = Vec::new();
        for (i, word) in stage.words.iter().enumerate() {
            let Some((_, pattern)) = stage.globs.iter().find(|g| g.0 == i) else {
                words.push(word.clone());
                continue;
            };
            let found = self.glob(pattern);
            if found.is_empty() {
                // `echo hi?`처럼 문장으로, `curl hood.lab/search?q=a`처럼 주소로 치는 일이 흔하다.
                if words.first().is_some_and(|w| w == "echo" || w == "curl") {
                    words.push(word.clone());
                    continue;
                }
                return Err(format!(
                    "bash: no matches found: {word}\n  → 패턴에 맞는 파일이 없어요. ls로 이름을 확인해 보세요. *, ?를 글자 그대로 쓰려면 따옴표로 감싸세요.\n"
                ));
            }
            words.extend(found);
        }
        Ok(words)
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
                ' ' | '\t' | '|' | ';' | '&' | '>' => {
                    if in_word {
                        command = false;
                    }
                    match c {
                        '|' | ';' | '&' => command = true,
                        '>' => command = false,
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
            COMMANDS
                .iter()
                .chain(curl)
                .chain(sqlite)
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
            None => " '\"\\|<>&;()$`*?",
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
