//! `env`, `unset`, `alias`, `which`·`type`, `ln`, `file`, `stat`, `tree`, `du`, 그리고
//! 가상 값으로만 답하는 `date`·`df`·`ps`. 진짜 컴퓨터의 시각, 프로세스, 디스크, 환경 변수는 읽지 않는다.
use crate::cmds::{CmdOut, errline, perm_string, write_errline};
use crate::opts::{getopt, unsupported_opt};
use crate::parse::{RESERVED, is_name};
use crate::session::Session;
use crate::vfs::{self, Comps, Data, Errno, Node};

/// 별명 하나의 길이와 개수.
const MAX_ALIAS: usize = 512;
const MAX_ALIASES: usize = 64;

/// 셸 안에 든 명령. `type`이 "shell builtin"이라고 답한다.
const SHELL_BUILTINS: &[&str] = &[
    "cd", "pwd", "echo", "printf", "export", "history", "help", "test", "[", "true", "false",
    "type", "unset", "alias", "unalias", "read", "break", "continue", "return", "local", "shift",
    ":",
];

/// hoodlab의 시계. `ls -l`의 날짜와 같은 시각에 멈춰 있다.
const NOW: [(&str, &str); 19] = [
    ("Y", "2026"),
    ("y", "26"),
    ("m", "12"),
    ("d", "09"),
    ("e", " 9"),
    ("H", "09"),
    ("M", "00"),
    ("S", "00"),
    ("a", "Wed"),
    ("A", "Wednesday"),
    ("b", "Dec"),
    ("B", "December"),
    ("j", "343"),
    ("u", "3"),
    ("F", "2026-12-09"),
    ("T", "09:00:00"),
    ("R", "09:00"),
    ("D", "12/09/26"),
    ("s", "1796774400"),
];

fn kind_of(n: &Node) -> &'static str {
    match &n.data {
        Data::Dir(_) => "directory",
        Data::Link(_) => "symbolic link",
        Data::File(t) if t.is_empty() => "regular empty file",
        Data::File(_) => "regular file",
    }
}

fn describe(n: &Node) -> String {
    let t = match &n.data {
        Data::Dir(_) => return "directory".into(),
        Data::Link(to) => return format!("symbolic link to {to}"),
        Data::File(t) => t,
    };
    match t.len() {
        0 => return "empty".into(),
        1 => return "very short file (no magic)".into(),
        _ => {}
    }
    // 글에 없는 제어 문자가 섞이면 진짜 file도 `data`라고 한다.
    if t.bytes()
        .any(|b| matches!(b, 0..=6 | 14..=26 | 28..=31 | 127))
    {
        return "data".into();
    }
    let text = if t.is_ascii() {
        "ASCII text"
    } else {
        "Unicode text, UTF-8 text"
    };
    let tail = if t.contains('\n') {
        ""
    } else {
        ", with no line terminators"
    };
    let first = t.lines().next().unwrap_or_default();
    if let Some(shebang) = first.strip_prefix("#!") {
        let exec = " executable";
        if shebang.contains("bash") {
            return format!("Bourne-Again shell script, {text}{exec}");
        }
        if shebang.ends_with("/sh") {
            return format!("POSIX shell script, {text}{exec}");
        }
    }
    format!("{text}{tail}")
}

/// `du -h`, `df -h`의 크기. 입력은 KiB, 올림.
fn human(kib: usize) -> String {
    let (mut v, mut unit) = (kib as f64, 0);
    while v >= 1024.0 && unit < 2 {
        (v, unit) = (v / 1024.0, unit + 1);
    }
    let suffix = ['K', 'M', 'G'][unit];
    if kib == 0 {
        "0".into()
    } else if v < 10.0 {
        format!("{:.1}{suffix}", (v * 10.0).ceil() / 10.0)
    } else {
        format!("{}{suffix}", v.ceil())
    }
}

fn quoted(value: &str) -> String {
    value.replace('\'', "'\\''")
}

impl Session {
    pub(crate) fn cmd_env(&self, cmd: &str, args: &[String]) -> CmdOut {
        let opts = match getopt(cmd, args, "", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let shown = |name: &str| match name {
            "PWD" => Some(self.var("PWD")),
            _ => self
                .vars
                .get(name)
                .filter(|v| v.exported)
                .map(|v| v.value.clone()),
        };
        if cmd == "env" && !opts.rest.is_empty() {
            return CmdOut::fail(
                "env: 다른 명령을 env로 실행하는 기능은 없어요.\n  → env 만 치면 환경 변수 목록이 나와요. 명령은 그냥 쳐 주세요.\n".into(),
                125,
            );
        }
        if opts.rest.is_empty() {
            let mut names: Vec<&str> = self.vars.keys().map(String::as_str).collect();
            names.push("PWD");
            names.sort_unstable();
            names.dedup();
            return CmdOut::ok(
                names
                    .into_iter()
                    .filter_map(|n| Some(format!("{n}={}\n", shown(n)?)))
                    .collect(),
            );
        }
        let mut out = String::new();
        let mut code = 0;
        for name in &opts.rest {
            match shown(name) {
                Some(value) => out.push_str(&format!("{value}\n")),
                None => code = 1,
            }
        }
        CmdOut {
            out,
            code,
            ..CmdOut::default()
        }
    }

    pub(crate) fn cmd_unset(&mut self, args: &[String]) -> CmdOut {
        let opts = match getopt("unset", args, "fv", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let mut err = String::new();
        for name in &opts.rest {
            if opts.has('f') {
                self.funcs.remove(name);
            } else if opts.has('v') && !is_name(name) {
                err.push_str(&format!(
                    "bash: unset: `{name}': not a valid identifier\n  → $ 없이 이름만 적어요. 예: unset x\n"
                ));
            } else if self.vars.remove(name).is_none() && !opts.has('v') {
                self.funcs.remove(name);
            }
        }
        CmdOut::done(String::new(), err, 1)
    }

    pub(crate) fn cmd_alias(&mut self, args: &[String]) -> CmdOut {
        let line = |name: &str, value: &str| format!("alias {name}='{}'\n", quoted(value));
        if args.is_empty() || args == ["-p"] {
            return CmdOut::ok(self.aliases.iter().map(|(n, v)| line(n, v)).collect());
        }
        let (mut out, mut err) = (String::new(), String::new());
        for arg in args {
            match arg.split_once('=') {
                Some((name, value)) if !name.is_empty() => {
                    if value.len() > MAX_ALIAS
                        || (self.aliases.len() >= MAX_ALIASES && !self.aliases.contains_key(name))
                    {
                        err.push_str("bash: alias: 별명이 너무 길거나 많아요.\n");
                    } else {
                        self.aliases.insert(name.to_string(), value.to_string());
                    }
                }
                _ => match self.aliases.get(arg) {
                    Some(value) => out.push_str(&line(arg, value)),
                    None => err.push_str(&format!(
                        "bash: alias: {arg}: not found\n  → 만들려면 이렇게 써요: alias ll='ls -l'\n"
                    )),
                },
            }
        }
        CmdOut::done(out, err, 1)
    }

    pub(crate) fn cmd_unalias(&mut self, args: &[String]) -> CmdOut {
        if args.is_empty() {
            return CmdOut::fail(
                "unalias: usage: unalias [-a] name [name ...]\n  → 지울 별명을 적어 주세요. 예: unalias ll\n".into(),
                2,
            );
        }
        if args == ["-a"] {
            self.aliases.clear();
            return CmdOut::default();
        }
        let mut err = String::new();
        for name in args {
            if self.aliases.remove(name).is_none() {
                err.push_str(&format!(
                    "bash: unalias: {name}: not found\n  → 그런 별명이 없어요. alias 로 목록을 볼 수 있어요.\n"
                ));
            }
        }
        CmdOut::done(String::new(), err, 1)
    }

    /// 파일로 있는 명령(`which`가 찾는 것).
    fn on_path(&self, name: &str) -> bool {
        self.knows(name)
            && !matches!(
                name,
                "cd" | "export" | "history" | "help" | "type" | "unset" | "alias" | "unalias"
            )
    }

    pub(crate) fn cmd_which(&self, args: &[String]) -> CmdOut {
        let opts = match getopt("which", args, "a", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let mut out = String::new();
        let mut code = i32::from(opts.rest.is_empty());
        for name in &opts.rest {
            if self.on_path(name) {
                out.push_str(&format!("/usr/bin/{name}\n"));
            } else {
                code = 1;
            }
        }
        CmdOut {
            out,
            code,
            ..CmdOut::default()
        }
    }

    pub(crate) fn cmd_type(&self, args: &[String]) -> CmdOut {
        let opts = match getopt("type", args, "t", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let (mut out, mut err, mut code) = (String::new(), String::new(), 0);
        for name in &opts.rest {
            let (kind, long) = if let Some(value) = self.aliases.get(name) {
                ("alias", format!("{name} is aliased to `{value}'"))
            } else if RESERVED.contains(&name.as_str()) || name == "in" {
                ("keyword", format!("{name} is a shell keyword"))
            } else if self.funcs.contains_key(name) {
                ("function", format!("{name} is a function"))
            } else if SHELL_BUILTINS.contains(&name.as_str()) {
                ("builtin", format!("{name} is a shell builtin"))
            } else if self.on_path(name) {
                ("file", format!("{name} is /usr/bin/{name}"))
            } else {
                code = 1;
                if !opts.has('t') {
                    err.push_str(&format!(
                        "bash: type: {name}: not found\n  → 이 실습에 없는 명령이에요. help 로 목록을 볼 수 있어요.\n"
                    ));
                }
                continue;
            };
            out.push_str(if opts.has('t') { kind } else { &long });
            out.push('\n');
        }
        CmdOut {
            out,
            err,
            code,
            clear: false,
        }
    }

    pub(crate) fn cmd_ln(&mut self, args: &[String]) -> CmdOut {
        let long = [("symbolic", 's'), ("force", 'f'), ("verbose", 'v')];
        let opts = match getopt("ln", args, "sfnv", "", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let (target, link) = match &opts.rest[..] {
            [] => {
                return CmdOut::fail(
                    "ln: missing file operand\nTry 'ln --help' for more information.\n  → 예: ln -s 원본 링크이름\n".into(),
                    1,
                );
            }
            [target] => (
                target,
                target
                    .trim_end_matches('/')
                    .rsplit('/')
                    .next()
                    .unwrap_or(target)
                    .to_string(),
            ),
            [target, link] => (target, link.clone()),
            _ => {
                return CmdOut::fail(
                    "ln: 링크는 한 번에 하나만 만들 수 있어요.\n  → 예: ln -s 원본 링크이름\n"
                        .into(),
                    1,
                );
            }
        };
        if !opts.has('s') {
            return CmdOut::fail(
                "ln: 하드 링크는 이 실습에 없어요.\n  → 심볼릭 링크로 만들어요: ln -s 원본 링크이름\n".into(),
                1,
            );
        }
        let (cred, gid) = (self.cred(), self.gid());
        let mut shown = link.clone();
        let res = self.path(&link).and_then(|mut p| {
            let into = if opts.has('n') {
                self.fs.lget(&p, &cred)
            } else {
                self.fs.get(&p, &cred)
            };
            if into.is_ok_and(Node::is_dir)
                && let Some(name) = target.trim_end_matches('/').rsplit('/').next()
            {
                p.push(name.to_string());
                shown = format!("{}/{name}", link.trim_end_matches('/'));
            }
            if opts.has('f') && self.fs.lget(&p, &cred).is_ok_and(|n| !n.is_dir()) {
                self.fs.remove(&p, &cred)?;
            }
            self.fs.symlink(target, &p, &cred, gid)
        });
        match res {
            Ok(()) if opts.has('v') => CmdOut::ok(format!("'{shown}' -> '{target}'\n")),
            Ok(()) => CmdOut::default(),
            Err(e) => CmdOut::fail(
                write_errline(
                    "ln",
                    &format!("failed to create symbolic link '{shown}'"),
                    &link,
                    &e,
                ),
                1,
            ),
        }
    }

    pub(crate) fn cmd_file(&self, args: &[String]) -> CmdOut {
        let opts = match getopt("file", args, "b", "", &[("brief", 'b')]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if opts.rest.is_empty() {
            return CmdOut::fail(
                "Usage: file [-b] file ...\n  → 종류를 볼 파일을 적어 주세요. 예: file memo.txt\n"
                    .into(),
                1,
            );
        }
        let cred = self.cred();
        let width = opts
            .rest
            .iter()
            .map(|n| n.chars().count())
            .max()
            .unwrap_or(0);
        let mut out = String::new();
        for name in &opts.rest {
            let what = match self.path(name).and_then(|p| self.fs.lget(&p, &cred)) {
                Ok(n) if n.is_file() && !cred.allows(n, vfs::R) => {
                    "regular file, no read permission".to_string()
                }
                Ok(n) => describe(n),
                Err(e) => format!("cannot open `{name}' ({})", e.en()),
            };
            if opts.has('b') {
                out.push_str(&format!("{what}\n"));
            } else {
                let pad = " ".repeat(width - name.chars().count() + 1);
                out.push_str(&format!("{name}:{pad}{what}\n"));
            }
        }
        CmdOut::ok(out)
    }

    pub(crate) fn cmd_stat(&self, args: &[String]) -> CmdOut {
        let long = [("format", 'c'), ("dereference", 'L')];
        let opts = match getopt("stat", args, "L", "c", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if opts.rest.is_empty() {
            return CmdOut::fail(
                "stat: missing operand\nTry 'stat --help' for more information.\n  → 예: stat memo.txt\n".into(),
                1,
            );
        }
        let cred = self.cred();
        let (mut out, mut err) = (String::new(), String::new());
        for name in &opts.rest {
            let found = self.path(name).and_then(|p| {
                let n = if opts.has('L') {
                    self.fs.get(&p, &cred)
                } else {
                    self.fs.lget(&p, &cred)
                };
                Ok((n?, p))
            });
            let (n, p) = match found {
                Ok(f) => f,
                Err(e) => {
                    err.push_str(&errline("stat", &format!("cannot statx '{name}'"), &e));
                    continue;
                }
            };
            let user = self.acc.user_name(n.uid).unwrap_or("UNKNOWN");
            let group = self.acc.group_name(n.gid).unwrap_or("UNKNOWN");
            let links = match &n.data {
                Data::Dir(ch) => 2 + ch.values().filter(|c| c.is_dir()).count(),
                _ => 1,
            };
            let blocks = match &n.data {
                Data::Link(_) => 0,
                _ => n.size().div_ceil(4096) * 8,
            };
            let time = "2026-12-09 09:00:00.000000000 +0900";
            let shown = match &n.data {
                Data::Link(to) => format!("{name} -> {to}"),
                _ => name.clone(),
            };
            let Some(format) = opts.value('c') else {
                // 아이노드 번호는 경로에서 만든 가짜 번호다.
                let inode = vfs::display(&p).bytes().fold(131_072u32, |h, b| {
                    h.wrapping_mul(31).wrapping_add(b.into()) % 900_000
                });
                let size = n.size();
                let kind = kind_of(n);
                let perms = perm_string(n);
                let (mode, uid, gid) = (n.mode, n.uid, n.gid);
                out.push_str(&format!(
                    "  File: {shown}\n  Size: {size:<10}\tBlocks: {blocks:<10} IO Block: 4096   {kind}\nDevice: 8,1\tInode: {inode:<11} Links: {links}\nAccess: ({mode:04o}/{perms})  Uid: ({uid:>5}/{user:>8})   Gid: ({gid:>5}/{group:>8})\nAccess: {time}\nModify: {time}\nChange: {time}\n Birth: {time}\n"
                ));
                continue;
            };
            let mut chars = format.chars();
            while let Some(c) = chars.next() {
                if c != '%' {
                    out.push(c);
                    continue;
                }
                let value = match chars.next() {
                    Some('n') => name.clone(),
                    Some('N') => match &n.data {
                        Data::Link(to) => format!("'{name}' -> '{to}'"),
                        _ => format!("'{name}'"),
                    },
                    Some('s') => n.size().to_string(),
                    Some('a') => format!("{:o}", n.mode),
                    Some('A') => perm_string(n),
                    Some('U') => user.to_string(),
                    Some('G') => group.to_string(),
                    Some('u') => n.uid.to_string(),
                    Some('g') => n.gid.to_string(),
                    Some('F') => kind_of(n).to_string(),
                    Some('h') => links.to_string(),
                    Some('y') => time.to_string(),
                    Some('%') => "%".to_string(),
                    _ => "?".to_string(),
                };
                out.push_str(&value);
            }
            out.push('\n');
        }
        CmdOut::done(out, err, 1)
    }

    pub(crate) fn cmd_tree(&self, args: &[String]) -> CmdOut {
        let opts = match getopt("tree", args, "ad", "L", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let max = match opts.value('L').map(str::parse::<usize>) {
            None => usize::MAX,
            Some(Ok(n)) if n > 0 => n,
            Some(_) => {
                return CmdOut::fail(
                    "tree: Invalid level, must be greater than 0.\n  → 예: tree -L 2\n".into(),
                    1,
                );
            }
        };
        let here = [".".to_string()];
        let roots = if opts.rest.is_empty() {
            &here[..]
        } else {
            &opts.rest[..]
        };
        let cred = self.cred();
        let (mut out, mut dirs, mut files, mut bad) = (String::new(), 0, 0, false);
        for root in roots {
            let found = self.path(root).and_then(|p| match self.fs.get(&p, &cred)? {
                n if n.is_dir() => Ok(p),
                _ => Err(Errno::NotDir),
            });
            match found {
                Err(_) => {
                    out.push_str(&format!("{root}  [error opening dir]\n"));
                    bad = true;
                }
                Ok(p) => {
                    out.push_str(&format!("{root}\n"));
                    let mut count = (0, 0);
                    self.tree_dir(
                        &p,
                        "",
                        max,
                        opts.has('a'),
                        opts.has('d'),
                        &mut out,
                        &mut count,
                    );
                    // tree는 속이 빈 시작 폴더를 세지 않는다.
                    let top = usize::from(count != (0, 0));
                    (dirs, files) = (dirs + count.0 + top, files + count.1);
                }
            }
        }
        let plural =
            |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        out.push_str(&format!("\n{}", plural(dirs, "directory", "directories")));
        if !opts.has('d') {
            out.push_str(&format!(", {}", plural(files, "file", "files")));
        }
        out.push('\n');
        CmdOut {
            out,
            code: if bad { 2 } else { 0 },
            ..CmdOut::default()
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tree_dir(
        &self,
        p: &Comps,
        indent: &str,
        levels: usize,
        all: bool,
        only_dirs: bool,
        out: &mut String,
        count: &mut (usize, usize),
    ) {
        let cred = self.cred();
        let Ok(kids) = self.fs.list(p, &cred) else {
            return;
        };
        let shown: Vec<(&String, &Node)> = kids
            .iter()
            .filter(|(name, n)| (all || !name.starts_with('.')) && (!only_dirs || n.is_dir()))
            .collect();
        for (i, (name, n)) in shown.iter().enumerate() {
            if out.len() > self.limits.max_output {
                return;
            }
            let last = i + 1 == shown.len();
            let branch = if last { "└── " } else { "├── " };
            match &n.data {
                Data::Link(to) => out.push_str(&format!("{indent}{branch}{name} -> {to}\n")),
                _ => out.push_str(&format!("{indent}{branch}{name}\n")),
            }
            if n.is_dir() {
                count.0 += 1;
                if levels > 1 {
                    let deeper =
                        format!("{indent}{}", if last { "    " } else { "│\u{a0}\u{a0} " });
                    let child = [p.clone(), vec![(*name).clone()]].concat();
                    self.tree_dir(&child, &deeper, levels - 1, all, only_dirs, out, count);
                }
            } else {
                count.1 += 1;
            }
        }
    }

    pub(crate) fn cmd_du(&self, args: &[String]) -> CmdOut {
        let long = [("summarize", 's'), ("human-readable", 'h'), ("all", 'a')];
        let opts = match getopt("du", args, "sha", "", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let here = [".".to_string()];
        let roots = if opts.rest.is_empty() {
            &here[..]
        } else {
            &opts.rest[..]
        };
        let cred = self.cred();
        let (mut out, mut err) = (String::new(), String::new());
        for root in roots {
            match self
                .path(root)
                .and_then(|p| Ok((self.fs.lget(&p, &cred)?, p)))
            {
                Err(e) => err.push_str(&errline("du", &format!("cannot access '{root}'"), &e)),
                Ok((_, p)) => {
                    let total = self.du_walk(root, &p, &opts, &mut out, &mut err);
                    out.push_str(&du_line(total, root, opts.has('h')));
                }
            }
        }
        CmdOut::done(out, err, 1)
    }

    /// `p`가 차지하는 KiB. `-s`가 아니면 안쪽 폴더(와 `-a`면 파일)의 줄도 적는다.
    fn du_walk(
        &self,
        label: &str,
        p: &Comps,
        opts: &crate::opts::Opts,
        out: &mut String,
        err: &mut String,
    ) -> usize {
        let cred = self.cred();
        let Ok(node) = self.fs.lget(p, &cred) else {
            return 0;
        };
        match &node.data {
            Data::Link(_) => 0,
            Data::File(t) => t.len().div_ceil(4096) * 4,
            Data::Dir(_) => {
                let kids = match self.fs.list(p, &cred) {
                    Ok(k) => k,
                    Err(e) => {
                        let what = format!("cannot read directory '{label}'");
                        err.push_str(&errline("du", &what, &e));
                        return 4;
                    }
                };
                let mut total = 4;
                for (name, kid) in kids {
                    let child = [p.clone(), vec![name.clone()]].concat();
                    let label = format!("{}/{name}", label.trim_end_matches('/'));
                    let size = self.du_walk(&label, &child, opts, out, err);
                    total += size;
                    if !opts.has('s') && (kid.is_dir() || opts.has('a')) {
                        out.push_str(&du_line(size, &label, opts.has('h')));
                    }
                }
                total
            }
        }
    }

    pub(crate) fn cmd_date(&self, args: &[String]) -> CmdOut {
        let (utc, rest): (Vec<&String>, Vec<&String>) =
            args.iter().partition(|a| *a == "-u" || *a == "--utc");
        let utc = !utc.is_empty();
        let get = |key: &str| -> Option<&str> {
            if utc {
                // 한국 시각 09시는 세계 표준시 0시다.
                match key {
                    "H" => return Some("00"),
                    "T" => return Some("00:00:00"),
                    "R" => return Some("00:00"),
                    "Z" => return Some("UTC"),
                    "z" => return Some("+0000"),
                    _ => {}
                }
            }
            match key {
                "Z" => Some("KST"),
                "z" => Some("+0900"),
                _ => NOW.iter().find(|f| f.0 == key).map(|f| f.1),
            }
        };
        let format = match &rest[..] {
            [] => "%a %b %e %T %Z %Y",
            [f] if f.starts_with('+') => &f[1..],
            [f] if f.starts_with('-') => {
                return CmdOut::fail(unsupported_opt("date", f, "u"), 1);
            }
            [f, ..] => {
                return CmdOut::fail(
                    format!(
                        "date: invalid date ‘{f}’\n  → 이 실습의 시계는 바꿀 수 없어요. 형식은 + 로 시작해요. 예: date +%F\n"
                    ),
                    1,
                );
            }
        };
        let mut out = String::new();
        let mut chars = format.chars();
        while let Some(c) = chars.next() {
            if c != '%' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('%') => out.push('%'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(k) => match get(k.encode_utf8(&mut [0; 4])) {
                    Some(v) => out.push_str(v),
                    None => {
                        out.push('%');
                        out.push(k);
                    }
                },
                None => out.push('%'),
            }
        }
        out.push('\n');
        CmdOut::ok(out)
    }

    pub(crate) fn cmd_df(&self, args: &[String]) -> CmdOut {
        let opts = match getopt("df", args, "h", "", &[("human-readable", 'h')]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        // hoodlab의 가짜 디스크.
        CmdOut::ok(
            if opts.has('h') {
                "Filesystem      Size  Used Avail Use% Mounted on\n\
                 /dev/sda1        20G  6.7G   13G  35% /\n\
                 tmpfs           512M     0  512M   0% /dev/shm\n"
            } else {
                "Filesystem     1K-blocks    Used Available Use% Mounted on\n\
                 /dev/sda1       20971520 7025408  13946112  35% /\n\
                 tmpfs             524288       0    524288   0% /dev/shm\n"
            }
            .into(),
        )
    }

    pub(crate) fn cmd_ps(&self, args: &[String]) -> CmdOut {
        let joined = args.concat();
        let flags = joined.replace('-', "");
        if !flags.chars().all(|c| "auxefA".contains(c)) {
            return CmdOut::fail(unsupported_opt("ps", &args.join(" "), "aux ef"), 1);
        }
        let user = self.acc.user_name(self.uid).unwrap_or("?");
        let shown = if args.is_empty() {
            "ps".to_string()
        } else {
            format!("ps {}", args.join(" "))
        };
        // hoodlab의 가짜 프로세스 목록: (주인, PID, 부모, 터미널, 명령).
        let all = [
            ("root", 1, 0, "?", "/sbin/init"),
            ("root", 412, 1, "?", "/usr/sbin/cron -f"),
            ("root", 655, 1, "?", "sshd: /usr/sbin/sshd -D"),
            (user, 1337, 655, "pts/0", "-bash"),
            (user, 1402, 1337, "pts/0", shown.as_str()),
        ];
        let mut out = String::new();
        if flags.contains('u') {
            out.push_str(
                "USER         PID %CPU %MEM    VSZ   RSS TTY      STAT START   TIME COMMAND\n",
            );
            for (owner, pid, _, tty, cmd) in all {
                let stat = if pid == 1402 { "R+" } else { "Ss" };
                out.push_str(&format!(
                    "{owner:<8} {pid:>7}  0.0  0.1   8952  4020 {tty:<8} {stat:<4} 09:00   0:00 {cmd}\n"
                ));
            }
        } else if flags.contains('f') {
            out.push_str("UID          PID    PPID  C STIME TTY          TIME CMD\n");
            for (owner, pid, parent, tty, cmd) in all
                .into_iter()
                .filter(|p| flags.contains(['e', 'A']) || p.3 != "?")
            {
                out.push_str(&format!(
                    "{owner:<8} {pid:>7} {parent:>7}  0 09:00 {tty:<8} 00:00:00 {cmd}\n"
                ));
            }
        } else {
            out.push_str("    PID TTY          TIME CMD\n");
            for (_, pid, _, tty, cmd) in all
                .into_iter()
                .filter(|p| flags.contains(['e', 'A', 'x']) || p.3 != "?")
            {
                let name = cmd.split([' ', ':']).next().unwrap_or(cmd);
                let name = name
                    .rsplit('/')
                    .next()
                    .unwrap_or(name)
                    .trim_start_matches('-');
                out.push_str(&format!("{pid:>7} {tty:<8} 00:00:00 {name}\n"));
            }
        }
        CmdOut::ok(out)
    }

    /// 권한을 올리거나 주인을 바꾸는 명령. 실제와 같은 말로 거절하고 이유를 알려 준다.
    pub(crate) fn refuse(&self, name: &str, args: &[String]) -> Option<CmdOut> {
        let user = self.acc.user_name(self.uid).unwrap_or("?");
        let (message, code) = match name {
            "sudo" => (
                format!(
                    "{user} is not in the sudoers file.\n  → sudo는 관리자 권한으로 실행하는 명령이에요. {user}는 sudoers 명단에 없어서 쓸 수 없어요. 지금 권한으로 되는 길을 찾아보세요.\n"
                ),
                1,
            ),
            "su" => (
                "su: Authentication failure\n  → su는 다른 사용자가 되는 명령이고 그 사람의 비밀번호가 필요해요. 이 실습에서는 사용자를 바꿀 수 없어요.\n".to_string(),
                1,
            ),
            "chown" | "chgrp" => {
                let what = if name == "chown" {
                    "ownership"
                } else {
                    "group"
                };
                let files: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
                match files.split_first() {
                    Some((_, files)) if !files.is_empty() => (
                        files
                            .iter()
                            .map(|f| match self.path(f).and_then(|p| self.fs.get(&p, &self.cred()).map(|_| ())) {
                                Ok(()) => format!(
                                    "{name}: changing {what} of '{f}': Operation not permitted\n  → 리눅스에서 파일의 주인을 바꾸는 건 root만 할 수 있어요. 내 파일이라도 남에게 넘길 수 없어요.\n"
                                ),
                                Err(e) => errline(name, &format!("cannot access '{f}'"), &e),
                            })
                            .collect(),
                        1,
                    ),
                    _ => (
                        format!("{name}: missing operand\nTry '{name} --help' for more information.\n  → 주인을 바꾸는 건 root만 할 수 있어요.\n"),
                        1,
                    ),
                }
            }
            "tar" => (
                "tar: 압축과 묶음 파일은 이 실습의 범위 밖이에요.\n  → 여러 파일을 옮기려면 cp -r, mv 를 쓰세요.\n".to_string(),
                127,
            ),
            _ => return None,
        };
        Some(CmdOut::fail(message, code))
    }
}

fn du_line(kib: usize, label: &str, h: bool) -> String {
    if h {
        format!("{}\t{label}\n", human(kib))
    } else {
        format!("{kib}\t{label}\n")
    }
}
