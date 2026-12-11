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
    fn ok(out: String) -> Self {
        Self {
            out,
            ..Self::default()
        }
    }

    fn fail(err: String, code: i32) -> Self {
        Self {
            err,
            code,
            ..Self::default()
        }
    }
}

pub const COMMANDS: &[&str] = &[
    "pwd", "ls", "cd", "cat", "echo", "mkdir", "touch", "mv", "cp", "rm", "chmod", "grep", "head",
    "tail", "wc", "whoami", "id", "clear", "help", "history",
];

const HELP: &str = "\
Hood 실습 터미널 — 쓸 수 있는 명령
  pwd                 지금 있는 폴더 보기
  ls [-l] [-a]        파일 목록 (-l 자세히, -a 숨김 파일까지)
  cd 폴더             폴더 이동 (cd ~ 내 홈, cd .. 위 폴더)
  cat 파일            파일 내용 보기
  echo 글자           글자 출력 (echo 글자 > 파일 : 저장, >> : 이어 쓰기)
  mkdir [-p] 폴더     폴더 만들기
  touch 파일          빈 파일 만들기
  mv 원본 대상        옮기기, 이름 바꾸기
  cp [-r] 원본 대상   복사 (폴더는 -r)
  rm [-r] [-f] 대상   삭제 (되돌릴 수 없어요)
  chmod 모드 파일     권한 바꾸기 (예: chmod 600 파일, chmod u+x 파일)
  grep [-i] [-n] [-v] 글자 [파일]   글자가 든 줄 찾기
  head [-n N] [파일]  앞쪽 N줄      tail [-n N] [파일]  뒤쪽 N줄
  wc [-l] [-w] [-c]   줄·단어·바이트 수
  whoami, id          나는 누구인가
  history             입력한 명령 기록
  clear               화면 지우기
파이프(|)로 명령을 잇고 >, >>로 파일에 저장할 수 있어요.
와일드카드(*)와 변수($)는 아직 지원하지 않아요.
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

/// `-abc` 꼴 옵션을 모은 글자와 나머지 인자를 돌려준다. 허용하지 않는 옵션은 안내 문장이 오류다.
fn flags(cmd: &str, args: &[String], allowed: &str) -> Result<(String, Vec<String>), String> {
    let (mut fl, mut rest, mut opts) = (String::new(), Vec::new(), true);
    for a in args {
        if opts && a == "--" {
            opts = false;
        } else if opts && a.len() > 1 && a.starts_with('-') {
            for ch in a.trim_start_matches('-').chars() {
                if a.starts_with("--") || !allowed.contains(ch) {
                    let list = if allowed.is_empty() {
                        "옵션을 지원하지 않아요".to_string()
                    } else {
                        let l: Vec<_> = allowed.chars().map(|c| format!("-{c}")).collect();
                        format!("{} 옵션만 지원해요", l.join(" "))
                    };
                    return Err(format!(
                        "{cmd}: invalid option -- '{}'\n  → 이 실습의 {cmd}는 {list}.\n",
                        a.trim_start_matches('-')
                    ));
                }
                fl.push(ch);
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((fl, rest))
}

/// head/tail의 `-n N`, `-nN`, `-N`을 읽는다. 기본 10.
fn count_arg(cmd: &str, args: &[String]) -> Result<(usize, Vec<String>), String> {
    let (mut n, mut rest, mut i) = (10, Vec::new(), 0);
    let num = |s: &str| {
        s.parse::<usize>().map_err(|_| {
            format!("{cmd}: invalid number of lines: '{s}'\n  → 줄 수는 숫자로 적어 주세요. 예: {cmd} -n 5 파일\n")
        })
    };
    while i < args.len() {
        let a = &args[i];
        if a == "-n" {
            i += 1;
            n = num(args.get(i).map_or("", String::as_str))?;
        } else if let Some(v) = a.strip_prefix("-n") {
            n = num(v)?;
        } else if a.starts_with('-') && a.len() > 1 && a[1..].bytes().all(|b| b.is_ascii_digit()) {
            n = num(&a[1..])?;
        } else {
            rest.push(a.clone());
        }
        i += 1;
    }
    Ok((n, rest))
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

    pub(crate) fn exec(&mut self, name: &str, args: &[String], stdin: Option<&str>) -> CmdOut {
        match name {
            "pwd" => CmdOut::ok(format!("{}\n", vfs::display(&self.cwd))),
            "whoami" => CmdOut::ok(format!("{}\n", self.user_name())),
            "id" => self.cmd_id(args),
            "clear" => CmdOut {
                clear: true,
                ..CmdOut::default()
            },
            "help" => CmdOut::ok(HELP.to_string()),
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
            "cp" | "mv" => self.cmd_cp_mv(name == "mv", args),
            "chmod" => self.cmd_chmod(args),
            "grep" => self.cmd_grep(args, stdin),
            "head" | "tail" => self.cmd_head_tail(name == "head", args, stdin),
            "wc" => self.cmd_wc(args, stdin),
            _ => self.unknown(name),
        }
    }

    fn unknown(&self, name: &str) -> CmdOut {
        let mut msg = format!(
            "bash: {name}: command not found\n  → '{name}'은(는) 이 실습에서 쓸 수 없는 명령이에요."
        );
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
            return CmdOut::fail("id: 이 실습에서는 인자 없이 id만 쓸 수 있어요.\n".into(), 1);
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
        let (newline, rest) = match args.first().map(String::as_str) {
            Some("-n") => (false, &args[1..]),
            _ => (true, args),
        };
        CmdOut::ok(format!(
            "{}{}",
            rest.join(" "),
            if newline { "\n" } else { "" }
        ))
    }

    fn cmd_cd(&mut self, args: &[String]) -> CmdOut {
        if args.len() > 1 {
            return CmdOut::fail("bash: cd: 폴더 이름은 하나만 적어 주세요.\n".into(), 1);
        }
        let target = args.first().map_or("~", String::as_str);
        let home = vfs::display(&self.home);
        let target = if target == "~" { home.as_str() } else { target };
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
                self.cwd = p;
                CmdOut::default()
            }
            Err(e) => CmdOut::fail(errline("bash: cd", target, &e), 1),
        }
    }

    fn long_line(&self, rows: &[(String, &Node)]) -> String {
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
                    n.size().to_string(),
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
        let (fl, mut ops) = match flags("ls", args, "la") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let (long, all) = (fl.contains('l'), fl.contains('a'));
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
                Ok((true, p)) => dirs.push((op, p)),
                Ok((false, p)) => files.push((op, p)),
                Err(e) => {
                    err.push_str(&errline("ls", &format!("cannot access '{op}'"), &e));
                    code = 2;
                }
            }
        }
        let render = |rows: Vec<(String, &Node)>| {
            if long {
                self.long_line(&rows)
            } else {
                rows.iter().map(|(n, _)| format!("{n}\n")).collect()
            }
        };
        let rows: Vec<_> = files
            .iter()
            .filter_map(|(op, p)| Some(((*op).clone(), self.fs.get(p, &cred).ok()?)))
            .collect();
        out.push_str(&render(rows));
        for (i, (op, p)) in dirs.iter().enumerate() {
            let list = match self.fs.list(p, &cred) {
                Ok(l) => l,
                Err(e) => {
                    err.push_str(&errline("ls", &format!("cannot open directory '{op}'"), &e));
                    code = 2;
                    continue;
                }
            };
            if ops.len() > 1 {
                if !out.is_empty() || i > 0 {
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
            rows.extend(kids);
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
        let (_, ops) = match flags("cat", args, "") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if ops.is_empty() {
            return match stdin {
                Some(s) => CmdOut::ok(s.to_string()),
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
            out,
            err,
            code,
            clear: false,
        }
    }

    fn cmd_mkdir(&mut self, args: &[String]) -> CmdOut {
        let (fl, ops) = match flags("mkdir", args, "p") {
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
        let mut err = String::new();
        for op in &ops {
            let res = self.path(op).and_then(|p| {
                if !fl.contains('p') {
                    return self.fs.mkdir(&p, &cred, gid);
                }
                for end in 1..=p.len() {
                    match self.fs.mkdir(&p[..end], &cred, gid) {
                        Err(Errno::Exist) if self.fs.get(&p[..end], &cred)?.is_dir() => {}
                        r => r?,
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
            code: i32::from(!err.is_empty()),
            err,
            ..CmdOut::default()
        }
    }

    fn cmd_touch(&mut self, args: &[String]) -> CmdOut {
        let (_, ops) = match flags("touch", args, "") {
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
        let (fl, ops) = match flags("rm", args, "rRf") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let (recursive, force) = (fl.contains(['r', 'R']), fl.contains('f'));
        if ops.is_empty() {
            return if force {
                CmdOut::default()
            } else {
                CmdOut::fail("rm: 지울 대상을 적어 주세요. 예: rm memo.txt\n".into(), 1)
            };
        }
        let cred = self.cred();
        let mut err = String::new();
        for op in &ops {
            let what = format!("cannot remove '{op}'");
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
                if self.fs.get(&p, &cred)?.is_dir() && !recursive {
                    return Err(Errno::IsDir);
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
                Ok(()) => {}
            }
        }
        CmdOut {
            code: i32::from(!err.is_empty()),
            err,
            ..CmdOut::default()
        }
    }

    fn cmd_cp_mv(&mut self, is_mv: bool, args: &[String]) -> CmdOut {
        let cmd = if is_mv { "mv" } else { "cp" };
        let (fl, ops) = match flags(cmd, args, if is_mv { "" } else { "rR" }) {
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
        let mut err = String::new();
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
                if is_mv {
                    if self.holds_cwd(&src) {
                        return Err(Errno::Other(
                            "Device or resource busy",
                            "지금 있는 폴더(또는 그 위 폴더)는 옮길 수 없어요.",
                        ));
                    }
                    self.fs.rename(&src, &target, &cred)
                } else {
                    if self.fs.get(&src, &cred)?.is_dir() && !fl.contains(['r', 'R']) {
                        return Err(Errno::Other(
                            "-r not specified; omitting directory",
                            "폴더를 복사하려면 cp -r를 쓰세요.",
                        ));
                    }
                    self.fs.copy(&src, &target, &cred, gid)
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
            code: i32::from(!err.is_empty()),
            err,
            ..CmdOut::default()
        }
    }

    fn cmd_chmod(&mut self, args: &[String]) -> CmdOut {
        // 모드가 `-w`처럼 `-`로 시작할 수 있어 옵션 처리를 하지 않는다.
        let Some((spec, ops)) = args.split_first().filter(|(_, o)| !o.is_empty()) else {
            return CmdOut::fail(
                "chmod: 모드와 파일을 적어 주세요. 예: chmod 600 memo.txt, chmod u+x run.sh\n"
                    .into(),
                1,
            );
        };
        let cred = self.cred();
        let mut err = String::new();
        for op in ops {
            let res = self.path(op).and_then(|p| {
                let cur = self.fs.get(&p, &cred)?.mode;
                match apply_mode(spec, cur) {
                    Some(m) => self.fs.set_mode(&p, m, &cred),
                    None => Err(Errno::Other("invalid mode", "")),
                }
            });
            match res {
                Err(Errno::Other("invalid mode", _)) => {
                    return CmdOut::fail(
                        format!(
                            "chmod: invalid mode: '{spec}'\n  → 숫자 3자리(예: 644, 755) 또는 u+x, go-w, a=r 같은 형식으로 적어 주세요.\n"
                        ),
                        1,
                    );
                }
                Err(e) => err.push_str(&errline(
                    "chmod",
                    &format!("changing permissions of '{op}'"),
                    &e,
                )),
                Ok(()) => {}
            }
        }
        CmdOut {
            code: i32::from(!err.is_empty()),
            err,
            ..CmdOut::default()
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

    fn cmd_grep(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let (fl, ops) = match flags("grep", args, "inv") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let Some((pattern, files)) = ops.split_first() else {
            return CmdOut::fail(
                "grep: 찾을 글자를 적어 주세요. 예: grep Failed auth.log\n".into(),
                2,
            );
        };
        let (ci, number, invert) = (fl.contains('i'), fl.contains('n'), fl.contains('v'));
        let mut err = String::new();
        let inputs = match self.inputs("grep", files, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let needle = if ci {
            pattern.to_lowercase()
        } else {
            pattern.clone()
        };
        let (mut out, mut matched) = (String::new(), false);
        for (name, text) in &inputs {
            for (i, line) in text.lines().enumerate() {
                let hit = if ci {
                    line.to_lowercase().contains(&needle)
                } else {
                    line.contains(&needle)
                };
                if hit != invert {
                    matched = true;
                    if inputs.len() > 1 {
                        out.push_str(&format!("{name}:"));
                    }
                    if number {
                        out.push_str(&format!("{}:", i + 1));
                    }
                    out.push_str(line);
                    out.push('\n');
                }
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
        CmdOut {
            out,
            err,
            code,
            clear: false,
        }
    }

    fn cmd_head_tail(&self, head: bool, args: &[String], stdin: Option<&str>) -> CmdOut {
        let cmd = if head { "head" } else { "tail" };
        let (n, rest) = match count_arg(cmd, args) {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let (_, files) = match flags(cmd, &rest, "") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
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
            let lines: Vec<_> = text.lines().collect();
            let part = if head {
                &lines[..n.min(lines.len())]
            } else {
                &lines[lines.len().saturating_sub(n)..]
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
        let (fl, files) = match flags("wc", args, "lwc") {
            Ok(x) => x,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut err = String::new();
        let inputs = match self.inputs("wc", &files, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let all = fl.is_empty();
        let pick = |c: char| all || fl.contains(c);
        let mut rows: Vec<(Vec<usize>, String)> = inputs
            .iter()
            .map(|(name, t)| {
                let counts = [
                    ('l', t.matches('\n').count()),
                    ('w', t.split_whitespace().count()),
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
}
