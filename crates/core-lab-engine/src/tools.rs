//! `tr`, `tee`, `less`·`more`, `man`, `test`·`[`.
use crate::cmds::{CmdOut, write_errline};
use crate::opts::{getopt, help_of, unsupported_opt};
use crate::session::Session;
use crate::vfs::Node;

/// `tr`의 글자 모음 하나가 펼쳐질 수 있는 상한.
const MAX_SET: usize = 4096;
/// `test`의 `!`, `(`가 겹치는 깊이.
const MAX_TEST_DEPTH: usize = 64;

fn class(name: &str) -> Option<Vec<char>> {
    let test: fn(&char) -> bool = match name {
        "alnum" => char::is_ascii_alphanumeric,
        "alpha" => char::is_ascii_alphabetic,
        "blank" => |c| *c == ' ' || *c == '\t',
        "cntrl" => char::is_ascii_control,
        "digit" => char::is_ascii_digit,
        "graph" => char::is_ascii_graphic,
        "lower" => char::is_ascii_lowercase,
        "print" => |c| c.is_ascii_graphic() || *c == ' ',
        "punct" => char::is_ascii_punctuation,
        "space" => |c| " \t\n\r\x0b\x0c".contains(*c),
        "upper" => char::is_ascii_uppercase,
        "xdigit" => char::is_ascii_hexdigit,
        _ => return None,
    };
    Some((0u8..128).map(char::from).filter(test).collect())
}

/// 글자 하나(`\n`, `\\`, `\101` 포함)와 다음 위치.
fn tr_char(s: &[char], i: usize) -> (char, usize) {
    if s[i] != '\\' || i + 1 >= s.len() {
        return (s[i], i + 1);
    }
    let c = match s[i + 1] {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        'a' => '\x07',
        'b' => '\x08',
        'f' => '\x0c',
        'v' => '\x0b',
        '0'..='7' => {
            let digits: String = s[i + 1..]
                .iter()
                .take(3)
                .take_while(|c| c.is_digit(8))
                .collect();
            let n = u8::from_str_radix(&digits, 8).unwrap_or(0);
            return (char::from(n), i + 1 + digits.len());
        }
        c => c,
    };
    (c, i + 2)
}

fn tr_set(text: &str) -> Result<Vec<char>, String> {
    let s: Vec<char> = text.chars().collect();
    let (mut set, mut i) = (Vec::new(), 0);
    while i < s.len() {
        if s[i] == '[' && s.get(i + 1) == Some(&':') {
            let end = (i + 2..s.len().saturating_sub(1)).find(|&e| s[e] == ':' && s[e + 1] == ']');
            if let Some(end) = end {
                let name: String = s[i + 2..end].iter().collect();
                set.extend(class(&name).ok_or_else(|| {
                    format!("tr: invalid character class ‘{name}’\n  → 예: [:upper:], [:digit:]\n")
                })?);
                i = end + 2;
                continue;
            }
        }
        if s[i] == '[' && s.get(i + 2) == Some(&'*') {
            return Err(
                "tr: [글자*수] 반복 표기는 아직 없어요.\n  → 글자를 그대로 나열해 주세요.\n".into(),
            );
        }
        let (from, next) = tr_char(&s, i);
        if s.get(next) == Some(&'-') && next + 1 < s.len() {
            let (to, after) = tr_char(&s, next + 1);
            if from > to {
                return Err(format!(
                    "tr: range-endpoints of '{from}-{to}' are in reverse collating sequence order\n  → 범위는 작은 글자에서 큰 글자로 적어요.\n"
                ));
            }
            if to as usize - from as usize >= MAX_SET {
                return Err("tr: 범위가 너무 넓어요.\n".into());
            }
            set.extend(from..=to);
            i = after;
        } else {
            set.push(from);
            i = next;
        }
        if set.len() > MAX_SET {
            return Err("tr: 글자 모음이 너무 길어요.\n".into());
        }
    }
    Ok(set)
}

impl Session {
    pub(crate) fn cmd_tr(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let long = [
            ("delete", 'd'),
            ("squeeze-repeats", 's'),
            ("complement", 'c'),
        ];
        let opts = match getopt("tr", args, "dscC", "", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let fail = |en: String, ko: &str| CmdOut::fail(format!("tr: {en}\n  → {ko}\n"), 1);
        let (delete, squeeze) = (opts.has('d'), opts.has('s'));
        let complement = opts.has('c') || opts.has('C');
        let sets = &opts.rest;
        let need = if delete == squeeze { 2 } else { 1 };
        if sets.len() < need {
            return match sets.last() {
                None => fail(
                    "missing operand\nTry 'tr --help' for more information.".into(),
                    "예: echo abc | tr 'a-z' 'A-Z'",
                ),
                Some(a) => {
                    let need = if delete {
                        "Two strings must be given when both deleting and squeezing repeats."
                    } else {
                        "Two strings must be given when translating."
                    };
                    fail(
                        format!(
                            "missing operand after ‘{a}’\n{need}\nTry 'tr --help' for more information."
                        ),
                        "바꿀 글자와 새 글자를 모두 적어 주세요.",
                    )
                }
            };
        }
        let max = if delete && !squeeze { 1 } else { 2 };
        if let Some(extra) = sets.get(max) {
            return fail(
                format!("extra operand ‘{extra}’"),
                "tr은 파일 이름을 받지 않아요. tr a b < 파일 처럼 넣어 주세요.",
            );
        }
        let parsed: Result<Vec<_>, _> = sets.iter().map(|s| tr_set(s)).collect();
        let parsed = match parsed {
            Ok(p) => p,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let Some(input) = stdin else {
            return fail(
                "입력이 없어요".into(),
                "파이프나 < 로 넣어 주세요. 예: cat 파일 | tr -d ' '",
            );
        };
        let set1 = &parsed[0];
        let in_set1 = |c: char| set1.contains(&c) != complement;
        let translate = !delete && sets.len() == 2;
        let mut map = std::collections::HashMap::new();
        let mut other = None;
        if translate {
            let set2 = &parsed[1];
            let Some(&last) = set2.last() else {
                return fail(
                    "when not truncating set1, string2 must be non-empty".into(),
                    "바꿔 넣을 글자를 적어 주세요.",
                );
            };
            if complement {
                if set2.iter().any(|&c| c != last) {
                    return fail(
                        "-c로 바꿀 때 둘째 글자는 하나만 돼요".into(),
                        "예: tr -c 'a-z\\n' '_'",
                    );
                }
                other = Some(last);
            } else {
                for (i, &c) in set1.iter().enumerate() {
                    map.insert(c, set2.get(i).copied().unwrap_or(last));
                }
            }
        }
        // `-s`는 마지막에 적은 모음의 이어진 같은 글자를 하나로 줄인다.
        let squeezed = |c: char| {
            if sets.len() == 2 {
                parsed[1].contains(&c)
            } else {
                in_set1(c)
            }
        };
        let (mut out, mut last) = (String::new(), None);
        for mut c in input.chars() {
            if delete && in_set1(c) {
                continue;
            }
            if translate {
                c = match other {
                    Some(o) if in_set1(c) => o,
                    _ => map.get(&c).copied().unwrap_or(c),
                };
            }
            if squeeze && last == Some(c) && squeezed(c) {
                continue;
            }
            last = Some(c);
            out.push(c);
        }
        CmdOut::ok(out)
    }

    pub(crate) fn cmd_tee(&mut self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let long = [("append", 'a'), ("ignore-interrupts", 'i')];
        let opts = match getopt("tee", args, "ai", "", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let Some(input) = stdin else {
            return CmdOut::fail(
                "tee: 입력이 없어요.\n  → 파이프로 넘겨 주세요. 예: echo done | tee memo.txt\n"
                    .into(),
                1,
            );
        };
        let (cred, gid) = (self.cred(), self.gid());
        let mut err = String::new();
        for name in &opts.rest {
            let written = self
                .path(name)
                .and_then(|p| self.fs.write(&p, input, opts.has('a'), &cred, gid));
            if let Err(e) = written {
                err.push_str(&write_errline("tee", name, name, &e));
            }
        }
        CmdOut::done(input.to_string(), err, 1)
    }

    /// `less`, `more`. 화면이 스크롤되는 터미널이라 전체를 한 번에 보여 주고 끝난다.
    pub(crate) fn cmd_pager(&self, cmd: &str, args: &[String], stdin: Option<&str>) -> CmdOut {
        let flags = if cmd == "less" { "NSRFXiMn" } else { "dflpcsu" };
        let opts = match getopt(cmd, args, flags, "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if let Some(plus) = opts.rest.iter().find(|a| a.starts_with('+')) {
            return CmdOut::fail(unsupported_opt(cmd, plus, flags), 1);
        }
        if opts.rest.is_empty() && stdin.is_none() {
            return CmdOut::fail(
                format!("{cmd}: missing filename\n  → 볼 파일을 적어 주세요. 예: {cmd} auth.log\n"),
                1,
            );
        }
        let mut err = String::new();
        let inputs = match self.inputs(cmd, &opts.rest, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut out = String::new();
        for (name, text) in &inputs {
            if cmd == "more" && inputs.len() > 1 {
                out.push_str(&format!("::::::::::::::\n{name}\n::::::::::::::\n"));
            }
            if cmd == "less" && opts.has('N') {
                for (i, line) in text.split_inclusive('\n').enumerate() {
                    out.push_str(&format!("{:>7} {line}", i + 1));
                }
            } else {
                out.push_str(text);
            }
            if out.len() > self.limits.max_output {
                break;
            }
        }
        CmdOut::done(out, err, 1)
    }

    pub(crate) fn cmd_man(&self, args: &[String]) -> CmdOut {
        // `man 1 ls`의 장 번호는 건너뛴다.
        let Some(name) = args
            .iter()
            .find(|a| !a.starts_with('-') && a.parse::<u8>().is_err())
        else {
            return CmdOut::fail(
                "What manual page do you want?\n  → 명령 이름을 적어 주세요. 예: man ls\n".into(),
                1,
            );
        };
        match help_of(name).filter(|_| self.knows(name)) {
            Some(text) => CmdOut::ok(format!(
                "{}(1) — Hood 실습 설명서\n\n{text}\n실제 리눅스의 man은 q를 눌러 나오지만, 이 터미널은 바로 끝나요.\n",
                name.to_uppercase()
            )),
            None => CmdOut::fail(
                format!(
                    "No manual entry for {name}\n  → help 만 치면 쓸 수 있는 명령이 모두 나와요.\n"
                ),
                16,
            ),
        }
    }

    /// `test`, `[`. 참이면 0, 거짓이면 1, 식이 틀리면 2.
    pub(crate) fn cmd_test(&self, name: &str, args: &[String]) -> CmdOut {
        let fail =
            |en: String, ko: &str| CmdOut::fail(format!("bash: {name}: {en}\n  → {ko}\n"), 2);
        let args = if name == "[" {
            match args.split_last() {
                Some((last, rest)) if last == "]" => rest,
                _ => {
                    return fail(
                        "missing `]'".into(),
                        "[ 조건 ] 처럼 빈칸을 두고 ]로 닫아 주세요.",
                    );
                }
            }
        } else {
            args
        };
        if args.len() < 2 {
            let truth = args.first().is_some_and(|a| !a.is_empty());
            return CmdOut {
                code: i32::from(!truth),
                ..CmdOut::default()
            };
        }
        let mut t = Test {
            session: self,
            args,
            pos: 0,
            depth: 0,
        };
        let result = t.or();
        let done = t.pos == args.len();
        match result {
            Ok(truth) if done => CmdOut {
                code: i32::from(!truth),
                ..CmdOut::default()
            },
            Ok(_) if args.len() == 2 => fail(
                format!("{}: unary operator expected", args[0]),
                "비교하는 값이 비었을 수 있어요. 변수는 \"$x\"처럼 따옴표로 감싸세요.",
            ),
            Ok(_) if args.len() == 3 => fail(
                format!("{}: binary operator expected", args[1]),
                "비교는 =, !=, -eq, -lt, -gt 같은 것을 써요.",
            ),
            Ok(_) => fail(
                "too many arguments".into(),
                "값에 빈칸이 있으면 따옴표로 감싸세요.",
            ),
            Err(en) => fail(
                en,
                "조건의 모양을 확인해 주세요. test --help 대신 man test 를 보세요.",
            ),
        }
    }
}

struct Test<'a> {
    session: &'a Session,
    args: &'a [String],
    pos: usize,
    depth: usize,
}

const BINARY: &[&str] = &[
    "=", "==", "!=", "<", ">", "-eq", "-ne", "-lt", "-le", "-gt", "-ge", "-nt", "-ot",
];

impl Test<'_> {
    fn at(&self, i: usize) -> Option<&str> {
        self.args.get(self.pos + i).map(String::as_str)
    }

    fn eat(&mut self, token: &str) -> bool {
        let hit = self.at(0) == Some(token);
        self.pos += usize::from(hit);
        hit
    }

    fn or(&mut self) -> Result<bool, String> {
        let mut v = self.and()?;
        while self.eat("-o") {
            v |= self.and()?;
        }
        Ok(v)
    }

    fn and(&mut self) -> Result<bool, String> {
        let mut v = self.term()?;
        while self.eat("-a") {
            v &= self.term()?;
        }
        Ok(v)
    }

    fn term(&mut self) -> Result<bool, String> {
        let Some(first) = self.at(0).map(str::to_string) else {
            return Err("argument expected".into());
        };
        if let (Some(op), Some(right)) = (self.at(1), self.at(2))
            && BINARY.contains(&op)
        {
            let v = self.binary(&first, op, right)?;
            self.pos += 3;
            return Ok(v);
        }
        self.pos += 1;
        let more = self.at(0).is_some();
        if matches!(first.as_str(), "!" | "(") && more {
            self.depth += 1;
            if self.depth > MAX_TEST_DEPTH {
                return Err("expression too deep".into());
            }
            let v = if first == "!" {
                !self.term()?
            } else {
                let v = self.or()?;
                if !self.eat(")") {
                    return Err("`)' expected".into());
                }
                v
            };
            self.depth -= 1;
            return Ok(v);
        }
        let unary =
            first.len() == 2 && first.starts_with('-') && "nzefdsrwxLh".contains(&first[1..]);
        if unary && more {
            let value = self.args[self.pos].clone();
            self.pos += 1;
            return Ok(self.unary(&first[1..], &value));
        }
        Ok(!first.is_empty())
    }

    fn node(&self, path: &str) -> Option<&Node> {
        let s = self.session;
        s.path(path).and_then(|p| s.fs.get(&p, &s.cred())).ok()
    }

    fn unary(&self, op: &str, v: &str) -> bool {
        match op {
            "n" => !v.is_empty(),
            "z" => v.is_empty(),
            "e" => self.node(v).is_some(),
            "f" => self.node(v).is_some_and(|n| !n.is_dir()),
            "d" => self.node(v).is_some_and(Node::is_dir),
            "s" => self.node(v).is_some_and(|n| n.size() > 0),
            "r" | "w" | "x" => self.session.may(v, op.chars().next().unwrap_or('r')),
            _ => {
                let s = self.session;
                s.path(v)
                    .and_then(|p| s.fs.lget(&p, &s.cred()))
                    .is_ok_and(|n| !n.is_dir() && !n.is_file())
            }
        }
    }

    fn binary(&self, a: &str, op: &str, b: &str) -> Result<bool, String> {
        let number = |s: &str| {
            s.trim()
                .parse::<i64>()
                .map_err(|_| format!("{s}: integer expression expected"))
        };
        let time = |s: &str| self.node(s).map(|n| n.mtime);
        Ok(match op {
            "=" | "==" => a == b,
            "!=" => a != b,
            "<" => a < b,
            ">" => a > b,
            "-nt" => time(a) > time(b),
            "-ot" => time(a) < time(b),
            _ => {
                let (a, b) = (number(a)?, number(b)?);
                match op {
                    "-eq" => a == b,
                    "-ne" => a != b,
                    "-lt" => a < b,
                    "-le" => a <= b,
                    "-gt" => a > b,
                    _ => a >= b,
                }
            }
        })
    }
}
