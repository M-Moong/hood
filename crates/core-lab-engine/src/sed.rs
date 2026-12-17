//! `sed`: `s`, `p`, `d`, `q`와 줄 번호·`$`·`/정규식/` 주소, 범위, `!`. 나머지는 안 된다고 알린다.
use crate::backref::Re as Regex;
use crate::cmds::{CmdOut, errline, write_errline};
use crate::grep::compile_sed as compile;
use crate::opts::unsupported_opt;
use crate::session::Session;

enum Addr {
    Line(usize),
    Last,
    Re(Regex),
}

enum Piece {
    Text(String),
    Group(usize),
}

struct Subst {
    re: Regex,
    to: Vec<Piece>,
    global: bool,
    /// `s/a/b/2`: 몇 번째 일치부터.
    nth: usize,
    print: bool,
}

enum Action {
    Subst(Subst),
    Print,
    Delete,
    Quit,
}

struct Command {
    from: Option<Addr>,
    to: Option<Addr>,
    negate: bool,
    action: Action,
    /// 범위 안에 있는가.
    open: bool,
}

struct Parser<'a> {
    s: &'a [char],
    pos: usize,
    ere: bool,
}

/// `\n`, `\t`는 정규식 엔진이 모르는 표기라 글자로 바꾼다.
fn controls(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            other => {
                out.push('\\');
                out.extend(other);
            }
        }
    }
    out
}

fn soon(what: &str) -> String {
    format!(
        "sed: {what}: 이 실습의 sed는 아직 지원하지 않아요.\n  → s, p, d, q 와 줄 번호·/정규식/ 주소만 돼요.\n"
    )
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek();
        self.pos += usize::from(c.is_some());
        c
    }

    fn blanks(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.pos += 1;
        }
    }

    fn error(&self, what: &str) -> String {
        format!(
            "sed: -e expression #1, char {}: {what}\n  → 명령을 확인해 주세요. 예: sed 's/옛글/새글/g' 파일\n",
            self.pos
        )
    }

    /// 구분 글자까지. `\구분`은 구분 글자, 나머지 `\x`는 그대로 둔다.
    fn until(&mut self, delim: char, what: &str) -> Result<String, String> {
        let mut out = String::new();
        loop {
            match self.next() {
                Some(c) if c == delim => return Ok(out),
                Some('\\') => match self.next() {
                    Some(c) if c == delim => out.push(c),
                    Some(c) => {
                        out.push('\\');
                        out.push(c);
                    }
                    None => return Err(self.error(what)),
                },
                Some('\n') | None => return Err(self.error(what)),
                Some(c) => out.push(c),
            }
        }
    }

    fn regex(&self, pattern: &str, ci: bool) -> Result<Regex, String> {
        if pattern.is_empty() {
            return Err(soon("빈 정규식 //"));
        }
        compile(&controls(pattern), self.ere, ci).map_err(|e| self.error(e))
    }

    fn number(&mut self) -> Option<usize> {
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
        let digits: String = self.s[start..self.pos].iter().collect();
        digits.parse().ok()
    }

    fn addr(&mut self) -> Result<Option<Addr>, String> {
        Ok(match self.peek() {
            Some('$') => {
                self.pos += 1;
                Some(Addr::Last)
            }
            Some('/') => {
                self.pos += 1;
                let pattern = self.until('/', "unterminated address regex")?;
                Some(Addr::Re(self.regex(&pattern, false)?))
            }
            Some(c) if c.is_ascii_digit() => Some(Addr::Line(self.number().unwrap_or(usize::MAX))),
            _ => None,
        })
    }

    fn subst(&mut self) -> Result<Subst, String> {
        const OPEN: &str = "unterminated `s' command";
        let delim = match self.next() {
            Some(c) if c != '\\' && c != '\n' => c,
            _ => return Err(self.error(OPEN)),
        };
        let pattern = self.until(delim, OPEN)?;
        let (mut to, mut text) = (Vec::new(), String::new());
        loop {
            match self.next() {
                Some(c) if c == delim => break,
                Some('&') => {
                    to.push(Piece::Text(std::mem::take(&mut text)));
                    to.push(Piece::Group(0));
                }
                Some('\\') => match self.next() {
                    Some(c @ '1'..='9') => {
                        to.push(Piece::Text(std::mem::take(&mut text)));
                        to.push(Piece::Group(c as usize - '0' as usize));
                    }
                    Some('n') => text.push('\n'),
                    Some('t') => text.push('\t'),
                    Some('u' | 'U' | 'l' | 'L' | 'E') => {
                        return Err(soon("대소문자 바꾸기(\\U, \\L)"));
                    }
                    Some(c) => text.push(c),
                    None => return Err(self.error(OPEN)),
                },
                Some('\n') | None => return Err(self.error(OPEN)),
                Some(c) => text.push(c),
            }
        }
        to.push(Piece::Text(text));
        let (mut global, mut print, mut ci, mut nth) = (false, false, false, 1);
        loop {
            match self.peek() {
                Some('g') => global = true,
                Some('p') => print = true,
                Some('i' | 'I') => ci = true,
                Some(c) if c.is_ascii_digit() => {
                    nth = self.number().filter(|n| *n > 0).ok_or_else(|| {
                        self.error("number option to `s' command may not be zero")
                    })?;
                    continue;
                }
                None | Some(';' | '\n' | ' ' | '\t' | '}' | '#') => break,
                _ => return Err(self.error("unknown option to `s'")),
            }
            self.pos += 1;
        }
        let re = self.regex(&pattern, ci)?;
        let beyond = to
            .iter()
            .filter_map(|p| match p {
                Piece::Group(n) if *n >= re.captures_len() => Some(*n),
                _ => None,
            })
            .next();
        if let Some(n) = beyond {
            return Err(self.error(&format!("invalid reference \\{n} on `s' command's RHS")));
        }
        Ok(Subst {
            re,
            to,
            global,
            nth,
            print,
        })
    }

    fn script(&mut self) -> Result<Vec<Command>, String> {
        let mut found = Vec::new();
        loop {
            while matches!(self.peek(), Some(' ' | '\t' | ';' | '\n')) {
                self.pos += 1;
            }
            match self.peek() {
                None => return Ok(found),
                Some('#') => {
                    while self.next().is_some_and(|c| c != '\n') {}
                    continue;
                }
                _ => {}
            }
            let from = self.addr()?;
            let mut to = None;
            if from.is_some() && self.peek() == Some(',') {
                self.pos += 1;
                to = Some(self.addr()?.ok_or_else(|| soon("이 범위 표기"))?);
            }
            if matches!(from, Some(Addr::Line(0))) {
                return Err(self.error("invalid usage of line address 0"));
            }
            self.blanks();
            let negate = self.peek() == Some('!');
            self.pos += usize::from(negate);
            self.blanks();
            let action = match self.next() {
                Some('s') => Action::Subst(self.subst()?),
                Some('p') => Action::Print,
                Some('d') => Action::Delete,
                Some('q') => Action::Quit,
                Some(c) if "aicy=rwhHgGxnNbtTlDP{}:~+I".contains(c) => {
                    return Err(soon(&format!("'{c}'")));
                }
                Some(c) => return Err(self.error(&format!("unknown command: `{c}'"))),
                None => return Err(self.error("missing command")),
            };
            self.blanks();
            if !matches!(self.peek(), None | Some(';' | '\n' | '#')) {
                return Err(self.error("extra characters after command"));
            }
            found.push(Command {
                from,
                to,
                negate,
                action,
                open: false,
            });
        }
    }
}

fn hits(addr: &Addr, number: usize, last: bool, line: &str) -> bool {
    match addr {
        Addr::Line(n) => *n == number,
        Addr::Last => last,
        Addr::Re(re) => re.is_match(line),
    }
}

impl Command {
    fn selects(&mut self, number: usize, last: bool, line: &str) -> bool {
        let inside = match (&self.from, &self.to) {
            (None, _) => true,
            (Some(from), None) => hits(from, number, last, line),
            (Some(from), Some(to)) => {
                if self.open {
                    self.open = match to {
                        Addr::Line(n) => number < *n,
                        other => !hits(other, number, last, line),
                    };
                    true
                } else if hits(from, number, last, line) {
                    // 끝 줄 번호가 이미 지났으면 한 줄만.
                    self.open = !matches!(to, Addr::Line(n) if *n <= number);
                    true
                } else {
                    false
                }
            }
        };
        inside != self.negate
    }
}

/// 바꾼 글. 안 바뀌면 `None`. `max`를 넘으면 그만 만든다.
fn substitute(s: &Subst, line: &str, max: usize) -> Option<String> {
    let (mut out, mut end, mut changed) = (String::new(), 0, false);
    for (i, caps) in s.re.all(line).into_iter().enumerate() {
        if i + 1 < s.nth {
            continue;
        }
        let whole = caps[0]?;
        out.push_str(&line[end..whole.0]);
        for piece in &s.to {
            match piece {
                Piece::Text(t) => out.push_str(t),
                Piece::Group(n) => {
                    out.push_str(
                        caps.get(*n)
                            .copied()
                            .flatten()
                            .map_or("", |m| &line[m.0..m.1]),
                    );
                }
            }
            if out.len() > max {
                return Some(out);
            }
        }
        (end, changed) = (whole.1, true);
        if !s.global {
            break;
        }
    }
    changed.then(|| out + &line[end..])
}

/// 줄 끝의 줄바꿈이 없던 마지막 줄 뒤에 또 쓸 때는 줄을 나눈다.
fn emit(out: &mut String, line: &str, newline: bool) {
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(line);
    if newline {
        out.push('\n');
    }
}

/// 입력 하나를 처음부터 끝까지 처리한다.
fn process(commands: &mut [Command], text: &str, quiet: bool, max: usize) -> String {
    commands.iter_mut().for_each(|c| c.open = false);
    let mut out = String::new();
    let mut lines = text.split_inclusive('\n').enumerate().peekable();
    while let Some((i, raw)) = lines.next() {
        let newline = raw.ends_with('\n');
        let mut line = raw.strip_suffix('\n').unwrap_or(raw).to_string();
        let last = lines.peek().is_none();
        let (mut deleted, mut quit) = (false, false);
        for c in commands.iter_mut() {
            if !c.selects(i + 1, last, &line) {
                continue;
            }
            match &c.action {
                Action::Subst(s) => {
                    if let Some(mut new) = substitute(s, &line, max) {
                        crate::session::truncate(&mut new, max);
                        line = new;
                        if s.print {
                            emit(&mut out, &line, newline);
                        }
                    }
                }
                Action::Print => emit(&mut out, &line, newline),
                Action::Delete => deleted = true,
                Action::Quit => quit = true,
            }
            if deleted || quit {
                break;
            }
        }
        if !quiet && !deleted {
            emit(&mut out, &line, newline);
        }
        if quit || out.len() > max {
            break;
        }
    }
    out
}

impl Session {
    pub(crate) fn cmd_sed(&mut self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let (mut quiet, mut ere, mut in_place) = (false, false, None::<String>);
        let (mut scripts, mut files) = (Vec::new(), Vec::new());
        let mut it = args.iter();
        while let Some(a) = it.next() {
            if a == "--" {
                files.extend(it.by_ref().cloned());
            } else if let Some(long) = a.strip_prefix("--") {
                let (name, value) = match long.split_once('=') {
                    Some((n, v)) => (n, Some(v)),
                    None => (long, None),
                };
                match name {
                    "quiet" | "silent" => quiet = true,
                    "regexp-extended" => ere = true,
                    "in-place" => in_place = Some(value.unwrap_or("").into()),
                    "expression" => {
                        scripts.extend(value.map(str::to_string).or_else(|| it.next().cloned()))
                    }
                    _ => return CmdOut::fail(unsupported_opt("sed", a, "nEie"), 1),
                }
            } else if let Some(flags) = a.strip_prefix('-').filter(|f| !f.is_empty()) {
                for (i, c) in flags.char_indices() {
                    let attached = &flags[i + c.len_utf8()..];
                    match c {
                        'n' => quiet = true,
                        'E' | 'r' => ere = true,
                        'i' => {
                            in_place = Some(attached.into());
                            break;
                        }
                        'e' => {
                            scripts.extend(match attached {
                                "" => it.next().cloned(),
                                s => Some(s.to_string()),
                            });
                            break;
                        }
                        _ => {
                            return CmdOut::fail(
                                unsupported_opt("sed", &format!("-{c}"), "nEie"),
                                1,
                            );
                        }
                    }
                }
            } else {
                files.push(a.clone());
            }
        }
        if scripts.is_empty() {
            if files.is_empty() {
                return CmdOut::fail(
                    "Usage: sed [OPTION]... {script} [input-file]...\n  → 예: sed 's/옛글/새글/g' 파일\n"
                        .into(),
                    1,
                );
            }
            scripts.push(files.remove(0));
        }
        let script: Vec<char> = scripts.join("\n").chars().collect();
        let mut commands = match (Parser {
            s: &script,
            pos: 0,
            ere,
        })
        .script()
        {
            Ok(c) => c,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if in_place.is_some() && files.is_empty() {
            return CmdOut::fail(
                "sed: no input files\n  → -i는 고칠 파일이 있어야 해요. 예: sed -i 's/a/b/' 파일\n"
                    .into(),
                1,
            );
        }
        let cred = self.cred();
        let mut err = String::new();
        let mut inputs = Vec::new();
        if files.is_empty() {
            match stdin {
                Some(s) => inputs.push((String::new(), s.to_string())),
                None => {
                    return CmdOut::fail(
                        "sed: 파일 이름을 적어 주세요. 예: sed -n '1,3p' auth.log\n".into(),
                        4,
                    );
                }
            }
        }
        for name in &files {
            if name == "-" && in_place.is_none() {
                inputs.push((name.clone(), stdin.unwrap_or_default().to_string()));
                continue;
            }
            match self.path(name).and_then(|p| self.fs.read(&p, &cred)) {
                Ok(t) => inputs.push((name.clone(), t.to_string())),
                Err(e) => err.push_str(&errline("sed", &format!("can't read {name}"), &e)),
            }
        }
        let max = self.limits.max_output;
        let Some(suffix) = in_place else {
            // 여러 파일은 이어진 한 입력이다(줄 번호와 `$`).
            let text: String = inputs.iter().map(|(_, t)| t.as_str()).collect();
            let out = process(&mut commands, &text, quiet, max);
            return CmdOut::done(out, err, 2);
        };
        let gid = self.gid();
        for (name, text) in inputs {
            let new = process(&mut commands, &text, quiet, self.limits.max_bytes);
            let saved = self.path(&name).and_then(|p| {
                if !suffix.is_empty() {
                    let backup = self.path(&format!("{name}{suffix}"))?;
                    self.fs.write(&backup, &text, false, &cred, gid)?;
                }
                self.fs.write(&p, &new, false, &cred, gid)
            });
            if let Err(e) = saved {
                err.push_str(&write_errline("sed", &name, &name, &e));
            }
        }
        CmdOut::done(String::new(), err, 2)
    }
}
