//! `grep`. GNU의 기본(BRE)·확장(ERE) 정규식을 `regex` crate 문법으로 옮겨 쓴다.
//! `regex`는 되돌아가기가 없어 어떤 패턴도 입력 길이에 비례해 끝난다.
use regex::{Regex, RegexBuilder};

use crate::backref::{self, Re};
use crate::cmds::{CmdOut, errline};
use crate::glob::matches as name_matches;
use crate::opts::{Opts, getopt};
use crate::session::Session;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Syntax {
    Basic,
    Extended,
    Fixed,
    Perl,
}

const BACKREF: &str = "이 실습의 grep은 \\1 같은 되돌려 참조를 지원하지 않아요.";
const UNMATCHED_BRACKET: &str = "Unmatched [, [^, [:, [., or [=";

fn class_char(c: char, out: &mut String) {
    if "\\[]^-&~".contains(c) {
        out.push('\\');
    }
    out.push(c);
}

/// `[…]` 하나를 옮기고 닫는 `]` 다음 위치를 돌려준다.
fn bracket(p: &[char], open: usize, out: &mut String) -> Result<usize, &'static str> {
    let mut i = open + 1;
    out.push('[');
    if p.get(i) == Some(&'^') {
        out.push('^');
        i += 1;
    }
    let first = i;
    // GNU는 `[`나 `[^`로 끝난 패턴을 다른 문구로 알린다.
    if i == p.len() {
        return Err("Invalid regular expression");
    }
    loop {
        let &c = p.get(i).ok_or(UNMATCHED_BRACKET)?;
        if c == ']' && i > first {
            // `[:digit:]`를 바깥 대괄호 없이 쓴 흔한 실수.
            if i > first + 1 && p[first] == ':' && p[i - 1] == ':' {
                return Err("character class syntax is [[:space:]], not [:space:]");
            }
            out.push(']');
            return Ok(i + 1);
        }
        match (c, p.get(i + 1)) {
            ('[', Some(&kind @ (':' | '=' | '.'))) => {
                let end = (i + 2..p.len().saturating_sub(1))
                    .find(|&e| p[e] == kind && p[e + 1] == ']')
                    .ok_or(UNMATCHED_BRACKET)?;
                let name: String = p[i + 2..end].iter().collect();
                if kind == ':' {
                    const NAMES: &str =
                        "alnum alpha blank cntrl digit graph lower print punct space upper xdigit";
                    if !NAMES.split(' ').any(|n| n == name) {
                        return Err("Invalid character class name");
                    }
                    out.push_str(&format!("[:{name}:]"));
                } else {
                    name.chars().for_each(|c| class_char(c, out));
                }
                i = end + 2;
            }
            (_, Some('-')) if p.get(i + 2).is_some_and(|&to| to != ']') => {
                let to = p[i + 2];
                if c > to {
                    return Err("Invalid range end");
                }
                class_char(c, out);
                out.push('-');
                class_char(to, out);
                i += 3;
            }
            _ => {
                class_char(c, out);
                i += 1;
            }
        }
    }
}

/// `n`, `n,`, `,m`, `n,m` 꼴의 반복 횟수.
fn interval(body: &str) -> Option<String> {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    match body.split_once(',') {
        None => number(body).then(|| format!("{{{body}}}")),
        Some(("", m)) if number(m) => Some(format!("{{0,{m}}}")),
        Some((n, m)) => (number(n) && (m.is_empty() || number(m))).then(|| format!("{{{body}}}")),
    }
}

/// 오류는 GNU grep의 영어 문구.
fn translate(pattern: &str, syntax: Syntax) -> Result<String, &'static str> {
    translate_with(pattern, syntax, false)
}

/// `backref`면 `\1`을 그대로 남긴다(`backref::compile`이 읽는다).
fn translate_with(pattern: &str, syntax: Syntax, backref: bool) -> Result<String, &'static str> {
    match syntax {
        Syntax::Fixed => return Ok(regex::escape(pattern)),
        Syntax::Perl => return Ok(pattern.to_string()),
        Syntax::Basic | Syntax::Extended => {}
    }
    let ere = syntax == Syntax::Extended;
    let p: Vec<char> = pattern.chars().collect();
    let literal = |c: char| regex::escape(c.encode_utf8(&mut [0; 4]));
    let (mut out, mut i, mut depth) = (String::new(), 0, 0);
    // 반복할 앞 글자가 없는 자리: 맨 앞, `(`, `|`, `^` 뒤.
    let mut start = true;
    while i < p.len() {
        let c = p[i];
        let at_start = std::mem::replace(&mut start, false);
        // BRE는 `\(`, ERE는 `(`가 특별한 뜻이다.
        let (special, c, len) = if c == '\\' {
            let &n = p.get(i + 1).ok_or("Trailing backslash")?;
            if "(){}|+?".contains(n) {
                (!ere, n, 2)
            } else {
                match n {
                    'w' | 'W' | 's' | 'S' | 'b' | 'B' | '<' | '>' => {
                        out.push('\\');
                        out.push(n);
                    }
                    '1'..='9' if backref => {
                        out.push('\\');
                        out.push(n);
                    }
                    '1'..='9' => return Err(BACKREF),
                    _ => out.push_str(&literal(n)),
                }
                i += 2;
                continue;
            }
        } else {
            (ere || !"(){}|+?".contains(c), c, 1)
        };
        i += len;
        match c {
            '[' if len == 1 => i = bracket(&p, i - 1, &mut out)?,
            '.' if len == 1 => out.push('.'),
            '*' if len == 1 && !at_start => out.push('*'),
            '^' if len == 1 && (ere || at_start) => {
                out.push('^');
                start = true;
            }
            '$' if len == 1
                && (ere
                    || i == p.len()
                    || p[i..].starts_with(&['\\', ')'])
                    || p[i..].starts_with(&['\\', '|'])) =>
            {
                out.push('$');
            }
            '(' if special => {
                out.push('(');
                depth += 1;
                start = true;
            }
            ')' if special && depth > 0 => {
                out.push(')');
                depth -= 1;
            }
            ')' if special && !ere => return Err("Unmatched ) or \\)"),
            '|' if special => {
                out.push('|');
                start = true;
            }
            '+' | '?' if special && !at_start => out.push(c),
            '{' if special && !at_start => {
                let close: &[char] = if ere { &['}'] } else { &['\\', '}'] };
                let end = (i..p.len()).find(|&e| p[e..].starts_with(close));
                let found = end.and_then(|e| {
                    let body: String = p[i..e].iter().collect();
                    Some((interval(&body)?, e + close.len()))
                });
                match found {
                    Some((repeat, next)) => {
                        out.push_str(&repeat);
                        i = next;
                    }
                    None if ere => out.push_str("\\{"),
                    None if end.is_none() => return Err("Unmatched \\{"),
                    None => return Err("Invalid content of \\{\\}"),
                }
            }
            c => out.push_str(&literal(c)),
        }
    }
    if depth > 0 {
        return Err("Unmatched ( or \\(");
    }
    Ok(out)
}

fn build(patterns: &[&str], syntax: Syntax, ci: bool, whole: bool) -> Result<Re, String> {
    let fail = |en: &str| {
        format!("grep: {en}\n  → 정규식을 확인해 주세요. 글자 그대로 찾으려면 grep -F 를 쓰세요.\n")
    };
    let parts = patterns
        .iter()
        .flat_map(|p| p.split('\n'))
        .map(|p| translate_with(p, syntax, true).map(|r| format!("(?:{r})")))
        .collect::<Result<Vec<_>, _>>()
        .map_err(fail)?;
    let mut joined = parts.join("|");
    if whole {
        joined = format!("^(?:{joined})$");
    }
    let backref = !matches!(syntax, Syntax::Fixed | Syntax::Perl)
        && patterns
            .iter()
            .any(|p| translate(p, syntax) == Err(BACKREF));
    if backref {
        return backref::compile(&joined, ci).map(Re::Back).map_err(fail);
    }
    RegexBuilder::new(&joined)
        .case_insensitive(ci)
        .size_limit(1 << 20)
        .build()
        .map(Re::Fast)
        .map_err(|_| {
            if syntax == Syntax::Perl {
                fail("이 Perl 정규식은 읽을 수 없어요(앞뒤 보기와 \\1 은 지원하지 않아요)")
            } else {
                fail("Invalid regular expression")
            }
        })
}

/// `sed`의 정규식 하나. `\1`도 된다.
pub(crate) fn compile_sed(pattern: &str, ere: bool, ci: bool) -> Result<Re, &'static str> {
    let syntax = if ere { Syntax::Extended } else { Syntax::Basic };
    match compile(pattern, ere, ci) {
        Err(BACKREF) => backref::compile(&translate_with(pattern, syntax, true)?, ci).map(Re::Back),
        found => found.map(Re::Fast),
    }
}

/// `awk`의 정규식 하나. 오류는 GNU의 영어 문구.
pub(crate) fn compile(pattern: &str, ere: bool, ci: bool) -> Result<Regex, &'static str> {
    let syntax = if ere { Syntax::Extended } else { Syntax::Basic };
    RegexBuilder::new(&translate(pattern, syntax)?)
        .case_insensitive(ci)
        .size_limit(1 << 20)
        .build()
        .map_err(|_| "Invalid regular expression")
}

/// 줄에서 맞은 바이트 범위들(겹치지 않게 왼쪽부터).
fn find(re: &Re, line: &str, word: bool) -> Vec<(usize, usize)> {
    let is_word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let after = |i: usize| i + line[i..].chars().next().map_or(1, char::len_utf8);
    let (mut found, mut at) = (Vec::new(), 0);
    while at <= line.len() {
        let Some(m) = re.find_at(line, at) else {
            break;
        };
        let (start, end) = m;
        let whole = !word
            || !(is_word(line[..start].chars().next_back()) || is_word(line[end..].chars().next()));
        if whole {
            found.push((start, end));
        }
        at = if whole && end > start {
            end
        } else {
            after(start)
        };
    }
    found
}

const LONG: &[(&str, char)] = &[
    ("extended-regexp", 'E'),
    ("fixed-strings", 'F'),
    ("basic-regexp", 'G'),
    ("perl-regexp", 'P'),
    ("ignore-case", 'i'),
    ("invert-match", 'v'),
    ("line-number", 'n'),
    ("count", 'c'),
    ("word-regexp", 'w'),
    ("line-regexp", 'x'),
    ("only-matching", 'o'),
    ("files-with-matches", 'l'),
    ("files-without-match", 'L'),
    ("no-filename", 'h'),
    ("with-filename", 'H'),
    ("quiet", 'q'),
    ("silent", 'q'),
    ("no-messages", 's'),
    ("recursive", 'r'),
    ("dereference-recursive", 'R'),
    ("regexp", 'e'),
    ("after-context", 'A'),
    ("before-context", 'B'),
    ("context", 'C'),
    ("max-count", 'm'),
    ("color", '\x01'),
    ("colour", '\x01'),
    ("include", '\x02'),
    ("exclude", '\x03'),
    ("exclude-dir", '\x04'),
];

/// (앞, 뒤, 최대 일치 수). 문맥 옵션이 없으면 앞뒤는 `None`.
type Numbers = (Option<usize>, Option<usize>, usize);

fn numbers(opts: &Opts) -> Result<Numbers, String> {
    let number = |c: char, what: &str| match opts.value(c) {
        None => Ok(None),
        Some(v) => v.parse::<usize>().map(Some).map_err(|_| {
            format!("grep: {v}: invalid {what}\n  → -{c} 뒤에는 숫자를 적어 주세요. 예: -{c} 2\n")
        }),
    };
    let around = number('C', "context length argument")?;
    let before = number('B', "context length argument")?.or(around);
    let after = number('A', "context length argument")?.or(around);
    let max = number('m', "max count")?.unwrap_or(usize::MAX);
    Ok((before, after, max))
}

impl Session {
    /// `grep -r`의 입력: 폴더는 속의 파일 전부로 바꾼다.
    fn tree_inputs(&self, ops: &[String], opts: &Opts, err: &mut String) -> Vec<(String, String)> {
        let cred = self.cred();
        let here = [".".to_string()];
        // 대상을 안 적으면 지금 폴더이고, 이름 앞에 `./`를 붙이지 않는다.
        let (ops, bare) = if ops.is_empty() {
            (&here[..], true)
        } else {
            (ops, false)
        };
        let like = |flag: char, name: &str| {
            opts.values(flag).any(|p| {
                let pattern: Vec<_> = p.chars().map(|c| (c, "*?[".contains(c))).collect();
                name_matches(&pattern, name)
            })
        };
        let mut v = Vec::new();
        for op in ops {
            let found = match self.path(op) {
                Ok(p) => self.walk("grep", op, p, err),
                Err(e) => {
                    err.push_str(&errline("grep", op, &e));
                    continue;
                }
            };
            for (name, p, dir) in found {
                let mut parts = name.rsplit('/');
                let base = parts.next().unwrap_or_default();
                // grep -r은 속에서 만난 링크를 따라가지 않는다.
                let skip = name != *op
                    && self
                        .fs
                        .lget(&p, &cred)
                        .is_ok_and(|n| !n.is_dir() && !n.is_file());
                if dir
                    || skip
                    || like('\x03', base)
                    || parts.any(|d| like('\x04', d))
                    || (opts.value('\x02').is_some() && !like('\x02', base))
                {
                    continue;
                }
                match self.fs.read(&p, &cred) {
                    Ok(t) => {
                        let name = match name.strip_prefix("./") {
                            Some(rest) if bare => rest.to_string(),
                            _ => name,
                        };
                        v.push((name, t.to_string()));
                    }
                    Err(e) => err.push_str(&errline("grep", &name, &e)),
                }
            }
        }
        v
    }

    pub(crate) fn cmd_grep(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        // `-3`은 `-C 3`이다.
        let args: Vec<String> = args
            .iter()
            .map(|a| match a.strip_prefix('-') {
                Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => {
                    format!("-C{n}")
                }
                _ => a.clone(),
            })
            .collect();
        let mut opts = match getopt(
            "grep",
            &args,
            "EFGPivncwxolLhHqsrR\x01",
            "eABCm\x02\x03\x04",
            LONG,
        ) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let given: Vec<String> = opts.values('e').map(str::to_string).collect();
        let patterns = if !given.is_empty() {
            given
        } else if !opts.rest.is_empty() {
            vec![opts.rest.remove(0)]
        } else {
            return CmdOut::fail(
                "Usage: grep [OPTION]... PATTERNS [FILE]...\n  → 찾을 글자를 적어 주세요. 예: grep Failed auth.log\n".into(),
                2,
            );
        };
        let syntax = match opts.last("GEFP") {
            Some('E') => Syntax::Extended,
            Some('F') => Syntax::Fixed,
            Some('P') => Syntax::Perl,
            _ => Syntax::Basic,
        };
        let patterns: Vec<&str> = patterns.iter().map(String::as_str).collect();
        let re = match build(&patterns, syntax, opts.has('i'), opts.has('x')) {
            Ok(re) => re,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let (before, after, max) = match numbers(&opts) {
            Ok(n) => n,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let files = &opts.rest;
        let has = |c: char| opts.has(c);
        let recursive = has('r') || has('R');
        let mut err = String::new();
        let inputs = if recursive && (!files.is_empty() || stdin.is_none()) {
            self.tree_inputs(files, &opts, &mut err)
        } else {
            match self.inputs("grep", files, stdin, &mut err) {
                Ok(i) => i,
                Err(e) => return CmdOut::fail(e, 2),
            }
        };
        // -r로 파일 하나를 콕 집었을 때만 이름을 붙이지 않는다.
        let from_dir = recursive
            && inputs
                .first()
                .is_some_and(|(name, _)| files.first() != Some(name));
        let named = match opts.last("hH") {
            Some('H') => true,
            Some(_) => false,
            None => files.len() > 1 || from_dir,
        };
        let context = before.is_some() || after.is_some();
        let (mut out, mut any, mut printed) = (String::new(), false, false);
        for (name, text) in &inputs {
            let name = match name.as_str() {
                "" | "-" => "(standard input)",
                n => n,
            };
            let lines: Vec<&str> = text.lines().collect();
            let mut picked = vec![false; lines.len()];
            let mut count = 0;
            for (i, line) in lines.iter().enumerate() {
                if count >= max {
                    break;
                }
                if find(&re, line, has('w')).is_empty() == has('v') {
                    picked[i] = true;
                    count += 1;
                }
            }
            any |= count > 0;
            if has('q') {
                if any {
                    break;
                }
                continue;
            }
            if has('l') || has('L') {
                if (count > 0) == has('l') {
                    out.push_str(&format!("{name}\n"));
                }
                continue;
            }
            if has('c') {
                if named {
                    out.push_str(&format!("{name}:"));
                }
                out.push_str(&format!("{count}\n"));
                continue;
            }
            let mut shown = picked.clone();
            for (i, _) in picked.iter().enumerate().filter(|(_, p)| **p) {
                let from = i.saturating_sub(before.unwrap_or(0));
                let to = i.saturating_add(after.unwrap_or(0)).min(lines.len() - 1);
                shown[from..=to].fill(true);
            }
            let mut last = None;
            for (i, line) in lines.iter().enumerate().filter(|(i, _)| shown[*i]) {
                // 떨어진 묶음 사이에는 `--`.
                if context && printed && last.is_none_or(|l| l + 1 != i) {
                    out.push_str("--\n");
                }
                (last, printed) = (Some(i), true);
                let sep = if picked[i] { ':' } else { '-' };
                let mut prefix = String::new();
                if named {
                    prefix = format!("{name}{sep}");
                }
                if has('n') {
                    prefix.push_str(&format!("{}{sep}", i + 1));
                }
                if !has('o') {
                    out.push_str(&format!("{prefix}{line}\n"));
                } else if !has('v') {
                    for (from, to) in find(&re, line, has('w')) {
                        if from < to {
                            out.push_str(&format!("{prefix}{}\n", &line[from..to]));
                        }
                    }
                }
                if out.len() > self.limits.max_output {
                    break;
                }
            }
            if out.len() > self.limits.max_output {
                break;
            }
        }
        let code = if has('q') && any {
            0
        } else if !err.is_empty() {
            2
        } else {
            i32::from(!any)
        };
        // `-s`는 오류 글만 숨기고 종료 코드는 남긴다.
        if has('s') {
            err.clear();
        }
        CmdOut {
            out,
            err,
            code,
            clear: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_gnu_syntax() {
        let hits = |p: &str, syntax, line: &str| {
            find(&build(&[p], syntax, false, false).unwrap(), line, false)
                .iter()
                .map(|&(a, b)| line[a..b].to_string())
                .collect::<Vec<_>>()
        };
        use Syntax::{Basic, Extended};
        for (pattern, syntax, line, want) in [
            ("a+b", Basic, "aab a+b", "a+b"),
            (r"a\+b", Basic, "aab", "aab"),
            ("a+b", Extended, "aab", "aab"),
            (r"x\|y", Basic, "xyz", "x y"),
            ("x|y", Extended, "xyz", "x y"),
            ("(ab){2}", Extended, "ababab", "abab"),
            (r"\(ab\)\{2\}", Basic, "ababab", "abab"),
            ("f(x)", Basic, "f(x)", "f(x)"),
            ("*a", Basic, "*a", "*a"),
            ("a^b$c", Basic, "a^b$c", "a^b$c"),
            (r"[0-9]\{1,3\}\.[0-9]*", Basic, "ip 10.25", "10.25"),
            ("[[:digit:]]+", Extended, "a12b", "12"),
            (r"[\.]", Basic, r"a\b.", r"\ ."),
            ("[]a]+", Extended, "x]a]", "]a]"),
            (r"\bcat\b", Extended, "concat cat", "cat"),
            ("a{x", Extended, "a{x", "a{x"),
        ] {
            assert_eq!(hits(pattern, syntax, line).join(" "), want, "{pattern}");
        }
        for (pattern, syntax, message) in [
            ("[", Basic, "Invalid regular expression"),
            ("[a", Basic, UNMATCHED_BRACKET),
            (r"\(", Basic, r"Unmatched ( or \("),
            ("(", Extended, r"Unmatched ( or \("),
            (r"a\", Basic, "Trailing backslash"),
            (r"\(a\)\1", Basic, BACKREF),
            ("[z-a]", Basic, "Invalid range end"),
        ] {
            assert_eq!(translate(pattern, syntax), Err(message), "{pattern}");
        }
        assert!(build(&["a{1000}{1000}{1000}"], Extended, false, false).is_err());
    }
}
