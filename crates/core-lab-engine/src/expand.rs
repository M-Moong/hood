//! 낱말 펼치기: 변수, 명령 치환, 낱말 나누기, 와일드카드, 그리고 `!!` 기록 불러오기.
//! 값은 모두 세션 안의 것이다. 실제 환경 변수는 읽지 않는다.
use crate::parse::{Part, Pattern, Word};
use crate::session::Session;
use crate::vfs;

/// 한 명령이 받을 수 있는 인자 수의 상한.
const MAX_ARGS: usize = 4096;

#[derive(Debug, Clone)]
pub struct Var {
    pub value: String,
    pub exported: bool,
}

fn too_long() -> String {
    "bash: Argument list too long\n  → 펼친 결과가 너무 커요. 범위를 줄여 주세요.\n".into()
}

impl Session {
    /// 변수 값. 없으면 빈 글.
    pub(crate) fn var(&self, name: &str) -> String {
        match name {
            "?" => self.status.to_string(),
            "#" => "0".into(),
            "0" => "bash".into(),
            "$" => "1000".into(),
            "PWD" => vfs::display(&self.cwd),
            "OLDPWD" => self.prev.as_deref().map(vfs::display).unwrap_or_default(),
            _ => self
                .vars
                .get(name)
                .map(|v| v.value.clone())
                .unwrap_or_default(),
        }
    }

    fn home_of(&self, user: &str) -> String {
        match user {
            "" => self.var("HOME"),
            "root" => "/root".into(),
            u if self.acc.uid(u).is_some() => format!("/home/{u}"),
            u => format!("~{u}"),
        }
    }

    /// 조각 하나의 (값, 따옴표 안인가).
    fn part(&mut self, part: &Part) -> (String, bool) {
        match part {
            Part::Text { text, quoted } => (text.clone(), *quoted),
            Part::Home(user) => (self.home_of(user), true),
            Part::Var {
                name,
                quoted,
                length,
            } => {
                let v = self.var(name);
                let v = if *length {
                    v.chars().count().to_string()
                } else {
                    v
                };
                (v, *quoted)
            }
            Part::Sub { list, quoted } => (self.substitute(list), *quoted),
        }
    }

    /// 낱말 나누기와 와일드카드 없이 한 글로 편다(대입, `<<<`).
    pub(crate) fn expand_one(&mut self, word: &Word) -> Result<String, String> {
        let mut out = String::new();
        for p in word {
            out.push_str(&self.part(p).0);
            if out.len() > self.limits.max_output {
                return Err(too_long());
            }
        }
        Ok(out)
    }

    /// bash 순서대로: 변수·치환 → 빈칸에서 나누기 → 와일드카드. 맞는 파일이 없으면 글자 그대로다.
    pub(crate) fn expand(&mut self, words: &[Word]) -> Result<Vec<String>, String> {
        let mut out: Vec<String> = Vec::new();
        let mut size = 0;
        for word in words {
            // `export a=$x`의 인자는 대입처럼 나누지 않는다.
            if out.first().is_some_and(|c| c == "export")
                && matches!(word.first(), Some(Part::Text { text, quoted: false }) if text.contains('='))
            {
                out.push(self.expand_one(word)?);
                continue;
            }
            let mut fields: Vec<Pattern> = Vec::new();
            let (mut cur, mut has) = (Pattern::new(), false);
            for part in word {
                let plain = matches!(part, Part::Text { .. });
                let (value, quoted) = self.part(part);
                size += value.len();
                if size > self.limits.max_output {
                    return Err(too_long());
                }
                if quoted {
                    cur.extend(value.chars().map(|c| (c, false)));
                    has = true;
                    continue;
                }
                for c in value.chars() {
                    if !plain && matches!(c, ' ' | '\t' | '\n') {
                        if has {
                            fields.push(std::mem::take(&mut cur));
                            has = false;
                        }
                        continue;
                    }
                    cur.push((c, matches!(c, '*' | '?' | '[')));
                    has = true;
                }
            }
            if has {
                fields.push(cur);
            }
            for field in fields {
                let found = if field.iter().any(|c| c.1) {
                    self.glob(&field)
                } else {
                    Vec::new()
                };
                if found.is_empty() {
                    out.push(field.iter().map(|c| c.0).collect());
                } else {
                    out.extend(found);
                }
                if out.len() > MAX_ARGS {
                    return Err(too_long());
                }
            }
        }
        Ok(out)
    }

    /// `!!`, `!$`, `!N`, `!-N`, `!앞글자`. 바뀐 것이 없으면 `None`.
    pub(crate) fn recall(&self, line: &str) -> Result<Option<String>, String> {
        let chars: Vec<char> = line.chars().collect();
        let (mut out, mut changed, mut i) = (String::new(), false, 0);
        let (mut single, mut double) = (false, false);
        while i < chars.len() {
            let c = chars[i];
            match c {
                '\\' if !single => {
                    out.push(c);
                    out.extend(chars.get(i + 1));
                    i += 2;
                    continue;
                }
                '\'' if !double => single = !single,
                '"' if !single => double = !double,
                // 주석 안의 `!`는 그대로다.
                '#' if !single && !double && (i == 0 || " \t".contains(chars[i - 1])) => {
                    out.extend(&chars[i..]);
                    break;
                }
                _ => {}
            }
            let literal = c != '!'
                || single
                || chars
                    .get(i + 1)
                    .is_none_or(|n| " \t=(\";|&<>)'\\".contains(*n))
                || (i > 0 && "[${".contains(chars[i - 1]));
            if literal {
                out.push(c);
                i += 1;
                continue;
            }
            let rest = &chars[i + 1..];
            let past = &self.history;
            let take = |n: usize| rest[..n].iter().collect::<String>();
            let (found, used) = match rest[0] {
                '!' => (past.last().cloned(), 1),
                '$' => (
                    past.last()
                        .and_then(|l| l.split_whitespace().last())
                        .map(str::to_string),
                    1,
                ),
                _ => {
                    let n = rest
                        .iter()
                        .position(|c| " \t;|&<>\"'!".contains(*c))
                        .unwrap_or(rest.len());
                    let word = take(n);
                    let found = match word.parse::<i64>() {
                        Ok(k) if k > 0 => (k as usize)
                            .checked_sub(self.history_dropped + 1)
                            .and_then(|k| past.get(k)),
                        Ok(k) => past
                            .len()
                            .checked_sub(k.unsigned_abs() as usize)
                            .and_then(|k| past.get(k)),
                        Err(_) => past.iter().rev().find(|l| l.starts_with(&word)),
                    };
                    (found.cloned(), n)
                }
            };
            let Some(found) = found else {
                return Err(format!(
                    "bash: !{}: event not found\n  → 그런 기록이 없어요. history로 확인해 보세요. !를 글자 그대로 쓰려면 작은따옴표로 감싸세요.\n",
                    take(used)
                ));
            };
            out.push_str(&found);
            changed = true;
            i += 1 + used;
            if out.len() > self.limits.max_line {
                break;
            }
        }
        Ok(changed.then_some(out))
    }
}
