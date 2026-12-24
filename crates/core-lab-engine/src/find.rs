//! `find`와 `xargs`, 그리고 둘이 다른 명령을 부르는 길. 프로세스는 띄우지 않고 세션 안의 명령만 부른다.
use crate::cmds::{BUILTINS, CmdOut, apply_mode, errline};
use crate::glob::matches;
use crate::parse::Pattern;
use crate::session::Session;
use crate::sudo::{explain, is_sudo};
use crate::vfs::{Comps, Data, Errno, R, W, X};

/// 한 줄에서 `find -exec`와 `xargs`가 명령을 부르는 횟수의 상한.
const MAX_RUNS: usize = 500;
/// 그중 `curl`·`sqlite3`. 반복 대입으로 미션의 비밀번호를 뚫지 못하게 작게 둔다.
const MAX_SERVER_RUNS: usize = 20;
/// `xargs xargs …`처럼 겹치는 깊이.
const MAX_NEST: usize = 4;
/// `\(`, `!`가 겹치는 깊이.
const MAX_EXPR: usize = 64;

enum Expr {
    True,
    Name(Pattern, bool),
    Type(char),
    Size(std::cmp::Ordering, u64, u64),
    Perm(char, u16),
    User(u32),
    Empty,
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Print,
    Delete,
    Exec(Vec<String>),
    /// `-exec … {} +`: `batches`의 번호.
    Batch(usize),
}

#[derive(Default)]
struct Find {
    max: Option<usize>,
    min: usize,
    /// `-delete`는 속부터 지워야 해서 순서가 바뀐다.
    depth_first: bool,
    action: bool,
    /// (명령, 모은 경로)
    batches: Vec<(Vec<String>, Vec<String>)>,
    out: String,
    err: String,
    failed: bool,
    stopped: bool,
}

/// 찾은 항목 하나.
struct Item {
    label: String,
    path: Comps,
    dir: bool,
    link: bool,
    size: usize,
    mode: u16,
    uid: u32,
    empty: bool,
}

struct Parser<'a> {
    args: &'a [String],
    pos: usize,
    depth: usize,
}

fn tip(en: String, ko: &str) -> String {
    format!("find: {en}\n  → {ko}\n")
}

impl Parser<'_> {
    fn peek(&self) -> Option<&str> {
        self.args.get(self.pos).map(String::as_str)
    }

    fn next(&mut self) -> Option<String> {
        let a = self.args.get(self.pos).cloned();
        self.pos += usize::from(a.is_some());
        a
    }

    fn or(&mut self, s: &Session, f: &mut Find) -> Result<Expr, String> {
        let mut left = self.and(s, f)?;
        while matches!(self.peek(), Some("-o" | "-or")) {
            self.pos += 1;
            left = Expr::Or(Box::new(left), Box::new(self.and(s, f)?));
        }
        Ok(left)
    }

    fn and(&mut self, s: &Session, f: &mut Find) -> Result<Expr, String> {
        let mut left = self.not(s, f)?;
        loop {
            match self.peek() {
                None | Some("-o" | "-or" | ")") => return Ok(left),
                Some("-a" | "-and") => self.pos += 1,
                _ => {}
            }
            left = Expr::And(Box::new(left), Box::new(self.not(s, f)?));
        }
    }

    fn not(&mut self, s: &Session, f: &mut Find) -> Result<Expr, String> {
        self.depth += 1;
        if self.depth > MAX_EXPR {
            return Err(tip("expression too deep".into(), "조건을 줄여 주세요."));
        }
        let e = if matches!(self.peek(), Some("!" | "-not")) {
            self.pos += 1;
            Expr::Not(Box::new(self.not(s, f)?))
        } else {
            self.primary(s, f)?
        };
        self.depth -= 1;
        Ok(e)
    }

    fn value(&mut self, name: &str) -> Result<String, String> {
        self.next().ok_or_else(|| {
            tip(
                format!("missing argument to `{name}'"),
                "조건 뒤에 값을 적어 주세요. 예: find . -name '*.txt'",
            )
        })
    }

    fn primary(&mut self, s: &Session, f: &mut Find) -> Result<Expr, String> {
        let Some(name) = self.next() else {
            return Err(tip(
                "expected an expression".into(),
                "! 나 -o 뒤에는 조건이 필요해요.",
            ));
        };
        let bad = |value: &str, name: &str| {
            tip(
                format!("invalid argument `{value}' to `{name}'"),
                "값의 형식을 확인해 주세요. find --help 에 예가 있어요.",
            )
        };
        Ok(match name.as_str() {
            "(" => {
                let e = self.or(s, f)?;
                if self.next().as_deref() != Some(")") {
                    return Err(tip(
                        "invalid expression; expected to find a ')'".into(),
                        "괄호는 \\( 와 \\) 로 짝을 맞춰 주세요.",
                    ));
                }
                e
            }
            "-true" => Expr::True,
            "-print" => {
                f.action = true;
                Expr::Print
            }
            "-delete" => {
                (f.action, f.depth_first) = (true, true);
                Expr::Delete
            }
            "-empty" => Expr::Empty,
            "-name" | "-iname" => {
                let ci = name == "-iname";
                let mut v = self.value(&name)?;
                if ci {
                    v = v.to_lowercase();
                }
                Expr::Name(v.chars().map(|c| (c, "*?[".contains(c))).collect(), ci)
            }
            "-type" => match self.value(&name)?.as_str() {
                "f" => Expr::Type('f'),
                "l" => Expr::Type('l'),
                "d" => Expr::Type('d'),
                other => return Err(bad(other, &name)),
            },
            "-maxdepth" | "-mindepth" => {
                let v = self.value(&name)?;
                let n = v.parse().map_err(|_| bad(&v, &name))?;
                if name == "-maxdepth" {
                    f.max = Some(n);
                } else {
                    f.min = n;
                }
                Expr::True
            }
            "-size" => {
                let v = self.value(&name)?;
                let (order, rest) = match v.split_at_checked(1) {
                    Some(("+", r)) => (std::cmp::Ordering::Greater, r),
                    Some(("-", r)) => (std::cmp::Ordering::Less, r),
                    _ => (std::cmp::Ordering::Equal, v.as_str()),
                };
                let digits =
                    rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
                let unit = match &rest[digits..] {
                    "" | "b" => 512,
                    "c" => 1,
                    "w" => 2,
                    "k" => 1024,
                    "M" => 1 << 20,
                    "G" => 1 << 30,
                    _ => return Err(bad(&v, &name)),
                };
                let n = rest[..digits].parse().map_err(|_| bad(&v, &name))?;
                Expr::Size(order, n, unit)
            }
            "-perm" => {
                let v = self.value(&name)?;
                let (kind, spec) = match v.chars().next() {
                    Some(k @ ('-' | '/')) => (k, &v[1..]),
                    _ => ('=', v.as_str()),
                };
                let mode = apply_mode(spec, 0, false).ok_or_else(|| {
                    tip(
                        format!("invalid mode ‘{v}’"),
                        "예: -perm 644, -perm -o+w, -perm /111",
                    )
                })?;
                Expr::Perm(kind, mode)
            }
            "-user" => {
                let v = self.value(&name)?;
                let uid = s.acc.uid(&v).or_else(|| v.parse().ok()).ok_or_else(|| {
                    tip(
                        format!("‘{v}’ is not the name of a known user"),
                        "이 실습에 없는 사용자예요. ls -l 로 주인 이름을 확인해 보세요.",
                    )
                })?;
                Expr::User(uid)
            }
            "-exec" => {
                let mut cmd = Vec::new();
                loop {
                    match self.next() {
                        Some(a) if a == ";" => break,
                        Some(a) if a == "+" && cmd.last().is_some_and(|l| l == "{}") => {
                            cmd.pop();
                            if cmd.is_empty() {
                                return Err(bad("{} +", "-exec"));
                            }
                            f.action = true;
                            f.batches.push((cmd, Vec::new()));
                            return Ok(Expr::Batch(f.batches.len() - 1));
                        }
                        Some(a) => cmd.push(a),
                        None => {
                            return Err(tip(
                                "missing argument to `-exec'".into(),
                                "-exec 명령 {} \\; 또는 -exec 명령 {} + 로 끝내 주세요.",
                            ));
                        }
                    }
                }
                if cmd.is_empty() {
                    return Err(bad(";", "-exec"));
                }
                f.action = true;
                Expr::Exec(cmd)
            }
            "-path" | "-regex" | "-mtime" | "-mmin" | "-newer" | "-prune" | "-print0"
            | "-printf" | "-ls" | "-group" | "-readable" | "-writable" | "-executable" | "-ok"
            | "-execdir" | "-quit" => {
                return Err(tip(
                    format!("{name}: 이 실습에서는 아직 지원하지 않는 조건이에요"),
                    "네 실수가 아니에요. 되는 조건은 find --help 로 볼 수 있어요.",
                ));
            }
            other if other.starts_with('-') => {
                return Err(tip(
                    format!("unknown predicate `{other}'"),
                    "없는 조건이에요. find --help 로 확인해 보세요.",
                ));
            }
            other => {
                return Err(tip(
                    format!("paths must precede expression: `{other}'"),
                    "찾을 폴더는 조건보다 앞에 적어요. *는 따옴표로 감싸세요. 예: find . -name '*.txt'",
                ));
            }
        })
    }
}

impl Session {
    pub(crate) fn cmd_find(&mut self, args: &[String]) -> CmdOut {
        let split = args
            .iter()
            .position(|a| a.starts_with('-') && a.len() > 1 || a == "(" || a == "!")
            .unwrap_or(args.len());
        let (starts, rest) = args.split_at(split);
        let mut f = Find::default();
        let mut parser = Parser {
            args: rest,
            pos: 0,
            depth: 0,
        };
        let mut expr = Expr::True;
        if !rest.is_empty() {
            expr = match parser.or(self, &mut f) {
                Ok(e) if parser.pos == rest.len() => e,
                Ok(_) => {
                    return CmdOut::fail(
                        tip("invalid expression".into(), "괄호의 짝을 확인해 주세요."),
                        1,
                    );
                }
                Err(e) => return CmdOut::fail(e, 1),
            };
        }
        if !f.action {
            expr = Expr::And(Box::new(expr), Box::new(Expr::Print));
        }
        let here = [".".to_string()];
        let starts = if starts.is_empty() { &here[..] } else { starts };
        for start in starts {
            match self
                .path(start)
                .and_then(|p| self.fs.lget(&p, &self.cred()).map(|_| p))
            {
                Ok(p) => self.find_visit(&mut f, &expr, start.clone(), p, 0),
                Err(e) => {
                    f.err.push_str(&errline("find", &format!("‘{start}’"), &e));
                    f.failed = true;
                }
            }
        }
        for i in 0..f.batches.len() {
            let (cmd, paths) = f.batches[i].clone();
            if !paths.is_empty() && !f.stopped {
                let words = [cmd, paths].concat();
                self.find_run(&mut f, &words, true);
            }
        }
        CmdOut {
            out: f.out,
            code: i32::from(f.failed),
            err: f.err,
            clear: false,
        }
    }

    /// `-exec` 한 번. 성공했는가.
    fn find_run(&mut self, f: &mut Find, words: &[String], batch: bool) -> bool {
        match self.run_inner("find", words, None) {
            Ok(r) => {
                f.out.push_str(&r.out);
                f.err.push_str(&r.err);
                f.failed |= batch && r.code != 0;
                r.code == 0
            }
            Err(e) => {
                f.err.push_str(&e);
                (f.failed, f.stopped) = (true, true);
                false
            }
        }
    }

    fn find_visit(&mut self, f: &mut Find, expr: &Expr, label: String, path: Comps, depth: usize) {
        if f.stopped || f.out.len() > self.limits.max_output {
            return;
        }
        let cred = self.cred();
        let Ok(node) = self.fs.lget(&path, &cred) else {
            return;
        };
        let item = Item {
            dir: node.is_dir(),
            link: matches!(node.data, Data::Link(_)),
            size: node.size(),
            mode: node.mode,
            uid: node.uid,
            empty: match &node.data {
                Data::File(t) => t.is_empty(),
                Data::Dir(ch) => ch.is_empty(),
                Data::Link(_) => false,
            },
            label,
            path,
        };
        if !f.depth_first && depth >= f.min {
            self.find_eval(f, expr, &item);
        }
        if item.dir && f.max.is_none_or(|max| depth < max) {
            match self.fs.list(&item.path, &cred) {
                Ok(kids) => {
                    let names: Vec<String> = kids.keys().cloned().collect();
                    for name in names {
                        let label = format!("{}/{name}", item.label.trim_end_matches('/'));
                        let path = [item.path.clone(), vec![name]].concat();
                        self.find_visit(f, expr, label, path, depth + 1);
                    }
                }
                Err(e) => {
                    f.err
                        .push_str(&errline("find", &format!("‘{}’", item.label), &e));
                    f.failed = true;
                }
            }
        }
        if f.depth_first && depth >= f.min {
            self.find_eval(f, expr, &item);
        }
    }

    fn find_eval(&mut self, f: &mut Find, expr: &Expr, item: &Item) -> bool {
        match expr {
            Expr::True => true,
            Expr::Name(pattern, ci) => {
                let trimmed = item.label.trim_end_matches('/');
                let base = match trimmed.rsplit('/').next() {
                    Some("") | None => "/",
                    Some(b) => b,
                };
                if *ci {
                    matches(pattern, &base.to_lowercase())
                } else {
                    matches(pattern, base)
                }
            }
            Expr::Type(kind) => {
                *kind
                    == if item.link {
                        'l'
                    } else if item.dir {
                        'd'
                    } else {
                        'f'
                    }
            }
            Expr::Size(order, n, unit) => (item.size as u64).div_ceil(*unit).cmp(n) == *order,
            Expr::Perm(kind, mode) => match kind {
                '-' => item.mode & mode == *mode,
                '/' => *mode == 0 || item.mode & mode != 0,
                _ => item.mode == *mode,
            },
            Expr::User(uid) => item.uid == *uid,
            Expr::Empty => item.empty,
            Expr::Not(e) => !self.find_eval(f, e, item),
            Expr::And(a, b) => self.find_eval(f, a, item) && self.find_eval(f, b, item),
            Expr::Or(a, b) => self.find_eval(f, a, item) || self.find_eval(f, b, item),
            Expr::Print => {
                f.out.push_str(&format!("{}\n", item.label));
                true
            }
            Expr::Delete => {
                // GNU find도 시작점 `.`은 지우지 않고 넘어간다.
                if item.label.trim_end_matches('/') == "." {
                    return true;
                }
                let cred = self.cred();
                let result = if self.holds_cwd(&item.path) {
                    Err(Errno::Other(
                        "Device or resource busy",
                        "지금 있는 폴더(또는 그 위 폴더)는 지울 수 없어요.",
                    ))
                } else if item.dir && self.fs.list(&item.path, &cred).is_ok_and(|c| !c.is_empty()) {
                    Err(Errno::NotEmpty)
                } else {
                    self.fs.remove(&item.path, &cred)
                };
                if let Err(e) = &result {
                    f.err.push_str(&errline(
                        "find",
                        &format!("cannot delete ‘{}’", item.label),
                        e,
                    ));
                    f.failed = true;
                }
                result.is_ok()
            }
            Expr::Exec(cmd) => {
                let words: Vec<String> = cmd.iter().map(|w| w.replace("{}", &item.label)).collect();
                !f.stopped && self.find_run(f, &words, false)
            }
            Expr::Batch(i) => {
                f.batches[*i].1.push(item.label.clone());
                true
            }
        }
    }

    /// `find -exec`, `xargs`가 부르는 명령. `Err`는 더 부르면 안 되는 이유다.
    pub(crate) fn run_inner(
        &mut self,
        caller: &str,
        words: &[String],
        stdin: Option<&str>,
    ) -> Result<CmdOut, String> {
        let Some((name, args)) = words.split_first() else {
            return Ok(CmdOut::default());
        };
        if is_sudo(name) {
            return Ok(match self.unsudo(args) {
                Ok(rest) => {
                    let mut r = self.run_inner(caller, &rest, stdin)?;
                    explain(&mut r.err);
                    r
                }
                Err(r) => r,
            });
        }
        let base = name.rsplit('/').next().unwrap_or_default();
        // 셸 내장 명령은 실제 리눅스에서도 여기서 부를 수 없다.
        if !self.knows(base) || BUILTINS.contains(&base) {
            return Ok(CmdOut::fail(
                format!(
                    "{caller}: {name}: No such file or directory\n  → {caller}에서 부를 수 없는 명령이에요.\n"
                ),
                127,
            ));
        }
        self.runs += 1;
        self.server_runs += usize::from(matches!(base, "curl" | "sqlite3"));
        if self.runs > MAX_RUNS || self.nest >= MAX_NEST {
            return Err(format!(
                "{caller}: 한 줄에서 명령을 너무 많이 불렀어요(최대 {MAX_RUNS}번).\n  → 대상을 줄여 주세요.\n"
            ));
        }
        if self.server_runs > MAX_SERVER_RUNS {
            return Err(format!(
                "{caller}: 실습 서버에는 한 줄에 {MAX_SERVER_RUNS}번까지만 보낼 수 있어요.\n  → 마구 대입하지 말고 단서를 찾아보세요.\n"
            ));
        }
        self.nest += 1;
        let from_file = std::mem::replace(&mut self.stdin_file, false);
        let r = self.exec(name, args, stdin);
        self.stdin_file = from_file;
        self.nest -= 1;
        if r.code == 0 {
            self.note_ran(base, args, &[]);
        }
        Ok(r)
    }

    pub(crate) fn cmd_xargs(&mut self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let fail = |en: String, ko: &str| CmdOut::fail(format!("xargs: {en}\n  → {ko}\n"), 1);
        let (mut per, mut replace, mut skip_empty) = (None, None, false);
        let mut rest = args;
        // 뒤의 명령이 받을 옵션까지 읽으면 안 돼서 `getopt`를 쓰지 않는다.
        while let Some((a, tail)) = rest.split_first() {
            if !a.starts_with('-') || a.len() < 2 {
                break;
            }
            rest = tail;
            let mut value = |attached: &str| match attached {
                "" => rest.split_first().map(|(v, tail)| {
                    rest = tail;
                    v.clone()
                }),
                v => Some(v.to_string()),
            };
            match &a[..2] {
                "-n" => match value(&a[2..]).and_then(|v| v.parse::<usize>().ok()) {
                    Some(n) if n > 0 => per = Some(n),
                    _ => return fail("invalid number for -n option".into(), "예: xargs -n 1 echo"),
                },
                "-I" => match value(&a[2..]) {
                    Some(v) if !v.is_empty() => replace = Some(v),
                    _ => {
                        return fail(
                            "option requires an argument -- 'I'".into(),
                            "예: xargs -I {} cat {}",
                        );
                    }
                },
                "-r" if a.len() == 2 => skip_empty = true,
                _ if a == "--no-run-if-empty" => skip_empty = true,
                _ if a == "--" => break,
                _ => {
                    return CmdOut::fail(crate::opts::unsupported_opt("xargs", a, "nIr"), 1);
                }
            }
        }
        let command = if rest.is_empty() {
            vec!["echo".to_string()]
        } else {
            rest.to_vec()
        };
        let Some(input) = stdin else {
            return fail(
                "입력이 없어요".into(),
                "파이프로 넘겨 주세요. 예: find . -name '*.log' | xargs grep Failed",
            );
        };
        let items = match split_input(input, replace.is_some()) {
            Ok(i) => i,
            Err(quote) => {
                return fail(
                    format!(
                        "unmatched {quote} quote; by default quotes are special to xargs unless you use the -0 option"
                    ),
                    "입력의 따옴표 짝이 맞지 않아요.",
                );
            }
        };
        let batches: Vec<Vec<String>> = match &replace {
            Some(mark) => items
                .iter()
                .map(|item| command.iter().map(|w| w.replace(mark, item)).collect())
                .collect(),
            None if items.is_empty() && skip_empty => Vec::new(),
            None if items.is_empty() => vec![command.clone()],
            None => items
                .chunks(per.unwrap_or(items.len()))
                .map(|chunk| [command.as_slice(), chunk].concat())
                .collect(),
        };
        let (mut out, mut err, mut code) = (String::new(), String::new(), 0);
        for words in batches {
            match self.run_inner("xargs", &words, Some("")) {
                Ok(r) => {
                    out.push_str(&r.out);
                    err.push_str(&r.err);
                    match r.code {
                        0 => {}
                        126 | 127 => {
                            code = r.code;
                            break;
                        }
                        _ => code = 123,
                    }
                }
                Err(e) => {
                    err.push_str(&e);
                    code = 1;
                    break;
                }
            }
            if out.len() > self.limits.max_output {
                break;
            }
        }
        CmdOut {
            out,
            err,
            code,
            clear: false,
        }
    }

    /// `find -perm`, `[ -r ]`가 함께 쓰는 권한 확인.
    pub(crate) fn may(&self, path: &str, bit: char) -> bool {
        let cred = self.cred();
        let bit = match bit {
            'r' => R,
            'w' => W,
            _ => X,
        };
        self.path(path)
            .and_then(|p| self.fs.get(&p, &cred))
            .is_ok_and(|n| cred.allows(n, bit))
    }
}

/// xargs의 입력 나누기: 빈칸·줄바꿈에서 나누고 따옴표와 `\`를 푼다. `lines`(`-I`)면 줄 단위.
fn split_input(input: &str, lines: bool) -> Result<Vec<String>, &'static str> {
    let (mut items, mut cur, mut has) = (Vec::new(), String::new(), false);
    let mut chars = input.chars();
    while let Some(c) = chars.next() {
        match c {
            '\'' | '"' => {
                let name = if c == '\'' { "single" } else { "double" };
                has = true;
                loop {
                    match chars.next() {
                        Some(n) if n == c => break,
                        Some('\n') | None => return Err(name),
                        Some(n) => cur.push(n),
                    }
                }
            }
            '\\' => {
                cur.extend(chars.next());
                has = true;
            }
            ' ' | '\t' if lines => {
                // 줄 앞의 빈칸은 버린다.
                if has {
                    cur.push(c);
                }
            }
            ' ' | '\t' | '\n' => {
                if has {
                    items.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            c => {
                cur.push(c);
                has = true;
            }
        }
    }
    if has {
        items.push(cur);
    }
    Ok(items)
}
