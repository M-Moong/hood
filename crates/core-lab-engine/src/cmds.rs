//! 셸 명령 구현. 실습에 필요한 것만 있고, 모두 가상 파일시스템 안에서만 동작한다.
use std::hash::{BuildHasher, RandomState};

use crate::session::Session;
use crate::vfs::{self, Comps, Cred, Data, Errno, Node, R, W, X};

/// 명령 하나의 결과. `err`는 파이프로 흘리지 않고 화면에 바로 보인다.
#[derive(Default)]
pub struct CmdOut {
    pub out: String,
    pub err: String,
    pub code: i32,
    pub clear: bool,
}

impl CmdOut {
    pub(crate) fn ok(out: String) -> Self {
        Self {
            out,
            ..Self::default()
        }
    }

    pub(crate) fn fail(err: String, code: i32) -> Self {
        Self {
            err,
            code,
            ..Self::default()
        }
    }
}

pub const COMMANDS: &[&str] = &[
    "pwd", "ls", "cd", "cat", "echo", "mkdir", "touch", "mv", "cp", "rm", "chmod", "grep", "head",
    "tail", "wc", "whoami", "id", "clear", "help", "history", "sort", "uniq", "cut", "rmdir",
];

const HELP: &str = "\
Hood 실습 터미널 — 쓸 수 있는 명령
  pwd                 지금 있는 폴더 보기
  ls [-l -a -h -R -r -d]   파일 목록 (-l 자세히, -a 숨김까지, -R 하위 폴더까지)
  cd 폴더             폴더 이동 (cd ~ 내 홈, cd .. 위 폴더, cd - 직전 폴더)
  cat [-n] 파일       파일 내용 보기 (-n 줄 번호)
  echo [-n -e] 글자   글자 출력 (echo 글자 > 파일 : 저장, >> : 이어 쓰기)
  mkdir [-p -v] 폴더  폴더 만들기
  touch [-c] 파일     빈 파일 만들기
  mv [-i -n -f -v] 원본 대상      옮기기, 이름 바꾸기
  cp [-r -i -n -f -v] 원본 대상   복사 (폴더는 -r)
  rm [-r -f -i -d -v] 대상        삭제 (되돌릴 수 없어요)
  rmdir [-v] 폴더     빈 폴더 삭제
  chmod [-R -v] 모드 파일         권한 바꾸기 (예: chmod 600 파일, chmod u+x 파일)
  grep [-i -n -v -c -r -w -o -l -h -F] 글자 [파일]   글자가 든 줄 찾기
  head [-n N | -c N] [파일]  앞쪽 N줄      tail [-n N | -n +N | -c N] [파일]  뒤쪽
  wc [-l -w -c -m] [파일]    줄·단어·바이트·글자 수
  sort [-r -n -u] [파일]     줄 정렬 (-n 숫자 크기순, -r 거꾸로, -u 겹치는 줄 빼기)
  uniq [-c] [파일]           이어진 같은 줄 합치기 (-c 몇 번인지 세기)
  cut -f 번호 [-d 글자] [파일]  칸 골라내기 (예: cut -d' ' -f1 access.log)
  whoami, id          나는 누구인가
  history             입력한 명령 기록
  help                이 안내
  clear               화면 지우기
파이프(|)로 명령을 잇고 >, >>로 파일에 저장할 수 있어요.
a && b 는 a가 성공할 때만 b를, a ; b 는 차례로 둘 다 실행해요.
* 는 아무 글자나, ? 는 글자 하나예요 (예: ls *.txt). 따옴표 안에서는 글자 그대로예요.
Tab을 누르면 명령과 파일 이름을 이어 써 줘요.
변수($)와 입력 리다이렉트(<)는 아직 지원하지 않아요.
이 터미널은 앱 안의 시뮬레이션이에요. 진짜 컴퓨터의 파일은 건드리지 않아요.
";

const NETWORK: &[&str] = &[
    "curl",
    "wget",
    "ssh",
    "scp",
    "sftp",
    "nc",
    "ncat",
    "telnet",
    "ftp",
    "ping",
    "nmap",
    "traceroute",
    "nslookup",
    "dig",
];

fn errline(cmd: &str, what: &str, e: &Errno) -> String {
    format!("{cmd}: {what}: {}\n  → {}\n", e.en(), e.ko())
}

pub(crate) const ROOT_DENIED: [&str; 3] = [
    "맨 앞 / 는 최상위 폴더다. 네 따위 권한으론 못 쓴다, 애송이. 지금 폴더에 만들 거면 / 를 빼라.",
    "감히 최상위 폴더(/)를 넘봐? 거긴 네 놀이터가 아니다. 맨 앞 / 부터 떼고 다시 쳐라.",
    "크크, 맨 앞에 / 붙이면 최상위 폴더부터라는 것도 몰랐냐? 지금 폴더에 둘 거면 / 를 빼라, 햇병아리.",
];

/// 쓰기 대상에서 난 오류. `/이름`처럼 최상위 바로 아래가 거부되면 루트 경로를 짚는다.
pub(crate) fn write_errline(cmd: &str, what: &str, dest: &str, e: &Errno) -> String {
    let top = dest
        .strip_prefix('/')
        .is_some_and(|d| !d.trim_end_matches('/').contains('/'));
    if *e != Errno::Acces || !top {
        return errline(cmd, what, e);
    }
    let pick = RandomState::new().hash_one(dest) as usize % ROOT_DENIED.len();
    format!("{cmd}: {what}: {}\n  → {}\n", e.en(), ROOT_DENIED[pick])
}

pub(crate) fn unsupported_opt(cmd: &str, opt: &str, allowed: &str) -> String {
    let list: String = allowed.chars().map(|c| format!(" -{c}")).collect();
    let list = if list.is_empty() {
        String::new()
    } else {
        format!(" 지금 되는 옵션:{list}")
    };
    format!(
        "{cmd}: 이 실습에서는 아직 지원하지 않는 옵션이에요: {opt}\n  → 네 실수가 아니라 실습 터미널이 아직 못 하는 거예요.{list}\n"
    )
}

/// `-abc` 꼴 옵션을 모은 글자와 나머지 인자를 돌려준다. 허용하지 않는 옵션은 안내 문장이 오류다.
fn flags(cmd: &str, args: &[String], allowed: &str) -> Result<(String, Vec<String>), String> {
    let (mut fl, mut rest, mut opts) = (String::new(), Vec::new(), true);
    for a in args {
        if opts && a == "--" {
            opts = false;
        } else if opts && a.len() > 1 && a.starts_with('-') {
            for ch in a.trim_start_matches('-').chars() {
                if a.starts_with("--") || !allowed.contains(ch) {
                    let opt = if a.starts_with("--") {
                        a.clone()
                    } else {
                        format!("-{ch}")
                    };
                    return Err(unsupported_opt(cmd, &opt, allowed));
                }
                fl.push(ch);
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((fl, rest))
}

/// head/tail이 잘라 낼 범위.
enum Take {
    Lines(usize),
    /// `tail -n +N`: N번째 줄부터.
    From(usize),
    Bytes(usize),
}

/// head/tail의 `-n N`, `-nN`, `-N`, `-c N`, `-n +N`(tail)을 읽는다. 기본 10줄.
fn count_arg(cmd: &str, args: &[String]) -> Result<(Take, Vec<String>), String> {
    let (mut take, mut rest, mut i) = (Take::Lines(10), Vec::new(), 0);
    let num = |s: &str| {
        s.parse::<usize>().map_err(|_| {
            format!("{cmd}: invalid number of lines: '{s}'\n  → 줄 수는 숫자로 적어 주세요. 예: {cmd} -n 5 파일\n")
        })
    };
    while i < args.len() {
        let a = &args[i];
        if let Some(v) = a.strip_prefix("-n").or_else(|| a.strip_prefix("-c")) {
            let v = if v.is_empty() {
                i += 1;
                args.get(i).map_or("", String::as_str)
            } else {
                v
            };
            take = if a.starts_with("-c") {
                Take::Bytes(num(v)?)
            } else {
                match v.strip_prefix('+') {
                    Some(from) if cmd == "tail" => Take::From(num(from)?),
                    _ => Take::Lines(num(v)?),
                }
            };
        } else if a.starts_with('-') && a.len() > 1 && a[1..].bytes().all(|b| b.is_ascii_digit()) {
            take = Take::Lines(num(&a[1..])?);
        } else {
            rest.push(a.clone());
        }
        i += 1;
    }
    Ok((take, rest))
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

/// `cut`의 `-d`, `-f`를 읽는다. (구분자, 고를 범위들, 파일들)
#[allow(clippy::type_complexity)]
fn cut_args(args: &[String]) -> Result<(char, Vec<(usize, usize)>, Vec<String>), String> {
    let (mut delim, mut list, mut files) = ('\t', None, Vec::new());
    let (mut it, mut opts) = (args.iter(), true);
    while let Some(a) = it.next() {
        if opts && a == "--" {
            opts = false;
            continue;
        }
        if !opts || a.len() < 2 || !a.starts_with('-') {
            files.push(a.clone());
            continue;
        }
        let Some(name @ ('d' | 'f')) = a.chars().nth(1) else {
            let opt: String = if a.starts_with("--") {
                a.clone()
            } else {
                a.chars().take(2).collect()
            };
            return Err(unsupported_opt("cut", &opt, "df"));
        };
        let value = match &a[2..] {
            "" => it.next().ok_or_else(|| {
                format!("cut: option requires an argument -- '{name}'\n  → -{name} 뒤에 값을 적어 주세요. 예: cut -d' ' -f1 파일\n")
            })?,
            v => v,
        };
        if name == 'f' {
            list = Some(field_list(value)?);
            continue;
        }
        let mut chars = value.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => delim = c,
            _ => return Err("cut: the delimiter must be a single character\n  → -d에는 글자 하나만 적어 주세요. 예: cut -d' ' -f1 파일\n".into()),
        }
    }
    let list = list.ok_or("cut: you must specify a list of bytes, characters, or fields\n  → -f로 몇 번째 칸인지 알려 주세요. 예: cut -d' ' -f1 파일\n")?;
    Ok((delim, list, files))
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

/// `echo -e`가 바꾸는 `\n`, `\t`, `\\`.
fn unescape(s: &str) -> String {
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
            Some('\\') => out.push('\\'),
            other => {
                out.push('\\');
                out.extend(other);
            }
        }
    }
    out
}

/// `ls -h`의 크기: 1024 단위, 올림.
fn human(n: usize) -> String {
    if n < 1024 {
        return n.to_string();
    }
    let (mut v, mut unit) = (n as f64 / 1024.0, 'K');
    if v >= 1024.0 {
        (v, unit) = (v / 1024.0, 'M');
    }
    if v < 10.0 {
        format!("{:.1}{unit}", (v * 10.0).ceil() / 10.0)
    } else {
        format!("{}{unit}", v.ceil())
    }
}

/// `line`에서 `needle`(글자 단위)이 나오는 바이트 범위들. 겹치지 않게 왼쪽부터.
fn matches_in(line: &str, needle: &[char], ci: bool, word: bool) -> Vec<(usize, usize)> {
    let fold = |c: char| {
        if ci {
            c.to_lowercase().next().unwrap_or(c)
        } else {
            c
        }
    };
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let is_word = |i: usize| {
        chars
            .get(i)
            .is_some_and(|(_, c)| c.is_alphanumeric() || *c == '_')
    };
    let at = |i: usize| chars.get(i).map_or(line.len(), |c| c.0);
    let (mut found, mut i, n) = (Vec::new(), 0, needle.len());
    while i + n <= chars.len() {
        let hit = chars[i..i + n]
            .iter()
            .zip(needle)
            .all(|((_, a), b)| fold(*a) == fold(*b))
            && !(word && ((i > 0 && is_word(i - 1)) || is_word(i + n)));
        if hit {
            found.push((at(i), at(i + n)));
        }
        i += if hit { n.max(1) } else { 1 };
    }
    found
}

/// 진짜 grep이라면 정규식으로 읽었을 글자가 들어 있는가.
fn looks_regex(p: &str) -> bool {
    p.starts_with('^')
        || p.ends_with('$')
        || p.contains('\\')
        || p.contains(".*")
        || p.contains(".+")
        || p.contains(".?")
        || p.find('*').is_some_and(|i| i > 0)
        || p.find('[').is_some_and(|i| p[i..].contains(']'))
}

fn perm_string(n: &Node) -> String {
    let mut s = String::from(if n.is_dir() { 'd' } else { '-' });
    for shift in [6, 3, 0] {
        let bits = (n.mode >> shift) & 7;
        for (bit, ch) in [(R, 'r'), (W, 'w'), (X, 'x')] {
            s.push(if bits & bit != 0 { ch } else { '-' });
        }
    }
    s
}

/// 글자 하나 추가·삭제·바꿈과 이웃한 두 글자 맞바꿈을 1로 세는 거리.
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    d[0] = (0..=b.len()).collect();
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let sub = d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = sub.min(d[i - 1][j] + 1).min(d[i][j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

/// 출력이 한도를 넘었는가(여러 파일을 처리하는 반복문을 일찍 멈추는 데 쓴다).
fn full(out: &str, cap: usize) -> bool {
    out.len() > cap
}

/// chmod 모드 문자열(8진수 또는 u+x 같은 기호 표기)을 현재 모드에 적용한다.
fn apply_mode(spec: &str, cur: u16) -> Option<u16> {
    if !spec.is_empty() && spec.bytes().all(|b| b.is_ascii_digit()) {
        return crate::def::parse_mode(spec);
    }
    let mut mode = cur;
    for clause in spec.split(',') {
        let mut chars = clause.chars().peekable();
        let mut who = Vec::new();
        while let Some(&c) = chars.peek() {
            match c {
                'u' => who.push(6),
                'g' => who.push(3),
                'o' => who.push(0),
                'a' => who.extend([6, 3, 0]),
                _ => break,
            }
            chars.next();
        }
        if who.is_empty() {
            who = vec![6, 3, 0];
        }
        let mut ops = 0;
        while let Some(op) = chars.next_if(|c| matches!(c, '+' | '-' | '=')) {
            ops += 1;
            let mut bits = 0;
            while let Some(c) = chars.next_if(|c| matches!(c, 'r' | 'w' | 'x')) {
                bits |= match c {
                    'r' => R,
                    'w' => W,
                    _ => X,
                };
            }
            for &shift in &who {
                let mask = bits << shift;
                mode = match op {
                    '+' => mode | mask,
                    '-' => mode & !mask,
                    _ => (mode & !(7 << shift)) | mask,
                };
            }
        }
        if ops == 0 || chars.next().is_some() {
            return None;
        }
    }
    Some(mode)
}

impl Session {
    fn path(&self, s: &str) -> Result<Comps, Errno> {
        vfs::normalize(&self.cwd, s, self.limits.max_depth)
    }

    fn cred(&self) -> Cred {
        self.acc.cred(self.uid)
    }

    fn gid(&self) -> u32 {
        self.acc.primary_gid(self.uid)
    }

    /// 지금 폴더이거나 그 위 폴더인가(지우거나 옮기면 터미널이 길을 잃는다).
    fn holds_cwd(&self, p: &[String]) -> bool {
        self.cwd.starts_with(p)
    }

    /// `p`와 그 아래 전부를 (보여 줄 이름, 경로, 폴더인가)로 훑는다. 읽을 수 없는 폴더는 `err`에 남긴다.
    fn walk(
        &self,
        cmd: &str,
        label: &str,
        p: Comps,
        err: &mut String,
    ) -> Vec<(String, Comps, bool)> {
        let cred = self.cred();
        let (mut found, mut stack) = (Vec::new(), vec![(label.to_string(), p)]);
        while let Some((label, p)) = stack.pop() {
            let dir = self.fs.get(&p, &cred).is_ok_and(Node::is_dir);
            if dir {
                match self.fs.list(&p, &cred) {
                    Ok(kids) => stack.extend(kids.keys().rev().map(|k| {
                        let child = [p.clone(), vec![k.clone()]].concat();
                        (format!("{}/{k}", label.trim_end_matches('/')), child)
                    })),
                    Err(e) => err.push_str(&errline(cmd, &label, &e)),
                }
            }
            found.push((label, p, dir));
        }
        found
    }

    pub(crate) fn exec(&mut self, name: &str, args: &[String], stdin: Option<&str>) -> CmdOut {
        match name {
            "pwd" => CmdOut::ok(format!("{}\n", vfs::display(&self.cwd))),
            "whoami" => CmdOut::ok(format!("{}\n", self.user_name())),
            "id" => self.cmd_id(args),
            "clear" => CmdOut {
                clear: true,
                ..CmdOut::default()
            },
            "help" => {
                let curl = if self.http.is_empty() {
                    ""
                } else {
                    crate::http::HELP
                };
                let sqlite = if self.sqlite.is_some() {
                    crate::sqlite::HELP
                } else {
                    ""
                };
                CmdOut::ok(format!("{HELP}{curl}{sqlite}"))
            }
            "curl" if !self.http.is_empty() => self.cmd_curl(args),
            "sqlite3" if self.sqlite.is_some() => self.cmd_sqlite3(args),
            "history" => CmdOut::ok(
                self.history
                    .iter()
                    .enumerate()
                    .map(|(i, l)| format!("{:>5}  {l}\n", i + 1))
                    .collect(),
            ),
            "echo" => self.cmd_echo(args),
            "ls" => self.cmd_ls(args),
            "cd" => self.cmd_cd(args),
            "cat" => self.cmd_cat(args, stdin),
            "mkdir" => self.cmd_mkdir(args),
            "touch" => self.cmd_touch(args),
            "rm" => self.cmd_rm(args),
            "rmdir" => self.cmd_rmdir(args),
            "cp" | "mv" => self.cmd_cp_mv(name == "mv", args),
            "chmod" => self.cmd_chmod(args),
            "grep" => self.cmd_grep(args, stdin),
            "head" | "tail" => self.cmd_head_tail(name == "head", args, stdin),
            "wc" => self.cmd_wc(args, stdin),
            "sort" => self.cmd_sort(args, stdin),
            "uniq" => self.cmd_uniq(args, stdin),
            "cut" => self.cmd_cut(args, stdin),
            _ => self.unknown(name),
        }
    }

    fn unknown(&self, name: &str) -> CmdOut {
        let mut msg = format!(
            "bash: {name}: command not found\n  → '{name}'은(는) 이 실습에서 쓸 수 없는 명령이에요."
        );
        // 자주 찾는 명령은 엉뚱한 오타 추천 대신 대신할 방법을 알려 준다.
        let instead = match name {
            "find" => Some(" 파일 목록은 ls -R, 파일 속 글자 찾기는 grep -r 글자 를 써 보세요."),
            "man" => Some(" 명령 설명은 help로 볼 수 있어요."),
            _ => None,
        };
        if let Some(tip) = instead {
            msg.push_str(tip);
            msg.push('\n');
            return CmdOut::fail(msg, 127);
        }
        let max = if name.chars().count() >= 4 { 2 } else { 1 };
        if let Some(near) = COMMANDS.iter().find(|c| edit_distance(name, c) <= max) {
            msg.push_str(&format!(" 혹시 '{near}'을(를) 말씀하셨나요?"));
        }
        if NETWORK.contains(&name) {
            msg.push_str(" 실습 환경은 외부 네트워크에 연결하지 않아요.");
        }
        msg.push_str(" help로 쓸 수 있는 명령을 볼 수 있어요.\n");
        CmdOut::fail(msg, 127)
    }

    fn user_name(&self) -> &str {
        self.acc.user_name(self.uid).unwrap_or("?")
    }

    fn cmd_id(&self, args: &[String]) -> CmdOut {
        if !args.is_empty() {
            return CmdOut::fail("id: 이 실습에서는 아직 지원하지 않는 옵션·인자예요. 네 실수가 아니에요. 지금은 id만 쓸 수 있어요.\n".into(), 1);
        }
        let c = self.cred();
        let name = |g: u32| format!("{g}({})", self.acc.group_name(g).unwrap_or("?"));
        let groups: Vec<_> = c.gids.iter().map(|g| name(*g)).collect();
        CmdOut::ok(format!(
            "uid={}({}) gid={} groups={}\n",
            self.uid,
            self.user_name(),
            name(self.gid()),
            groups.join(",")
        ))
    }

    fn cmd_echo(&self, args: &[String]) -> CmdOut {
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
        let text = rest.join(" ");
        CmdOut::ok(format!(
            "{}{}",
            if escape { unescape(&text) } else { text },
            if newline { "\n" } else { "" }
        ))
    }

    fn cmd_cd(&mut self, args: &[String]) -> CmdOut {
        if args.len() > 1 {
            return CmdOut::fail("bash: cd: 폴더 이름은 하나만 적어 주세요.\n".into(), 1);
        }
        let target = args.first().map_or("~", String::as_str);
        let home = vfs::display(&self.home);
        let old = self.prev.as_deref().map(vfs::display);
        let back = target == "-";
        let target = match target {
            "~" => home.as_str(),
            "-" => match &old {
                Some(p) => p,
                None => {
                    return CmdOut::fail(
                        "bash: cd: OLDPWD not set\n  → 아직 직전 폴더가 없어요.\n".into(),
                        1,
                    );
                }
            },
            t => t,
        };
        let cred = self.cred();
        let result = self.path(target).and_then(|p| {
            let n = self.fs.get(&p, &cred)?;
            if !n.is_dir() {
                Err(Errno::NotDir)
            } else if !cred.allows(n, X) {
                Err(Errno::Acces)
            } else {
                Ok(p)
            }
        });
        match result {
            Ok(p) => {
                self.prev = Some(std::mem::replace(&mut self.cwd, p));
                // `cd -`는 간 곳을 알려 준다.
                CmdOut::ok(if back {
                    format!("{target}\n")
                } else {
                    String::new()
                })
            }
            Err(e) => CmdOut::fail(errline("bash: cd", target, &e), 1),
        }
    }

    fn long_line(&self, rows: &[(String, &Node)], short: bool) -> String {
        let cells: Vec<[String; 5]> = rows
            .iter()
            .map(|(_, n)| {
                let links = match &n.data {
                    Data::File(_) => 1,
                    Data::Dir(ch) => 2 + ch.values().filter(|c| c.is_dir()).count(),
                };
                [
                    perm_string(n),
                    links.to_string(),
                    self.acc
                        .user_name(n.uid)
                        .map_or(n.uid.to_string(), str::to_string),
                    self.acc
                        .group_name(n.gid)
                        .map_or(n.gid.to_string(), str::to_string),
                    if short {
                        human(n.size())
                    } else {
                        n.size().to_string()
                    },
                ]
            })
            .collect();
        let width = |i: usize| cells.iter().map(|c| c[i].len()).max().unwrap_or(0);
        let (wl, wo, wg, ws) = (width(1), width(2), width(3), width(4));
        let mut out = String::new();
        for (c, (name, _)) in cells.iter().zip(rows) {
            out.push_str(&format!(
                "{} {:>wl$} {:<wo$} {:<wg$} {:>ws$} Dec  9 09:00 {name}\n",
                c[0], c[1], c[2], c[3], c[4]
            ));
        }
        out
    }

    fn cmd_ls(&self, args: &[String]) -> CmdOut {
        let (fl, mut ops) = match flags("ls", args, "lahRr1d") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let (long, all) = (fl.contains('l'), fl.contains('a'));
        let (short, deep) = (fl.contains('h'), fl.contains('R'));
        let (reverse, itself) = (fl.contains('r'), fl.contains('d'));
        if ops.is_empty() {
            ops.push(".".into());
        }
        let cred = self.cred();
        let (mut out, mut err, mut code) = (String::new(), String::new(), 0);
        let (mut files, mut dirs) = (Vec::new(), Vec::new());
        for op in &ops {
            match self
                .path(op)
                .and_then(|p| Ok((self.fs.get(&p, &cred)?.is_dir(), p)))
            {
                Ok((true, p)) if !itself => dirs.push((op.clone(), p)),
                Ok((_, p)) => files.push((op, p)),
                Err(e) => {
                    err.push_str(&errline("ls", &format!("cannot access '{op}'"), &e));
                    code = 2;
                }
            }
        }
        let render = |rows: Vec<(String, &Node)>| {
            if long {
                self.long_line(&rows, short)
            } else {
                rows.iter().map(|(n, _)| format!("{n}\n")).collect()
            }
        };
        let rows: Vec<_> = files
            .iter()
            .filter_map(|(op, p)| Some(((*op).clone(), self.fs.get(p, &cred).ok()?)))
            .collect();
        let mut rows = rows;
        if reverse {
            rows.reverse();
        }
        out.push_str(&render(rows));
        let headers = ops.len() > 1 || deep;
        // 스택이라 뒤에서부터 꺼낸다.
        dirs.reverse();
        while let Some((op, p)) = dirs.pop() {
            if full(&out, self.limits.max_output) {
                break;
            }
            let p = &p;
            let list = match self.fs.list(p, &cred) {
                Ok(l) => l,
                Err(e) => {
                    err.push_str(&errline("ls", &format!("cannot open directory '{op}'"), &e));
                    code = 2;
                    continue;
                }
            };
            if headers {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(&format!("{op}:\n"));
            }
            let mut rows: Vec<(String, &Node)> = Vec::new();
            if all {
                let me = self.fs.get(p, &cred);
                let up = self.fs.get(&p[..p.len().saturating_sub(1)], &cred);
                rows.extend(me.ok().map(|n| (".".to_string(), n)));
                rows.extend(up.ok().map(|n| ("..".to_string(), n)));
            }
            let mut kids: Vec<_> = list
                .iter()
                .filter(|(n, _)| all || !n.starts_with('.'))
                .map(|(n, node)| (n.clone(), node))
                .collect();
            kids.sort_by_key(|(n, _)| (n.trim_start_matches('.').to_lowercase(), n.clone()));
            if deep {
                dirs.extend(kids.iter().rev().filter(|(_, n)| n.is_dir()).map(|(n, _)| {
                    let label = format!("{}/{n}", op.trim_end_matches('/'));
                    (label, [p.clone(), vec![n.clone()]].concat())
                }));
            }
            rows.extend(kids);
            if reverse {
                rows.reverse();
            }
            out.push_str(&render(rows));
        }
        CmdOut {
            out,
            err,
            code,
            clear: false,
        }
    }

    fn cmd_cat(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let (fl, ops) = match flags("cat", args, "n") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let number = |s: &str| -> String {
            if !fl.contains('n') {
                return s.to_string();
            }
            s.split_inclusive('\n')
                .enumerate()
                .map(|(i, l)| format!("{:>6}\t{l}", i + 1))
                .collect()
        };
        if ops.is_empty() {
            return match stdin {
                Some(s) => CmdOut::ok(number(s)),
                None => CmdOut::fail("cat: 파일 이름을 적어 주세요. 예: cat memo.txt\n".into(), 1),
            };
        }
        let cred = self.cred();
        let (mut out, mut err, mut code) = (String::new(), String::new(), 0);
        for op in &ops {
            if full(&out, self.limits.max_output) {
                break;
            }
            match self.path(op).and_then(|p| self.fs.read(&p, &cred)) {
                Ok(t) => out.push_str(t),
                Err(e) => {
                    err.push_str(&errline("cat", op, &e));
                    code = 1;
                }
            }
        }
        CmdOut {
            out: number(&out),
            err,
            code,
            clear: false,
        }
    }

    fn cmd_mkdir(&mut self, args: &[String]) -> CmdOut {
        let (fl, ops) = match flags("mkdir", args, "pv") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if ops.is_empty() {
            return CmdOut::fail(
                "mkdir: 만들 폴더 이름을 적어 주세요. 예: mkdir notes\n".into(),
                1,
            );
        }
        let (cred, gid) = (self.cred(), self.gid());
        let (mut out, mut err) = (String::new(), String::new());
        let created = |out: &mut String, name: &str| {
            if fl.contains('v') {
                out.push_str(&format!("mkdir: created directory '{name}'\n"));
            }
        };
        for op in &ops {
            let res = self.path(op).and_then(|p| {
                if !fl.contains('p') {
                    self.fs.mkdir(&p, &cred, gid)?;
                    created(&mut out, op);
                    return Ok(());
                }
                for end in 1..=p.len() {
                    match self.fs.mkdir(&p[..end], &cred, gid) {
                        Err(Errno::Exist) if self.fs.get(&p[..end], &cred)?.is_dir() => {}
                        r => {
                            r?;
                            created(&mut out, &vfs::display(&p[..end]));
                        }
                    }
                }
                Ok(())
            });
            if let Err(e) = res {
                err.push_str(&write_errline(
                    "mkdir",
                    &format!("cannot create directory '{op}'"),
                    op,
                    &e,
                ));
            }
        }
        CmdOut {
            out,
            code: i32::from(!err.is_empty()),
            err,
            clear: false,
        }
    }

    fn cmd_touch(&mut self, args: &[String]) -> CmdOut {
        let (fl, ops) = match flags("touch", args, "c") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if ops.is_empty() {
            return CmdOut::fail(
                "touch: 파일 이름을 적어 주세요. 예: touch memo.txt\n".into(),
                1,
            );
        }
        let (cred, gid) = (self.cred(), self.gid());
        let mut err = String::new();
        for op in &ops {
            let res = self.path(op).and_then(|p| match self.fs.get(&p, &cred) {
                Ok(_) => Ok(()),
                Err(Errno::NoEnt) if fl.contains('c') => Ok(()),
                Err(Errno::NoEnt) => self.fs.write(&p, "", true, &cred, gid),
                Err(e) => Err(e),
            });
            if let Err(e) = res {
                err.push_str(&write_errline(
                    "touch",
                    &format!("cannot touch '{op}'"),
                    op,
                    &e,
                ));
            }
        }
        CmdOut {
            code: i32::from(!err.is_empty()),
            err,
            ..CmdOut::default()
        }
    }

    fn cmd_rm(&mut self, args: &[String]) -> CmdOut {
        let (fl, ops) = match flags("rm", args, "rRfidv") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        // -i와 -f는 나중에 적은 쪽이 이긴다.
        let last = fl.chars().rfind(|c| matches!(c, 'i' | 'f'));
        let (recursive, force) = (fl.contains(['r', 'R']), last == Some('f'));
        if ops.is_empty() {
            return if force {
                CmdOut::default()
            } else {
                CmdOut::fail("rm: 지울 대상을 적어 주세요. 예: rm memo.txt\n".into(), 1)
            };
        }
        let cred = self.cred();
        let (mut out, mut err) = (String::new(), String::new());
        for op in &ops {
            let what = format!("cannot remove '{op}'");
            let mut removed = Vec::new();
            let res = self.path(op).and_then(|p| {
                if p.is_empty() {
                    return Err(Errno::Other(
                        "it is dangerous to operate recursively on '/'",
                        "맨 위(/)는 지울 수 없어요.",
                    ));
                }
                if self.holds_cwd(&p) {
                    return Err(Errno::Other(
                        "Device or resource busy",
                        "지금 있는 폴더(또는 그 위 폴더)는 지울 수 없어요. cd로 다른 곳에 가서 지우세요.",
                    ));
                }
                let n = self.fs.get(&p, &cred)?;
                if n.is_dir() && !recursive {
                    if !fl.contains('d') {
                        return Err(Errno::IsDir);
                    }
                    if matches!(&n.data, Data::Dir(ch) if !ch.is_empty()) {
                        return Err(Errno::NotEmpty);
                    }
                }
                if last == Some('i') {
                    return Err(Errno::Other(
                        "-i asks before removing; not removed",
                        "이 실습은 되묻는 질문에 답을 받을 수 없어 지우지 않았어요. 지우려면 -i를 빼고 다시 치세요.",
                    ));
                }
                if fl.contains('v') {
                    removed = self.walk("rm", op, p.clone(), &mut String::new());
                }
                self.fs.remove(&p, &cred)
            });
            match res {
                Err(Errno::NoEnt) if force => {}
                Err(e @ Errno::IsDir) => {
                    err.push_str(&errline("rm", &what, &e));
                    err.push_str("  → 폴더를 지우려면 rm -r를 쓰세요.\n");
                }
                Err(e) => err.push_str(&errline("rm", &what, &e)),
                Ok(()) => {
                    for (name, _, dir) in removed.iter().rev() {
                        let kind = if *dir { "directory " } else { "" };
                        out.push_str(&format!("removed {kind}'{name}'\n"));
                    }
                }
            }
        }
        CmdOut {
            out,
            code: i32::from(!err.is_empty()),
            err,
            clear: false,
        }
    }

    fn cmd_rmdir(&mut self, args: &[String]) -> CmdOut {
        let (fl, ops) = match flags("rmdir", args, "v") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if ops.is_empty() {
            return CmdOut::fail(
                "rmdir: 지울 폴더 이름을 적어 주세요. 예: rmdir notes\n".into(),
                1,
            );
        }
        let cred = self.cred();
        let (mut out, mut err) = (String::new(), String::new());
        for op in &ops {
            let res = self.path(op).and_then(|p| {
                if self.holds_cwd(&p) {
                    return Err(Errno::Other(
                        "Device or resource busy",
                        "지금 있는 폴더(또는 그 위 폴더)는 지울 수 없어요. cd로 다른 곳에 가서 지우세요.",
                    ));
                }
                match &self.fs.get(&p, &cred)?.data {
                    Data::File(_) => return Err(Errno::NotDir),
                    Data::Dir(ch) if !ch.is_empty() => return Err(Errno::NotEmpty),
                    Data::Dir(_) => {}
                }
                self.fs.remove(&p, &cred)
            });
            match res {
                Ok(()) if fl.contains('v') => {
                    out.push_str(&format!("rmdir: removing directory, '{op}'\n"));
                }
                Ok(()) => {}
                Err(e) => err.push_str(&errline("rmdir", &format!("failed to remove '{op}'"), &e)),
            }
        }
        CmdOut {
            out,
            code: i32::from(!err.is_empty()),
            err,
            clear: false,
        }
    }

    fn cmd_cp_mv(&mut self, is_mv: bool, args: &[String]) -> CmdOut {
        let cmd = if is_mv { "mv" } else { "cp" };
        let (fl, ops) = match flags(cmd, args, if is_mv { "infv" } else { "rRinfv" }) {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if ops.len() < 2 {
            return CmdOut::fail(
                format!("{cmd}: 원본과 대상을 모두 적어 주세요. 예: {cmd} memo.txt backup.txt\n"),
                1,
            );
        }
        let (cred, gid) = (self.cred(), self.gid());
        let (dest_arg, sources) = ops.split_last().expect("두 개 이상");
        let dest = match self.path(dest_arg) {
            Ok(d) => d,
            Err(e) => return CmdOut::fail(errline(cmd, dest_arg, &e), 1),
        };
        let dest_is_dir = self.fs.get(&dest, &cred).is_ok_and(Node::is_dir);
        if sources.len() > 1 && !dest_is_dir {
            return CmdOut::fail(
                format!(
                    "{cmd}: target '{dest_arg}' is not a directory\n  → 여러 개를 옮길 때 마지막은 폴더여야 해요.\n"
                ),
                1,
            );
        }
        // -i, -n, -f는 나중에 적은 쪽이 이긴다.
        let last = fl.chars().rfind(|c| matches!(c, 'i' | 'n' | 'f'));
        let (mut out, mut err) = (String::new(), String::new());
        for src_arg in sources {
            let what = format!(
                "cannot {} '{src_arg}' to '{dest_arg}'",
                if is_mv { "move" } else { "copy" }
            );
            let res = self.path(src_arg).and_then(|src| {
                let target = match (dest_is_dir, src.last()) {
                    (true, Some(name)) => [dest.clone(), vec![name.clone()]].concat(),
                    (true, None) => return Err(Errno::Acces),
                    (false, _) => dest.clone(),
                };
                let exists = self.fs.get(&target, &cred).is_ok_and(|n| !n.is_dir());
                if exists && matches!(last, Some('i' | 'n')) {
                    self.fs.get(&src, &cred)?;
                    return match last {
                        Some('n') => Ok(()),
                        _ => Err(Errno::Other(
                            "-i asks before overwriting; not overwritten",
                            "이 실습은 되묻는 질문에 답을 받을 수 없어 덮어쓰지 않았어요. 덮어쓰려면 -i를 빼고 다시 치세요.",
                        )),
                    };
                }
                let shown = match (dest_is_dir, src.last()) {
                    (true, Some(name)) => format!("{}/{name}", dest_arg.trim_end_matches('/')),
                    _ => dest_arg.clone(),
                };
                let verbose = fl.contains('v');
                if is_mv {
                    if self.holds_cwd(&src) {
                        return Err(Errno::Other(
                            "Device or resource busy",
                            "지금 있는 폴더(또는 그 위 폴더)는 옮길 수 없어요.",
                        ));
                    }
                    self.fs.rename(&src, &target, &cred)?;
                    if verbose {
                        out.push_str(&format!("renamed '{src_arg}' -> '{shown}'\n"));
                    }
                    Ok(())
                } else {
                    if self.fs.get(&src, &cred)?.is_dir() && !fl.contains(['r', 'R']) {
                        return Err(Errno::Other(
                            "-r not specified; omitting directory",
                            "폴더를 복사하려면 cp -r를 쓰세요.",
                        ));
                    }
                    self.fs.copy(&src, &target, &cred, gid)?;
                    if verbose {
                        for (name, ..) in self.walk(cmd, src_arg, src, &mut String::new()) {
                            let rest = &name[src_arg.trim_end_matches('/').len().min(name.len())..];
                            out.push_str(&format!("'{name}' -> '{shown}{rest}'\n"));
                        }
                    }
                    Ok(())
                }
            });
            if let Err(e) = res {
                // 원본 때문에 거부된 경우는 기존 안내를 쓴다.
                err.push_str(&if self.fs.writable(&dest, &cred) {
                    errline(cmd, &what, &e)
                } else {
                    write_errline(cmd, &what, dest_arg, &e)
                });
            }
        }
        CmdOut {
            out,
            code: i32::from(!err.is_empty()),
            err,
            clear: false,
        }
    }

    fn cmd_chmod(&mut self, args: &[String]) -> CmdOut {
        // 모드가 `-w`처럼 `-`로 시작할 수 있어 `flags`를 쓰지 않는다.
        let (mut args, mut recursive, mut verbose) = (args, false, false);
        while let Some((a, tail)) = args.split_first() {
            let Some(fl) = a.strip_prefix('-').filter(|f| !f.is_empty()) else {
                break;
            };
            if fl.chars().all(|c| "Rv".contains(c)) {
                recursive |= fl.contains('R');
                verbose |= fl.contains('v');
                args = tail;
            } else if fl.chars().all(|c| "rwxugoa,+-=".contains(c)) {
                break;
            } else {
                return CmdOut::fail(unsupported_opt("chmod", a, "Rv"), 1);
            }
        }
        let Some((spec, ops)) = args.split_first().filter(|(_, o)| !o.is_empty()) else {
            return CmdOut::fail(
                "chmod: 모드와 파일을 적어 주세요. 예: chmod 600 memo.txt, chmod u+x run.sh\n"
                    .into(),
                1,
            );
        };
        if apply_mode(spec, 0).is_none() {
            return CmdOut::fail(
                format!(
                    "chmod: invalid mode: '{spec}'\n  → 숫자 3자리(예: 644, 755) 또는 u+x, go-w, a=r 같은 형식으로 적어 주세요.\n"
                ),
                1,
            );
        }
        let cred = self.cred();
        let (mut out, mut err) = (String::new(), String::new());
        for op in ops {
            let mut stack = match self.path(op) {
                Ok(p) => vec![(op.clone(), p)],
                Err(e) => {
                    err.push_str(&errline("chmod", op, &e));
                    continue;
                }
            };
            // 폴더를 먼저 바꾸고 그 안으로 들어간다(실제 chmod -R과 같다).
            while let Some((name, p)) = stack.pop() {
                let res = self.fs.get(&p, &cred).map(|n| n.mode).and_then(|cur| {
                    let new = apply_mode(spec, cur).unwrap_or(cur);
                    self.fs.set_mode(&p, new, &cred)?;
                    Ok((cur, new))
                });
                match res {
                    Ok((cur, new)) if verbose => out.push_str(&if cur == new {
                        format!("mode of '{name}' retained as {new:04o}\n")
                    } else {
                        format!("mode of '{name}' changed from {cur:04o} to {new:04o}\n")
                    }),
                    Ok(_) => {}
                    Err(e) => {
                        let what = format!("changing permissions of '{name}'");
                        err.push_str(&errline("chmod", &what, &e));
                    }
                }
                if !recursive || !self.fs.get(&p, &cred).is_ok_and(Node::is_dir) {
                    continue;
                }
                match self.fs.list(&p, &cred) {
                    Ok(kids) => stack.extend(kids.keys().rev().map(|k| {
                        let child = [p.clone(), vec![k.clone()]].concat();
                        (format!("{}/{k}", name.trim_end_matches('/')), child)
                    })),
                    Err(e) => err.push_str(&errline("chmod", &name, &e)),
                }
            }
        }
        CmdOut {
            out,
            code: i32::from(!err.is_empty()),
            err,
            clear: false,
        }
    }

    /// 파일 인자 또는 표준 입력의 (이름, 내용) 목록. 오류는 안내 문장.
    fn inputs(
        &self,
        cmd: &str,
        ops: &[String],
        stdin: Option<&str>,
        err: &mut String,
    ) -> Result<Vec<(String, String)>, String> {
        if ops.is_empty() {
            return match stdin {
                Some(s) => Ok(vec![(String::new(), s.to_string())]),
                None => Err(format!(
                    "{cmd}: 파일 이름을 적어 주세요. 예: {cmd} auth.log\n"
                )),
            };
        }
        let cred = self.cred();
        let mut v = Vec::new();
        for op in ops {
            match self.path(op).and_then(|p| self.fs.read(&p, &cred)) {
                Ok(t) => v.push((op.clone(), t.to_string())),
                Err(e) => err.push_str(&errline(cmd, op, &e)),
            }
        }
        Ok(v)
    }

    /// `grep -r`의 입력: 폴더는 속의 파일 전부로 바꾼다.
    fn tree_inputs(&self, ops: &[String], err: &mut String) -> Vec<(String, String)> {
        let cred = self.cred();
        let here = [".".to_string()];
        // 대상을 안 적으면 지금 폴더이고, 이름 앞에 `./`를 붙이지 않는다.
        let (ops, bare) = if ops.is_empty() {
            (&here[..], true)
        } else {
            (ops, false)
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
                if dir {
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

    fn cmd_grep(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let (fl, ops) = match flags("grep", args, "invcrRwolhF") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let Some((pattern, files)) = ops.split_first() else {
            return CmdOut::fail(
                "grep: 찾을 글자를 적어 주세요. 예: grep Failed auth.log\n".into(),
                2,
            );
        };
        let has = |c: char| fl.contains(c);
        let recursive = fl.contains(['r', 'R']);
        let mut err = String::new();
        let inputs = if recursive && (!files.is_empty() || stdin.is_none()) {
            self.tree_inputs(files, &mut err)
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
        let named = !has('h') && (inputs.len() > 1 || from_dir);
        let needle: Vec<char> = pattern.chars().collect();
        let (mut out, mut matched, mut hit) = (String::new(), false, false);
        for (name, text) in &inputs {
            let prefix = if named {
                format!("{name}:")
            } else {
                String::new()
            };
            let mut count = 0;
            for (i, line) in text.lines().enumerate() {
                let found = matches_in(line, &needle, has('i'), has('w'));
                hit |= !found.is_empty();
                if found.is_empty() != has('v') {
                    continue;
                }
                matched = true;
                count += 1;
                if has('c') || has('l') {
                    continue;
                }
                let number = if has('n') {
                    format!("{}:", i + 1)
                } else {
                    String::new()
                };
                if !has('o') {
                    out.push_str(&format!("{prefix}{number}{line}\n"));
                } else if !has('v') {
                    for (from, to) in found.into_iter().filter(|(a, b)| a < b) {
                        out.push_str(&format!("{prefix}{number}{}\n", &line[from..to]));
                    }
                }
            }
            if has('l') {
                if count > 0 {
                    let name = if name.is_empty() {
                        "(standard input)"
                    } else {
                        name
                    };
                    out.push_str(&format!("{name}\n"));
                }
            } else if has('c') {
                out.push_str(&format!("{prefix}{count}\n"));
            }
            if full(&out, self.limits.max_output) {
                break;
            }
        }
        let code = if !err.is_empty() {
            2
        } else {
            i32::from(!matched)
        };
        // 정규식처럼 보이는 글자를 하나도 못 찾았으면 조용히 넘기지 않는다.
        if !hit && !has('F') && looks_regex(pattern) {
            err.push_str(&format!(
                "grep: '{pattern}'은(는) 글자 그대로 찾았고, 그런 글자가 없어요.\n  → 이 실습의 grep은 정규식(. * ^ $ [ ] \\)을 아직 지원하지 않아요. 찾을 글자를 그대로 적어 주세요.\n"
            ));
        }
        CmdOut {
            out,
            err,
            code,
            clear: false,
        }
    }

    fn cmd_head_tail(&self, head: bool, args: &[String], stdin: Option<&str>) -> CmdOut {
        let cmd = if head { "head" } else { "tail" };
        let (take, rest) = match count_arg(cmd, args) {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let (_, files) = match flags(cmd, &rest, "") {
            Ok(x) => x,
            Err(_) => {
                let opt = rest
                    .iter()
                    .find(|a| a.starts_with('-'))
                    .map_or("-", String::as_str);
                return CmdOut::fail(unsupported_opt(cmd, opt, "nc"), 1);
            }
        };
        let mut err = String::new();
        let inputs = match self.inputs(cmd, &files, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut out = String::new();
        for (i, (name, text)) in inputs.iter().enumerate() {
            if inputs.len() > 1 {
                out.push_str(&format!(
                    "{}==> {name} <==\n",
                    if i > 0 { "\n" } else { "" }
                ));
            }
            if let Take::Bytes(n) = take {
                let b = text.as_bytes();
                let part = if head {
                    &b[..n.min(b.len())]
                } else {
                    &b[b.len().saturating_sub(n)..]
                };
                out.push_str(&String::from_utf8_lossy(part));
                continue;
            }
            let lines: Vec<_> = text.lines().collect();
            let part = match take {
                Take::Lines(n) if head => &lines[..n.min(lines.len())],
                Take::Lines(n) => &lines[lines.len().saturating_sub(n)..],
                Take::From(n) => &lines[n.saturating_sub(1).min(lines.len())..],
                Take::Bytes(_) => unreachable!("위에서 처리"),
            };
            part.iter().for_each(|l| {
                out.push_str(l);
                out.push('\n');
            });
        }
        CmdOut {
            out,
            code: i32::from(!err.is_empty()),
            err,
            clear: false,
        }
    }

    fn cmd_wc(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let (fl, files) = match flags("wc", args, "lwcm") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut err = String::new();
        let inputs = match self.inputs("wc", &files, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let all = fl.is_empty();
        let pick = |c: char| if all { c != 'm' } else { fl.contains(c) };
        let mut rows: Vec<(Vec<usize>, String)> = inputs
            .iter()
            .map(|(name, t)| {
                let counts = [
                    ('l', t.matches('\n').count()),
                    ('w', t.split_whitespace().count()),
                    ('m', t.chars().count()),
                    ('c', t.len()),
                ];
                (
                    counts
                        .iter()
                        .filter(|(c, _)| pick(*c))
                        .map(|(_, n)| *n)
                        .collect(),
                    name.clone(),
                )
            })
            .collect();
        if rows.len() > 1 {
            let total = (0..rows[0].0.len())
                .map(|i| rows.iter().map(|r| r.0[i]).sum())
                .collect();
            rows.push((total, "total".into()));
        }
        let width = if rows.len() == 1 && rows[0].0.len() == 1 {
            0
        } else {
            rows.iter()
                .flat_map(|r| &r.0)
                .map(|n| n.to_string().len())
                .max()
                .unwrap_or(0)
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
        CmdOut {
            out,
            code: i32::from(!err.is_empty()),
            err,
            clear: false,
        }
    }

    /// 글자 코드 순서(C 로캘)로 정렬한다. `-n`에서 값이 같으면 줄 전체로 가른다.
    fn cmd_sort(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let (fl, files) = match flags("sort", args, "rnu") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let mut err = String::new();
        let inputs = match self.inputs("sort", &files, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 2),
        };
        // GNU sort는 못 읽는 파일이 하나라도 있으면 아무것도 내지 않는다.
        if !err.is_empty() {
            return CmdOut::fail(err, 2);
        }
        let mut lines: Vec<&str> = inputs.iter().flat_map(|(_, t)| t.lines()).collect();
        let unique = fl.contains('u');
        if fl.contains('n') {
            // `-u`는 숫자가 같으면 같은 줄로 보고 먼저 나온 것을 남긴다(GNU sort).
            lines.sort_by(|a, b| {
                let by_number = leading_number(a).total_cmp(&leading_number(b));
                if unique {
                    by_number
                } else {
                    by_number.then_with(|| a.cmp(b))
                }
            });
            if unique {
                lines.dedup_by(|a, b| leading_number(a) == leading_number(b));
            }
        } else {
            lines.sort_unstable();
            if unique {
                lines.dedup();
            }
        }
        if fl.contains('r') {
            lines.reverse();
        }
        CmdOut::ok(lines.iter().map(|l| format!("{l}\n")).collect())
    }

    fn cmd_uniq(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let (fl, files) = match flags("uniq", args, "c") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        // 진짜 uniq의 둘째 인자는 저장할 파일이라, 조용히 읽지 않고 알려 준다.
        if files.len() > 1 {
            return CmdOut::fail(
                "uniq: 파일은 하나만 적어 주세요.\n  → 결과를 저장하려면 uniq 파일 > 저장할파일\n"
                    .into(),
                1,
            );
        }
        let mut err = String::new();
        let inputs = match self.inputs("uniq", &files, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let lines: Vec<&str> = inputs.iter().flat_map(|(_, t)| t.lines()).collect();
        let out = lines
            .chunk_by(|a, b| a == b)
            .map(|same| {
                if fl.contains('c') {
                    format!("{:>7} {}\n", same.len(), same[0])
                } else {
                    format!("{}\n", same[0])
                }
            })
            .collect();
        CmdOut {
            out,
            code: i32::from(!err.is_empty()),
            err,
            clear: false,
        }
    }

    fn cmd_cut(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let (delim, list, files) = match cut_args(args) {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut err = String::new();
        let inputs = match self.inputs("cut", &files, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut out = String::new();
        for line in inputs.iter().flat_map(|(_, t)| t.lines()) {
            // 구분자가 없는 줄은 그대로 낸다.
            if line.contains(delim) {
                let picked: Vec<&str> = line
                    .split(delim)
                    .enumerate()
                    .filter(|(i, _)| list.iter().any(|(a, b)| (*a..=*b).contains(&(i + 1))))
                    .map(|(_, f)| f)
                    .collect();
                out.push_str(&picked.join(delim.encode_utf8(&mut [0; 4])));
            } else {
                out.push_str(line);
            }
            out.push('\n');
            if full(&out, self.limits.max_output) {
                break;
            }
        }
        CmdOut {
            out,
            code: i32::from(!err.is_empty()),
            err,
            clear: false,
        }
    }
}
