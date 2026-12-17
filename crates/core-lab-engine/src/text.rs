//! 글을 읽고 바꾸는 명령: cat, echo, printf, head, tail, wc, sort, uniq, cut.
use std::cmp::Ordering;

use crate::cmds::{CmdOut, errline, write_errline};
use crate::opts::{Opts, getopt, unsupported_opt};
use crate::parse::unescape;
use crate::session::Session;

/// `-v`처럼 안 보이는 글자를 `^X`, `M-x`로.
fn visible(line: &str) -> String {
    let mut out = String::new();
    for b in line.bytes() {
        if b == b'\n' || b == b'\t' {
            out.push(char::from(b));
            continue;
        }
        if b >= 128 {
            out.push_str("M-");
        }
        match b & 127 {
            127 => out.push_str("^?"),
            c if c < 32 => {
                out.push('^');
                out.push(char::from(c + 64));
            }
            c => out.push(char::from(c)),
        }
    }
    out
}

/// `sort -n`의 값: 앞 공백 뒤의 `-`, 숫자, 소수점까지만 읽는다. 숫자가 없으면 0.
fn leading_number(line: &str) -> f64 {
    let s = line.trim_start_matches([' ', '\t']);
    let mut dot = false;
    let end = s
        .char_indices()
        .find(|&(i, c)| {
            let ok = c.is_ascii_digit()
                || (c == '-' && i == 0)
                || (c == '.' && !std::mem::replace(&mut dot, true));
            !ok
        })
        .map_or(s.len(), |(i, _)| i);
    // `+ 0.0`은 -0을 0과 같게 만든다.
    s[..end].parse::<f64>().unwrap_or(0.0) + 0.0
}

/// `sort -h`: 부호, 단위(K < M < G), 숫자 순.
fn human_number(line: &str) -> (i8, i8, f64) {
    let s = line.trim_start_matches([' ', '\t']);
    let n = leading_number(s);
    let unit = s
        .trim_start_matches(|c: char| c.is_ascii_digit() || c == '-' || c == '.')
        .chars()
        .next()
        .and_then(|c| "KMGTPE".find(c.to_ascii_uppercase()))
        .map_or(0, |i| i as i8 + 1);
    let sign = if n > 0.0 {
        1
    } else if n < 0.0 {
        -1
    } else {
        0
    };
    (sign, unit * sign, n)
}

/// `sort -V`: 숫자 덩어리는 값으로, 나머지는 글자로.
fn version_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    loop {
        match (a.first(), b.first()) {
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let take = |s: &mut &[u8]| {
                    let n = s.iter().take_while(|c| c.is_ascii_digit()).count();
                    let (digits, rest) = s.split_at(n);
                    *s = rest;
                    let zeros = digits.iter().take_while(|c| **c == b'0').count();
                    digits[zeros..].to_vec()
                };
                let (x, y) = (take(&mut a), take(&mut b));
                let order = x.len().cmp(&y.len()).then_with(|| x.cmp(&y));
                if order.is_ne() {
                    return order;
                }
            }
            (Some(x), Some(y)) if x == y => (a, b) = (&a[1..], &b[1..]),
            (x, y) => return x.cmp(&y),
        }
    }
}

#[derive(Default, Clone, Copy)]
struct SortKey {
    /// (칸, 글자). 칸은 1부터.
    from: (usize, usize),
    /// 글자가 0이면 칸 끝까지.
    to: Option<(usize, usize)>,
    numeric: bool,
    human: bool,
    version: bool,
    fold: bool,
    reverse: bool,
    blanks: bool,
}

impl SortKey {
    fn set(&mut self, flag: char) -> bool {
        match flag {
            'n' => self.numeric = true,
            'h' => self.human = true,
            'V' => self.version = true,
            'f' => self.fold = true,
            'r' => self.reverse = true,
            'b' => self.blanks = true,
            _ => return false,
        }
        true
    }

    /// `2`, `2,3`, `2.1nr,2` 꼴. 뒤의 bool은 키에 옵션 글자가 있었는가.
    fn parse(spec: &str) -> Option<(Self, bool)> {
        let mut key = Self::default();
        let mut own = false;
        let mut side = |part: &str, default: usize| {
            let digits = part.len() - part.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            let field: usize = part[..digits].parse().ok().filter(|n| *n > 0)?;
            let mut rest = &part[digits..];
            let mut at = default;
            if let Some(r) = rest.strip_prefix('.') {
                let digits = r.len() - r.trim_start_matches(|c: char| c.is_ascii_digit()).len();
                at = r[..digits].parse().ok()?;
                rest = &r[digits..];
            }
            for c in rest.chars() {
                own = true;
                if !key.set(c) {
                    return None;
                }
            }
            Some((field, at))
        };
        let (from, to) = match spec.split_once(',') {
            Some((a, b)) => (side(a, 1)?, Some(side(b, 0)?)),
            None => (side(spec, 1)?, None),
        };
        (key.from, key.to) = (from, to);
        (from.1 > 0).then_some((key, own))
    }

    /// 줄에서 이 키가 가리키는 부분.
    fn slice<'a>(&self, line: &'a str, tab: Option<char>) -> &'a str {
        if self.from.0 == 0 {
            return if self.blanks {
                line.trim_start_matches([' ', '\t'])
            } else {
                line
            };
        }
        let mut fields = Vec::new();
        match tab {
            Some(tab) => {
                let mut start = 0;
                for part in line.split(tab) {
                    fields.push((start, start + part.len()));
                    start += part.len() + tab.len_utf8();
                }
            }
            // 칸은 앞의 빈칸부터다.
            None => {
                let blank = |c: char| c == ' ' || c == '\t';
                let mut start = 0;
                while start < line.len() {
                    let rest = &line[start..];
                    let word = rest.trim_start_matches(blank);
                    let len = rest.len() - word.len() + word.find(blank).unwrap_or(word.len());
                    fields.push((start, start + len));
                    start += len;
                }
            }
        }
        // 칸의 `n`번째 글자 앞 위치.
        let at = |field: usize, n: usize| {
            let Some(&(start, _)) = fields.get(field - 1) else {
                return line.len();
            };
            let mut rest = &line[start..];
            if self.blanks {
                rest = rest.trim_start_matches([' ', '\t']);
            }
            let skip = rest.char_indices().nth(n).map_or(rest.len(), |(i, _)| i);
            line.len() - rest.len() + skip
        };
        let start = at(self.from.0, self.from.1 - 1);
        let end = match self.to {
            None => line.len(),
            Some((field, 0)) => fields.get(field - 1).map_or(line.len(), |f| f.1),
            Some((field, n)) => at(field, n),
        };
        line.get(start..end.max(start)).unwrap_or("")
    }

    fn compare(&self, a: &str, b: &str) -> Ordering {
        let order = if self.numeric {
            leading_number(a).total_cmp(&leading_number(b))
        } else if self.human {
            let (a, b) = (human_number(a), human_number(b));
            (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2))
        } else if self.version {
            version_cmp(a, b)
        } else if self.fold {
            a.to_uppercase().cmp(&b.to_uppercase())
        } else {
            a.cmp(b)
        };
        if self.reverse { order.reverse() } else { order }
    }
}

/// `1`, `1,3`, `2-4`, `-3`, `3-` 꼴의 칸 목록.
fn field_list(spec: &str) -> Result<Vec<(usize, usize)>, String> {
    let bad = || {
        format!(
            "cut: invalid field value '{spec}'\n  → 칸 번호는 1부터예요. 예: -f1, -f1,3, -f2-4\n"
        )
    };
    let num = |s: &str, empty: usize| match s {
        "" => Ok(empty),
        s => s.parse::<usize>().ok().filter(|n| *n > 0).ok_or_else(bad),
    };
    spec.split(',')
        .map(|part| {
            let (from, to) = match part.split_once('-') {
                Some(("", "")) => return Err(bad()),
                Some((a, b)) => (num(a, 1)?, num(b, usize::MAX)?),
                None if part.is_empty() => return Err(bad()),
                None => (num(part, 1)?, num(part, 1)?),
            };
            if from > to {
                return Err(bad());
            }
            Ok((from, to))
        })
        .collect()
}

/// head/tail이 잘라 낼 범위.
#[derive(Clone, Copy)]
struct Take {
    bytes: bool,
    count: usize,
    /// head `-n -N`(끝 N개 빼고), tail `-n +N`(N번째부터).
    signed: bool,
}

impl Take {
    fn parse(cmd: &str, bytes: bool, value: &str) -> Result<Self, String> {
        let sign = if cmd == "head" { '-' } else { '+' };
        let signed = value.starts_with(sign);
        let digits = value.strip_prefix(['-', '+']).unwrap_or(value);
        let unit = if bytes { "bytes" } else { "lines" };
        match digits.parse() {
            Ok(count) => Ok(Self {
                bytes,
                count,
                signed,
            }),
            Err(_) => Err(format!(
                "{cmd}: invalid number of {unit}: '{value}'\n  → 줄 수는 숫자로 적어 주세요. 예: {cmd} -n 5 파일\n"
            )),
        }
    }

    /// 전체 `len`개 중 남길 범위.
    fn range(self, head: bool, len: usize) -> std::ops::Range<usize> {
        match (head, self.signed) {
            (true, false) => 0..self.count.min(len),
            (true, true) => 0..len.saturating_sub(self.count),
            (false, false) => len.saturating_sub(self.count)..len,
            (false, true) => self.count.saturating_sub(1).min(len)..len,
        }
    }
}

impl Session {
    /// 파일 인자 또는 표준 입력의 (이름, 내용) 목록. `-`는 표준 입력이다. `Err`는 안내 문장.
    pub(crate) fn inputs(
        &self,
        cmd: &str,
        ops: &[String],
        stdin: Option<&str>,
        err: &mut String,
    ) -> Result<Vec<(String, String)>, String> {
        let ask = || format!("{cmd}: 파일 이름을 적어 주세요. 예: {cmd} auth.log\n");
        if ops.is_empty() {
            return match stdin {
                Some(s) => Ok(vec![(String::new(), s.to_string())]),
                None => Err(ask()),
            };
        }
        let cred = self.cred();
        let mut found = Vec::new();
        for op in ops {
            if op == "-" {
                found.push((op.clone(), stdin.ok_or_else(ask)?.to_string()));
                continue;
            }
            match self.path(op).and_then(|p| self.fs.read(&p, &cred)) {
                Ok(t) => found.push((op.clone(), t.to_string())),
                Err(e) => {
                    let what = match cmd {
                        "head" | "tail" => format!("cannot open '{op}' for reading"),
                        "tac" => format!("failed to open '{op}' for reading"),
                        "sort" => format!("cannot read: {op}"),
                        _ => op.clone(),
                    };
                    err.push_str(&errline(cmd, &what, &e));
                }
            }
        }
        Ok(found)
    }

    pub(crate) fn cmd_cat(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let long = [
            ("number", 'n'),
            ("number-nonblank", 'b'),
            ("show-all", 'A'),
            ("show-ends", 'E'),
            ("show-tabs", 'T'),
            ("show-nonprinting", 'v'),
            ("squeeze-blank", 's'),
        ];
        let opts = match getopt("cat", args, "nbAETvsetu", "", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if opts.rest.is_empty() && stdin.is_none() {
            return CmdOut::fail("cat: 파일 이름을 적어 주세요. 예: cat memo.txt\n".into(), 1);
        }
        let mut err = String::new();
        let mut text = String::new();
        let ops = if opts.rest.is_empty() {
            vec!["-".to_string()]
        } else {
            opts.rest.clone()
        };
        for op in &ops {
            if text.len() > self.limits.max_output {
                break;
            }
            match self.inputs("cat", std::slice::from_ref(op), stdin, &mut err) {
                Ok(found) => found.iter().for_each(|(_, t)| text.push_str(t)),
                Err(e) => return CmdOut::fail(e, 1),
            }
        }
        let has = |among: &str| opts.last(among).is_some();
        let (ends, tabs, nonprinting) = (has("AEe"), has("ATt"), has("Avet"));
        if !(ends || tabs || nonprinting || has("nbs")) {
            return CmdOut::done(text, err, 1);
        }
        let (mut out, mut number, mut was_blank) = (String::new(), 0, false);
        for line in text.split_inclusive('\n') {
            let blank = line == "\n";
            if opts.has('s') && blank && was_blank {
                continue;
            }
            was_blank = blank;
            if if opts.has('b') { !blank } else { opts.has('n') } {
                number += 1;
                out.push_str(&format!("{number:>6}\t"));
            }
            let mut shown = if nonprinting {
                visible(line)
            } else {
                line.to_string()
            };
            if tabs {
                shown = shown.replace('\t', "^I");
            }
            if ends && shown.ends_with('\n') {
                shown.insert(shown.len() - 1, '$');
            }
            out.push_str(&shown);
            if out.len() > self.limits.max_output {
                break;
            }
        }
        CmdOut::done(out, err, 1)
    }

    pub(crate) fn cmd_echo(&self, args: &[String]) -> CmdOut {
        let (mut newline, mut escape, mut rest) = (true, false, args);
        while let Some((first, tail)) = rest.split_first() {
            let Some(fl) = first
                .strip_prefix('-')
                .filter(|f| !f.is_empty() && f.chars().all(|c| "neE".contains(c)))
            else {
                break;
            };
            for c in fl.chars() {
                match c {
                    'n' => newline = false,
                    c => escape = c == 'e',
                }
            }
            rest = tail;
        }
        let mut text = rest.join(" ");
        if escape {
            let (shown, stop) = unescape(&text);
            text = shown;
            newline &= !stop;
        }
        if newline {
            text.push('\n');
        }
        CmdOut::ok(text)
    }

    pub(crate) fn cmd_printf(&self, args: &[String]) -> CmdOut {
        let args = args.strip_prefix(&["--".to_string()]).unwrap_or(args);
        if args.first().is_some_and(|a| a == "-v") {
            return CmdOut::fail(unsupported_opt("printf", "-v", ""), 2);
        }
        let Some((format, mut values)) = args.split_first() else {
            return CmdOut::fail(
                "printf: usage: printf [-v var] format [arguments]\n  → 예: printf '%s\\n' a b\n"
                    .into(),
                2,
            );
        };
        let format: Vec<char> = unescape(format).0.chars().collect();
        let (mut out, mut err) = (String::new(), String::new());
        let max = self.limits.max_output;
        // 인자가 남으면 형식을 처음부터 다시 쓴다.
        'all: loop {
            let before = values.len();
            let mut i = 0;
            while i < format.len() {
                if out.len() > max {
                    break 'all;
                }
                let c = format[i];
                i += 1;
                if c != '%' {
                    out.push(c);
                    continue;
                }
                let mut next = || match values.split_first() {
                    Some((v, rest)) => {
                        values = rest;
                        Some(v.as_str())
                    }
                    None => None,
                };
                let mut span = |set: &dyn Fn(char) -> bool| {
                    let from = i;
                    while format.get(i).is_some_and(|c| set(*c)) {
                        i += 1;
                    }
                    format[from..i].iter().collect::<String>()
                };
                let flags = span(&|c| "-+ 0#".contains(c));
                let mut width = span(&|c| c.is_ascii_digit() || c == '*');
                let dot = span(&|c| c == '.');
                let precision = span(&|c| c.is_ascii_digit());
                if width == "*" {
                    width = next().unwrap_or_default().to_string();
                }
                let width: usize = width.parse().unwrap_or(0).min(max);
                let precision = (!dot.is_empty()).then(|| precision.parse().unwrap_or(0).min(max));
                let conversion = format.get(i).copied().unwrap_or(' ');
                i += 1;
                let mut number = |text: Option<&str>| -> f64 {
                    let Some(t) = text else { return 0.0 };
                    if let Some(c) = t.strip_prefix(['\'', '"']) {
                        return c.chars().next().map_or(0.0, |c| f64::from(u32::from(c)));
                    }
                    let parsed = match t.strip_prefix("0x") {
                        Some(hex) => i64::from_str_radix(hex, 16).ok().map(|n| n as f64),
                        None => t.parse().ok(),
                    };
                    parsed.unwrap_or_else(|| {
                        err.push_str(&format!(
                            "bash: printf: {t}: invalid number\n  → 숫자가 필요한 자리예요.\n"
                        ));
                        0.0
                    })
                };
                let body = match conversion {
                    '%' => "%".into(),
                    's' | 'b' | 'c' => {
                        let mut v = next().unwrap_or_default().to_string();
                        if conversion == 'b' {
                            v = unescape(&v).0;
                        }
                        let keep = if conversion == 'c' {
                            Some(1)
                        } else {
                            precision
                        };
                        match keep {
                            Some(n) => v.chars().take(n).collect(),
                            None => v,
                        }
                    }
                    'd' | 'i' => {
                        let n = number(next()) as i64;
                        let sign = if n >= 0 && flags.contains('+') {
                            "+"
                        } else {
                            ""
                        };
                        format!("{sign}{n}")
                    }
                    'u' => (number(next()) as i64 as u64).to_string(),
                    'x' => format!("{:x}", number(next()) as i64),
                    'X' => format!("{:X}", number(next()) as i64),
                    'o' => format!("{:o}", number(next()) as i64),
                    'f' | 'F' => format!("{:.*}", precision.unwrap_or(6).min(100), number(next())),
                    other => {
                        err.push_str(&format!(
                            "bash: printf: `{other}': invalid format character\n  → %s %d %f %x %o %c %b %% 만 돼요.\n"
                        ));
                        break 'all;
                    }
                };
                let pad = width.saturating_sub(body.chars().count());
                if flags.contains('-') {
                    out.push_str(&body);
                    out.extend(std::iter::repeat_n(' ', pad));
                } else if flags.contains('0') && !"scb".contains(conversion) {
                    let sign = usize::from(body.starts_with(['-', '+']));
                    out.push_str(&body[..sign]);
                    out.extend(std::iter::repeat_n('0', pad));
                    out.push_str(&body[sign..]);
                } else {
                    out.extend(std::iter::repeat_n(' ', pad));
                    out.push_str(&body);
                }
            }
            if values.is_empty() || values.len() == before {
                break;
            }
        }
        CmdOut::done(out, err, 1)
    }

    pub(crate) fn cmd_head_tail(&self, head: bool, args: &[String], stdin: Option<&str>) -> CmdOut {
        let cmd = if head { "head" } else { "tail" };
        let mut take = Take {
            bytes: false,
            count: 10,
            signed: false,
        };
        let (mut files, mut quiet, mut verbose) = (Vec::new(), false, false);
        let mut it = args.iter();
        while let Some(a) = it.next() {
            if a == "--" {
                files.extend(it.by_ref().cloned());
                break;
            }
            if a.len() < 2 || !a.starts_with('-') {
                files.push(a.clone());
                continue;
            }
            let (name, attached) = match a.strip_prefix("--") {
                Some(long) => {
                    let (name, value) = match long.split_once('=') {
                        Some((n, v)) => (n, v),
                        None => (long, ""),
                    };
                    let c = match name {
                        "lines" => 'n',
                        "bytes" => 'c',
                        "quiet" | "silent" => 'q',
                        "verbose" => 'v',
                        "follow" => 'f',
                        _ => return CmdOut::fail(unsupported_opt(cmd, a, "ncqv"), 1),
                    };
                    (c, value)
                }
                None if a[1..].bytes().all(|b| b.is_ascii_digit()) => ('n', &a[1..]),
                None => {
                    // `-qn2`처럼 붙여 쓴 것.
                    let flags = a[1..].trim_start_matches(['q', 'v']);
                    let skipped = &a[1..a.len() - flags.len()];
                    quiet |= skipped.contains('q');
                    verbose |= skipped.contains('v');
                    let Some(c) = flags.chars().next() else {
                        continue;
                    };
                    (c, &flags[c.len_utf8()..])
                }
            };
            match name {
                'n' | 'c' => {
                    let value = match attached {
                        "" => it.next().map_or("", String::as_str),
                        v => v,
                    };
                    take = match Take::parse(cmd, name == 'c', value) {
                        Ok(t) => t,
                        Err(e) => return CmdOut::fail(e, 1),
                    };
                }
                'q' => quiet = true,
                'v' => verbose = true,
                'f' | 'F' if !head => {
                    return CmdOut::fail(
                        "tail: -f(파일이 늘어나는 것을 계속 보기)는 아직 없어요.\n  → 지금 내용은 tail -n 20 파일 로 볼 수 있어요.\n"
                            .into(),
                        1,
                    );
                }
                _ => return CmdOut::fail(unsupported_opt(cmd, a, "ncqv"), 1),
            }
        }
        let mut err = String::new();
        let inputs = match self.inputs(cmd, &files, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut out = String::new();
        for (i, (name, text)) in inputs.iter().enumerate() {
            if (inputs.len() > 1 && !quiet) || verbose {
                let name = match name.as_str() {
                    "" | "-" => "standard input",
                    n => n,
                };
                let gap = if i > 0 { "\n" } else { "" };
                out.push_str(&format!("{gap}==> {name} <==\n"));
            }
            if take.bytes {
                let b = text.as_bytes();
                out.push_str(&String::from_utf8_lossy(&b[take.range(head, b.len())]));
                continue;
            }
            let lines: Vec<_> = text.split_inclusive('\n').collect();
            out.extend(lines[take.range(head, lines.len())].iter().copied());
            if out.len() > self.limits.max_output {
                break;
            }
        }
        CmdOut::done(out, err, 1)
    }

    pub(crate) fn cmd_wc(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let long = [
            ("lines", 'l'),
            ("words", 'w'),
            ("bytes", 'c'),
            ("chars", 'm'),
            ("max-line-length", 'L'),
        ];
        let opts = match getopt("wc", args, "lwcmL", "", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut err = String::new();
        let inputs = match self.inputs("wc", &opts.rest, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        // 칸 순서는 줄, 낱말, 글자, 바이트, 가장 긴 줄.
        let picked: Vec<char> = "lwmcL"
            .chars()
            .filter(|c| {
                if opts.flags.is_empty() {
                    "lwc".contains(*c)
                } else {
                    opts.has(*c)
                }
            })
            .collect();
        let count = |kind: char, t: &str| match kind {
            'l' => t.matches('\n').count(),
            'w' => t.split_whitespace().count(),
            'm' => t.chars().count(),
            'c' => t.len(),
            _ => t.lines().map(|l| l.chars().count()).max().unwrap_or(0),
        };
        let mut rows: Vec<(Vec<usize>, &str)> = inputs
            .iter()
            .map(|(name, t)| (picked.iter().map(|k| count(*k, t)).collect(), name.as_str()))
            .collect();
        if rows.len() > 1 {
            let total = picked
                .iter()
                .enumerate()
                .map(|(i, kind)| {
                    let column = rows.iter().map(|r| r.0[i]);
                    if *kind == 'L' {
                        column.max().unwrap_or(0)
                    } else {
                        column.sum()
                    }
                })
                .collect();
            rows.push((total, "total"));
        }
        // GNU wc의 칸 너비: 파일이면 전체 크기의 자릿수, 파이프면 7.
        let piped = !self.stdin_file && inputs.iter().any(|(n, _)| n.is_empty() || n == "-");
        let width = if inputs.len() == 1 && picked.len() == 1 {
            0
        } else if piped {
            7
        } else {
            let size: usize = inputs.iter().map(|(_, t)| t.len()).sum();
            size.to_string().len()
        };
        let out = rows
            .iter()
            .map(|(nums, name)| {
                let cols: Vec<_> = nums.iter().map(|n| format!("{n:>width$}")).collect();
                if name.is_empty() {
                    format!("{}\n", cols.join(" "))
                } else {
                    format!("{} {name}\n", cols.join(" "))
                }
            })
            .collect();
        CmdOut::done(out, err, 1)
    }

    /// 글자 코드 순서(C 로캘)로 정렬한다. 키가 같으면 줄 전체로 가른다(`-s`, `-u` 빼고).
    pub(crate) fn cmd_sort(&mut self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let long = [
            ("reverse", 'r'),
            ("numeric-sort", 'n'),
            ("unique", 'u'),
            ("ignore-case", 'f'),
            ("human-numeric-sort", 'h'),
            ("version-sort", 'V'),
            ("ignore-leading-blanks", 'b'),
            ("stable", 's'),
            ("key", 'k'),
            ("field-separator", 't'),
            ("output", 'o'),
        ];
        let opts = match getopt("sort", args, "rnufhVbs", "kto", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let (keys, tab) = match sort_keys(&opts) {
            Ok(k) => k,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let mut err = String::new();
        let inputs = match self.inputs("sort", &opts.rest, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 2),
        };
        // GNU sort는 못 읽는 파일이 하나라도 있으면 아무것도 내지 않는다.
        if !err.is_empty() {
            return CmdOut::fail(err, 2);
        }
        let mut lines: Vec<&str> = inputs.iter().flat_map(|(_, t)| t.lines()).collect();
        let by_keys = |a: &str, b: &str| {
            keys.iter()
                .map(|k| k.compare(k.slice(a, tab), k.slice(b, tab)))
                .find(|o| o.is_ne())
                .unwrap_or(Ordering::Equal)
        };
        let unique = opts.has('u');
        let resort = !unique && !opts.has('s');
        lines.sort_by(|a, b| {
            by_keys(a, b).then_with(|| match (resort, opts.has('r')) {
                (false, _) => Ordering::Equal,
                (true, false) => a.cmp(b),
                (true, true) => b.cmp(a),
            })
        });
        if unique {
            lines.dedup_by(|a, b| by_keys(a, b).is_eq());
        }
        let out: String = lines.iter().map(|l| format!("{l}\n")).collect();
        let Some(file) = opts.value('o') else {
            return CmdOut::ok(out);
        };
        let (cred, gid) = (self.cred(), self.acc.primary_gid(self.uid));
        match self
            .path(file)
            .and_then(|p| self.fs.write(&p, &out, false, &cred, gid))
        {
            Ok(()) => CmdOut::default(),
            Err(e) => CmdOut::fail(errline("sort", &format!("open failed: {file}"), &e), 2),
        }
    }

    pub(crate) fn cmd_uniq(&mut self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let long = [
            ("count", 'c'),
            ("repeated", 'd'),
            ("unique", 'u'),
            ("ignore-case", 'i'),
            ("skip-fields", 'f'),
            ("skip-chars", 's'),
            ("check-chars", 'w'),
        ];
        let opts = match getopt("uniq", args, "cdui", "fsw", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let number = |c: char, default: usize| match opts.value(c) {
            None => Ok(default),
            Some(v) => v.parse::<usize>().map_err(|_| {
                format!("uniq: invalid number: '{v}'\n  → -{c} 뒤에는 숫자를 적어 주세요.\n")
            }),
        };
        let numbers = (|| Ok((number('f', 0)?, number('s', 0)?, number('w', usize::MAX)?)))();
        let (fields, chars, width) = match numbers {
            Ok(n) => n,
            Err::<_, String>(e) => return CmdOut::fail(e, 1),
        };
        // 둘째 인자는 결과를 저장할 파일이다.
        if let Some(extra) = opts.rest.get(2) {
            return CmdOut::fail(
                format!(
                    "uniq: extra operand ‘{extra}’\n  → uniq [입력 [저장할 파일]] 로 적어요.\n"
                ),
                1,
            );
        }
        let mut err = String::new();
        let input = &opts.rest[..opts.rest.len().min(1)];
        let inputs = match self.inputs("uniq", input, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let key = |line: &str| {
            let mut rest = line;
            for _ in 0..fields.min(line.len()) {
                let word = rest.trim_start_matches([' ', '\t']);
                rest = &word[word.find([' ', '\t']).unwrap_or(word.len())..];
            }
            let key: String = rest.chars().skip(chars).take(width).collect();
            if opts.has('i') {
                key.to_lowercase()
            } else {
                key
            }
        };
        let lines: Vec<&str> = inputs.iter().flat_map(|(_, t)| t.lines()).collect();
        let out: String = lines
            .chunk_by(|a, b| key(a) == key(b))
            .filter(|same| !(opts.has('d') && same.len() < 2 || opts.has('u') && same.len() > 1))
            .map(|same| {
                if opts.has('c') {
                    format!("{:>7} {}\n", same.len(), same[0])
                } else {
                    format!("{}\n", same[0])
                }
            })
            .collect();
        let Some(file) = opts.rest.get(1).filter(|_| err.is_empty()) else {
            return CmdOut::done(out, err, 1);
        };
        let (cred, gid) = (self.cred(), self.acc.primary_gid(self.uid));
        match self
            .path(file)
            .and_then(|p| self.fs.write(&p, &out, false, &cred, gid))
        {
            Ok(()) => CmdOut::default(),
            Err(e) => CmdOut::fail(write_errline("uniq", file, file, &e), 1),
        }
    }

    pub(crate) fn cmd_cut(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let long = [
            ("fields", 'f'),
            ("characters", 'c'),
            ("bytes", 'b'),
            ("delimiter", 'd'),
            ("only-delimited", 's'),
            ("complement", '\x01'),
            ("output-delimiter", '\x02'),
        ];
        let opts = match getopt("cut", args, "sn\x01", "fcbd\x02", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let fail = |en: &str, ko: &str| CmdOut::fail(format!("cut: {en}\n  → {ko}\n"), 1);
        let lists: Vec<_> = opts.flags.iter().filter(|f| "fcb".contains(f.0)).collect();
        let (mode, list) = match lists[..] {
            [] => {
                return fail(
                    "you must specify a list of bytes, characters, or fields",
                    "-f로 몇 번째 칸인지 알려 주세요. 예: cut -d' ' -f1 파일",
                );
            }
            [(mode, list)] => match field_list(list) {
                Ok(l) => (*mode, l),
                Err(e) => return CmdOut::fail(e, 1),
            },
            _ => {
                return fail(
                    "only one type of list may be specified",
                    "-f, -c, -b 중 하나만 쓰세요.",
                );
            }
        };
        if mode != 'f' && (opts.has('d') || opts.has('s')) {
            return fail(
                "an input delimiter may be specified only when operating on fields",
                "-d, -s는 -f와 함께만 써요.",
            );
        }
        let delim = match opts.value('d') {
            None => '\t',
            Some(value) => {
                let mut chars = value.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => c,
                    _ => {
                        return fail(
                            "the delimiter must be a single character",
                            "-d에는 글자 하나만 적어 주세요. 예: cut -d' ' -f1 파일",
                        );
                    }
                }
            }
        };
        let mut err = String::new();
        let inputs = match self.inputs("cut", &opts.rest, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let complement = opts.has('\x01');
        let wanted =
            |i: usize| list.iter().any(|(a, b)| (*a..=*b).contains(&(i + 1))) != complement;
        let joint = opts.value('\x02');
        let mut out = String::new();
        for line in inputs.iter().flat_map(|(_, t)| t.lines()) {
            if mode == 'f' {
                // 구분자가 없는 줄은 그대로 낸다(`-s`면 뺀다).
                if !line.contains(delim) {
                    if opts.has('s') {
                        continue;
                    }
                    out.push_str(line);
                } else {
                    let picked: Vec<&str> = line
                        .split(delim)
                        .enumerate()
                        .filter(|(i, _)| wanted(*i))
                        .map(|(_, f)| f)
                        .collect();
                    let mut buf = [0; 4];
                    out.push_str(&picked.join(joint.unwrap_or(delim.encode_utf8(&mut buf))));
                }
            } else {
                // `-c`는 글자, `-b`는 바이트 단위.
                let units: Vec<String> = if mode == 'c' {
                    line.chars().map(String::from).collect()
                } else {
                    Vec::new()
                };
                let len = if mode == 'c' { units.len() } else { line.len() };
                let (mut bytes, mut last) = (Vec::new(), None);
                for i in (0..len).filter(|i| wanted(*i)) {
                    if let Some(joint) = joint
                        && last.is_some_and(|l| l + 1 != i)
                    {
                        bytes.extend_from_slice(joint.as_bytes());
                    }
                    match units.get(i) {
                        Some(c) => bytes.extend_from_slice(c.as_bytes()),
                        None => bytes.push(line.as_bytes()[i]),
                    }
                    last = Some(i);
                }
                out.push_str(&String::from_utf8_lossy(&bytes));
            }
            out.push('\n');
            if out.len() > self.limits.max_output {
                break;
            }
        }
        CmdOut::done(out, err, 1)
    }
}

/// `-k`, `-t`와 전체 옵션을 (키 목록, 칸 구분자)로.
fn sort_keys(opts: &Opts) -> Result<(Vec<SortKey>, Option<char>), String> {
    let tab = match opts.value('t') {
        None => None,
        Some(t) => {
            let mut chars = t.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Some(c),
                _ => {
                    return Err(format!(
                        "sort: multi-character tab ‘{t}’\n  → -t에는 글자 하나만 적어 주세요. 탭은 -t$'\\t' 예요.\n"
                    ));
                }
            }
        }
    };
    let mut whole = SortKey::default();
    for (flag, _) in &opts.flags {
        whole.set(*flag);
    }
    let mut keys = Vec::new();
    for spec in opts.values('k') {
        let Some((mut key, own)) = SortKey::parse(spec) else {
            return Err(format!(
                "sort: invalid field specification ‘{spec}’\n  → 칸 번호는 1부터예요. 예: -k2, -k2,2n\n"
            ));
        };
        // 옵션 글자가 없는 키는 전체 옵션을 따른다.
        if !own {
            key = SortKey {
                from: key.from,
                to: key.to,
                ..whole
            };
        }
        keys.push(key);
    }
    if keys.is_empty() {
        keys.push(whole);
    }
    Ok((keys, tab))
}
