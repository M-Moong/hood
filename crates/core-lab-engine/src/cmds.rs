//! 셸 명령 구현. 실습에 필요한 것만 있고, 모두 가상 파일시스템 안에서만 동작한다.
use std::hash::{BuildHasher, RandomState};

use crate::expand::Var;
use crate::opts::{getopt, help_of, unsupported_opt, wants_help};
use crate::parse::is_name;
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
    /// 출력과 함께 오류가 있었으면 `code`, 없었으면 성공.
    pub(crate) fn done(out: String, err: String, code: i32) -> Self {
        Self {
            out,
            code: if err.is_empty() { 0 } else { code },
            err,
            clear: false,
        }
    }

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
    "pwd",
    "ls",
    "cd",
    "cat",
    "echo",
    "mkdir",
    "touch",
    "mv",
    "cp",
    "rm",
    "chmod",
    "grep",
    "head",
    "tail",
    "wc",
    "whoami",
    "id",
    "clear",
    "help",
    "history",
    "sort",
    "uniq",
    "cut",
    "rmdir",
    "printf",
    "export",
    "find",
    "less",
    "more",
    "man",
    "nano",
    "true",
    "false",
    "test",
    "[",
    "sed",
    "awk",
    "tr",
    "tee",
    "xargs",
    "env",
    "printenv",
    "unset",
    "which",
    "type",
    "seq",
    "nl",
    "tac",
    "rev",
    "basename",
    "dirname",
    "file",
    "stat",
    "tree",
    "diff",
    "base64",
    "xxd",
    "strings",
    "md5sum",
    "sha256sum",
    "date",
    "du",
    "df",
    "ps",
    "alias",
    "unalias",
    "ln",
    "sudo",
];

/// 셸 안에만 있는 명령. `find -exec`, `xargs`는 부를 수 없다.
pub(crate) const BUILTINS: &[&str] = &[
    "cd", "export", "history", "help", "clear", "type", "unset", "alias", "unalias",
];

const HELP: &str = "\
Hood 실습 터미널 — 쓸 수 있는 명령
  pwd                 지금 있는 폴더 보기
  ls [-l -a -h -t -S -R -r -F -d -1]   파일 목록 (-l 자세히, -a 숨김까지)
  cd 폴더             폴더 이동 (cd ~ 내 홈, cd .. 위 폴더, cd - 직전 폴더)
  cat [-n -b -A -s] 파일...   파일 내용 보기 (-n 줄 번호, -A 안 보이는 글자까지)
  echo [-n -e] 글자   글자 출력
  printf 형식 인자... 형식대로 출력 (예: printf '%s\\n' a b)
  mkdir [-p -v] 폴더  폴더 만들기
  touch [-c] 파일     빈 파일 만들기
  mv [-i -n -f -v] 원본 대상         옮기기, 이름 바꾸기
  cp [-r -a -p -i -n -f -v] 원본 대상   복사 (폴더는 -r)
  rm [-r -f -i -d -v] 대상           삭제 (되돌릴 수 없어요)
  rmdir [-p -v] 폴더  빈 폴더 삭제
  chmod [-R -v] 모드 파일            권한 바꾸기 (예: chmod 600 파일, chmod u+x 파일)
  grep [-E -F -i -v -n -c -w -x -o -l -q -r -e -A -B -C] 패턴 [파일...]   줄 찾기 (정규식)
  find [폴더] [-name '*.log' -type f -perm -o+w -exec 명령 {} \\;]   파일 찾기
  less 파일, more 파일   파일을 한 화면씩 보기 (q 로 나가요)
  nano 파일           편집기 (저장 Ctrl+O, 나가기 Ctrl+X)
  head [-n N | -c N] [파일]  앞쪽 N줄      tail [-n N | -n +N | -c N] [파일]  뒤쪽
  wc [-l -w -c -m -L] [파일...]  줄·낱말·바이트·글자 수
  sort [-n -r -u -h -V -f -k 칸 -t 글자] [파일]   줄 정렬 (예: sort -t: -k2,2n)
  uniq [-c -d -u -i] [파일]     이어진 같은 줄 합치기 (-d 겹친 줄만, -u 안 겹친 줄만)
  cut -f 번호 [-d 글자] | -c 범위 [파일]   칸·글자 골라내기 (예: cut -d' ' -f1 access.log)
  sed 's/옛글/새글/g' [파일]    글 바꾸기 (-n '3p' 3번째 줄만, -i 파일을 직접 고치기)
  awk '{print $1}' [파일]       칸 뽑기·조건·합계 (-F: 구분자)
  tr a-z A-Z          글자 바꾸기 (-d 지우기, -s 줄이기)
  tee [-a] 파일       화면에 보이면서 파일에도 저장
  xargs 명령          파이프로 받은 낱말을 명령의 인자로 (-n 1, -I {})
  nl, tac, rev [파일]  줄 번호 붙이기, 줄을 거꾸로, 글자를 거꾸로
  seq 1 5             1부터 5까지 숫자
  diff [-u] 파일 파일  두 파일의 다른 줄
  base64 [-d], xxd    base64로 바꾸기·풀기, 16진수로 보기
  strings, md5sum, sha256sum [파일]   읽을 수 있는 글자만, 해시값
  basename, dirname 경로   경로에서 이름만, 폴더만
  file, stat 파일     파일 종류, 자세한 정보
  tree, du [-sh], df [-h]  폴더 모양, 폴더 크기, (가짜) 디스크
  ln -s 원본 링크     심볼릭 링크 만들기
  sudo 명령           명령을 그대로 실행 (관리자 권한은 주지 않아요)
  date, ps [aux]      hoodlab의 (가짜) 시각, (가짜) 프로세스 목록
  env, printenv, unset 이름   환경 변수 보기, 변수 지우기
  which, type 명령    그 이름이 무엇인지
  alias 별명='명령', unalias 별명   별명 만들기, 지우기
  test 조건, [ 조건 ] 조건이 맞으면 성공 (예: [ -f a.txt ] && cat a.txt)
  true, false         그냥 성공, 그냥 실패
  whoami, id          나는 누구인가
  export 이름=값      변수를 환경 변수로
  history             입력한 명령 기록 (!! 직전 명령, !$ 그 마지막 낱말, 위쪽 화살표)
  help [명령], man 명령  이 안내와 명령 설명. 명령 --help 로도 볼 수 있어요
  clear               화면 지우기
잇기:  a | b (a의 출력을 b에),  a && b (성공하면),  a || b (실패하면),  a ; b (차례로)
저장:  > 파일, >> 파일,  2> 오류 파일,  2>&1,  &> 파일,  > /dev/null (버리기),  < 파일 (읽기),  <<< 글
변수:  x=값, $x, ${x}, $HOME, $USER, $PWD, $? (직전 결과),  $(명령)이나 `명령`은 결과를 끼워 넣어요
펼침:  * ? [abc] 파일 이름,  {a,b} {1..5},  # 뒤는 주석,  \\ 는 다음 글자를 그대로
작은따옴표 안은 전부 글자 그대로, 큰따옴표 안에서는 $와 `만 뜻이 있어요.
Tab을 누르면 명령과 파일 이름을 이어 써 줘요.
반복:  for f in *.txt; do wc -l $f; done   while …; do …; done   until …; do …; done
조건:  if [ -f a ]; then …; else …; fi   case $x in a) …;; *) …;; esac
계산:  $(( 3 + 4 )),  값 다듬기: ${x:-기본값} ${#x} ${f%.txt} ${p##*/}
묶기:  ( cd docs; ls ),  함수: hi() { echo hi $1; }
여러 줄:  cat <<EOF 를 치고 이어서 쓴 뒤 EOF. 끝나지 않은 명령은 > 가 떠요(그만두기: Ctrl+C).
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
    "ip",
    "ss",
    "getent",
    "traceroute",
    "nslookup",
    "dig",
];

pub(crate) fn errline(cmd: &str, what: &str, e: &Errno) -> String {
    format!("{cmd}: {what}: {}\n  → {}\n", e.en(), e.ko())
}

/// 터미널에서 HoodMan이 하는 말. 다른 말투는 `content/tones/common.yaml`.
pub const ROOT_DENIED: [&str; 3] = [
    "맨 앞 / 는 최상위 폴더다. 그 권한으론 못 쓴다, 애송이. 지금 폴더에 만들 거면 / 를 빼라.",
    "감히 최상위 폴더(/)를 넘보나? 거긴 네 놀이터가 아니다. 맨 앞 / 부터 떼고 다시 쳐라.",
    "크크, 맨 앞에 / 붙이면 최상위 폴더부터라는 것도 몰랐냐? 지금 폴더에 둘 거면 / 를 빼라, 애송이.",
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

pub(crate) fn perm_string(n: &Node) -> String {
    let mut s = String::from(match n.data {
        Data::Dir(_) => 'd',
        Data::Link(_) => 'l',
        Data::File(_) => '-',
    });
    for shift in [6, 3, 0] {
        let bits = (n.mode >> shift) & 7;
        for (bit, ch) in [(R, 'r'), (W, 'w'), (X, 'x')] {
            s.push(if bits & bit != 0 { ch } else { '-' });
        }
    }
    s
}

/// `ls -F`의 표시.
fn mark(n: &Node) -> &'static str {
    match &n.data {
        Data::Dir(_) => "/",
        Data::Link(_) => "@",
        Data::File(_) if n.mode & 0o111 != 0 => "*",
        Data::File(_) => "",
    }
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

/// chmod 모드 문자열(8진수 또는 u+x 같은 기호 표기)을 현재 모드에 적용한다.
pub(crate) fn apply_mode(spec: &str, cur: u16, dir: bool) -> Option<u16> {
    if !spec.is_empty() && spec.bytes().all(|b| b.is_ascii_digit()) {
        // 특수 권한(setuid 등)은 없어 0777까지만 받는다.
        return u16::from_str_radix(spec, 8).ok().filter(|m| *m <= 0o777);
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
            while let Some(c) = chars.next_if(|c| matches!(c, 'r' | 'w' | 'x' | 'X')) {
                bits |= match c {
                    'r' => R,
                    'w' => W,
                    // `X`는 폴더이거나 누군가 이미 실행할 수 있을 때만 x.
                    'X' if !dir && mode & 0o111 == 0 => 0,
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

/// 없는 명령을 쳤을 때 대신할 방법.
fn instead(name: &str) -> Option<&'static str> {
    Some(match name {
        "info" => "명령 설명은 man 명령 또는 명령 --help 로 볼 수 있어요.",
        "vi" | "vim" | "emacs" => {
            "이 편집기는 없어요. 대신 nano 파일 로 열어 고치세요. 저장 Ctrl+O, 나가기 Ctrl+X"
        }
        "whereis" => "명령이 있는지는 which 명령 또는 type 명령 으로 볼 수 있어요.",
        "exit" | "logout" => "이 터미널은 닫지 않아요. 다 했으면 미션 화면에서 나가면 돼요.",
        "source" | "." | "bash" | "sh" => "스크립트 실행은 없어요. 명령을 직접 쳐 주세요.",
        "yes" | "sleep" | "kill" | "realpath" | "readlink" | "od" | "comm" | "paste" | "join" => {
            "이 명령은 아직 없어요."
        }
        _ => return None,
    })
}

impl Session {
    pub(crate) fn path(&self, s: &str) -> Result<Comps, Errno> {
        let p = vfs::normalize(&self.cwd, s, self.limits.max_depth)?;
        // `cat a.txt/`처럼 파일 뒤에 /를 붙이면 폴더로 읽으려는 것이다.
        if s.ends_with('/') && self.fs.get(&p, &self.cred()).is_ok_and(|n| !n.is_dir()) {
            return Err(Errno::NotDir);
        }
        Ok(p)
    }

    pub(crate) fn cred(&self) -> Cred {
        self.acc.cred(self.uid)
    }

    pub(crate) fn gid(&self) -> u32 {
        self.acc.primary_gid(self.uid)
    }

    /// 지금 폴더이거나 그 위 폴더인가(지우거나 옮기면 터미널이 길을 잃는다).
    pub(crate) fn holds_cwd(&self, p: &[String]) -> bool {
        let root = Cred::root();
        let real = |p: &[String], last| self.fs.resolve(p, last, &root).unwrap_or(p.to_vec());
        self.cwd.starts_with(p) || real(&self.cwd, true).starts_with(&real(p, false))
    }

    /// `p`와 그 아래 전부를 (보여 줄 이름, 경로, 폴더인가)로 훑는다. 읽을 수 없는 폴더는 `err`에 남긴다.
    pub(crate) fn walk(
        &self,
        cmd: &str,
        label: &str,
        p: Comps,
        err: &mut String,
    ) -> Vec<(String, Comps, bool)> {
        let cred = self.cred();
        let (mut found, mut stack) = (Vec::new(), vec![(label.to_string(), p)]);
        while let Some((label, p)) = stack.pop() {
            let dir = self.fs.lget(&p, &cred).is_ok_and(Node::is_dir);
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

    /// 이 세션에서 쓸 수 있는 명령인가.
    pub(crate) fn knows(&self, name: &str) -> bool {
        COMMANDS.contains(&name)
            || (name == "curl" && !self.http.is_empty())
            || (name == "sqlite3" && self.sqlite.is_some())
            || (crate::net::COMMANDS.contains(&name) && self.net.is_some())
    }

    pub(crate) fn exec(&mut self, name: &str, args: &[String], stdin: Option<&str>) -> CmdOut {
        let name = name
            .strip_prefix("/bin/")
            .or_else(|| name.strip_prefix("/usr/bin/"))
            .filter(|n| self.knows(n))
            .unwrap_or(name);
        if wants_help(name, args)
            && self.knows(name)
            && let Some(text) = help_of(name)
        {
            return CmdOut::ok(text.into());
        }
        match name {
            "pwd" => match getopt("pwd", args, "LP", "", &[]) {
                Ok(_) => CmdOut::ok(format!("{}\n", vfs::display(&self.cwd))),
                Err(e) => CmdOut::fail(e, 2),
            },
            "whoami" => match args.first() {
                None => CmdOut::ok(format!("{}\n", self.user_name())),
                Some(a) => CmdOut::fail(
                    format!("whoami: extra operand ‘{a}’\n  → whoami만 쳐 주세요.\n"),
                    1,
                ),
            },
            "id" => self.cmd_id(args),
            "clear" => CmdOut {
                clear: true,
                ..CmdOut::default()
            },
            "help" => self.cmd_help(args),
            "curl" if !self.http.is_empty() => self.cmd_curl(args),
            "sqlite3" if self.sqlite.is_some() => self.cmd_sqlite3(args),
            "nmap" if self.net.is_some() => self.cmd_nmap_writing(args),
            "ip" | "ping" | "getent" | "nc" | "ss" if self.net.is_some() => {
                self.cmd_net(name, args, stdin)
            }
            "history" => self.cmd_history(args),
            "export" => self.cmd_export(args),
            ":" => CmdOut::default(),
            "echo" => self.cmd_echo(args),
            "printf" => self.cmd_printf(args),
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
            "find" => self.cmd_find(args),
            "xargs" => self.cmd_xargs(args, stdin),
            "sed" => self.cmd_sed(args, stdin),
            "awk" => self.cmd_awk(args, stdin),
            "tr" => self.cmd_tr(args, stdin),
            "tee" => self.cmd_tee(args, stdin),
            "less" | "more" => self.cmd_pager(name, args, stdin),
            // 화면으로 여는 것은 `open_screen`이 먼저 받는다. 여기로 오면 터미널이 아니다.
            "nano" => CmdOut::fail(
                "Standard output is not a terminal\n  → nano는 혼자 쳐서 여세요. 예: nano memo.txt\n".into(),
                1,
            ),
            "man" => self.cmd_man(args),
            "test" | "[" => self.cmd_test(name, args),
            "env" | "printenv" => self.cmd_env(name, args),
            "unset" => self.cmd_unset(args),
            "alias" => self.cmd_alias(args),
            "unalias" => self.cmd_unalias(args),
            "which" => self.cmd_which(args),
            "type" => self.cmd_type(args),
            "ln" => self.cmd_ln(args),
            "file" => self.cmd_file(args),
            "stat" => self.cmd_stat(args),
            "tree" => self.cmd_tree(args),
            "du" => self.cmd_du(args),
            "df" => self.cmd_df(args),
            "ps" => self.cmd_ps(args),
            "date" => self.cmd_date(args),
            "seq" => self.cmd_seq(args),
            "nl" => self.cmd_nl(args, stdin),
            "tac" | "rev" => self.cmd_tac(name, args, stdin),
            "basename" => self.cmd_basename(args),
            "dirname" => self.cmd_dirname(args),
            "diff" => self.cmd_diff(args, stdin),
            "base64" => self.cmd_base64(args, stdin),
            "xxd" => self.cmd_xxd(args, stdin),
            "strings" => self.cmd_strings(args, stdin),
            "md5sum" | "sha256sum" => self.cmd_sum(name, args, stdin),
            "true" => CmdOut::default(),
            "false" => CmdOut {
                code: 1,
                ..CmdOut::default()
            },
            _ => self
                .refuse(name, args)
                .unwrap_or_else(|| self.unknown(name)),
        }
    }

    fn cmd_help(&self, args: &[String]) -> CmdOut {
        if let Some(topic) = args.first() {
            return match help_of(topic).filter(|_| self.knows(topic)) {
                Some(text) => CmdOut::ok(text.into()),
                None => CmdOut::fail(
                    format!(
                        "bash: help: no help topics match `{topic}'.\n  → help 만 치면 쓸 수 있는 명령이 모두 나와요.\n"
                    ),
                    1,
                ),
            };
        }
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
        let net = if self.net.is_some() {
            crate::net::HELP
        } else {
            ""
        };
        CmdOut::ok(format!("{HELP}{curl}{sqlite}{net}"))
    }

    fn cmd_history(&mut self, args: &[String]) -> CmdOut {
        let opts = match getopt("history", args, "c", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        if opts.has('c') {
            self.history.clear();
            self.history_dropped = 0;
            return CmdOut::default();
        }
        let count = match opts.rest.first().map(|n| n.parse::<usize>()) {
            None => self.history.len(),
            Some(Ok(n)) => n,
            Some(Err(_)) => {
                return CmdOut::fail(
                    "bash: history: numeric argument required\n  → 숫자를 적어 주세요. 예: history 5\n"
                        .into(),
                    2,
                );
            }
        };
        let skip = self.history.len().saturating_sub(count);
        CmdOut::ok(
            self.history
                .iter()
                .enumerate()
                .skip(skip)
                .map(|(i, l)| format!("{:>5}  {l}\n", i + 1 + self.history_dropped))
                .collect(),
        )
    }

    fn cmd_export(&mut self, args: &[String]) -> CmdOut {
        let opts = match getopt("export", args, "pn", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        if opts.rest.is_empty() {
            let mut all = self.vars.clone();
            all.insert(
                "PWD".into(),
                Var {
                    value: self.var("PWD"),
                    exported: true,
                },
            );
            return CmdOut::ok(
                all.iter()
                    .filter(|(_, v)| v.exported)
                    .map(|(name, v)| {
                        let value = v.value.replace('\\', "\\\\").replace('"', "\\\"");
                        format!("declare -x {name}=\"{value}\"\n")
                    })
                    .collect(),
            );
        }
        let mut err = String::new();
        for arg in &opts.rest {
            let (name, value) = match arg.split_once('=') {
                Some((n, v)) => (n, Some(v)),
                None => (arg.as_str(), None),
            };
            if !is_name(name) {
                err.push_str(&format!(
                    "bash: export: `{arg}': not a valid identifier\n  → 이름은 글자나 _ 로 시작해요. 예: export NAME=값\n"
                ));
                continue;
            }
            if let Some(value) = value
                && let Err(e) = self.assign(name, value.to_string(), false)
            {
                err.push_str(&e);
                continue;
            }
            if let Some(var) = self.vars.get_mut(name) {
                var.exported = !opts.has('n');
            } else if !opts.has('n')
                && self.assign(name, String::new(), false).is_ok()
                && let Some(var) = self.vars.get_mut(name)
            {
                var.exported = true;
            }
        }
        CmdOut::done(String::new(), err, 1)
    }

    fn unknown(&self, name: &str) -> CmdOut {
        if name.contains('/') {
            return self.run_path(name);
        }
        let mut msg = format!(
            "bash: {name}: command not found\n  → '{name}'은(는) 이 실습에서 쓸 수 없는 명령이에요."
        );
        // 자주 찾는 명령은 엉뚱한 오타 추천 대신 대신할 방법을 알려 준다.
        if let Some(tip) = instead(name) {
            msg.push_str(&format!(" {tip}\n"));
            return CmdOut::fail(msg, 127);
        }
        let max = if name.chars().count() >= 4 { 2 } else { 1 };
        if let Some(near) = COMMANDS
            .iter()
            .find(|c| **c != "[" && edit_distance(name, c) <= max)
        {
            msg.push_str(&format!(" 혹시 '{near}'을(를) 말씀하셨나요?"));
        }
        if NETWORK.contains(&name) {
            msg.push_str(" 실습 환경은 외부 네트워크에 연결하지 않아요.");
        }
        msg.push_str(" help로 쓸 수 있는 명령을 볼 수 있어요.\n");
        CmdOut::fail(msg, 127)
    }

    /// `./run.sh`처럼 경로로 친 것. 실행하지는 않고 bash가 낼 오류를 낸다.
    fn run_path(&self, name: &str) -> CmdOut {
        let cred = self.cred();
        let (en, ko, code) = match self.path(name).and_then(|p| self.fs.get(&p, &cred)) {
            Err(e) => (e.en(), e.ko(), 127),
            Ok(n) if n.is_dir() => (
                "Is a directory",
                "폴더는 실행할 수 없어요. 들어가려면 cd.",
                126,
            ),
            Ok(n) if !cred.allows(n, X) => (
                "Permission denied",
                "실행 권한(x)이 없어요. ls -l로 확인해 보세요.",
                126,
            ),
            Ok(_) => (
                "cannot execute",
                "이 실습은 파일을 실행하지 않아요. 내용은 cat으로 볼 수 있어요.",
                126,
            ),
        };
        CmdOut::fail(format!("bash: {name}: {en}\n  → {ko}\n"), code)
    }

    fn user_name(&self) -> &str {
        self.acc.user_name(self.uid).unwrap_or("?")
    }

    fn cmd_id(&self, args: &[String]) -> CmdOut {
        let long = [
            ("user", 'u'),
            ("group", 'g'),
            ("groups", 'G'),
            ("name", 'n'),
        ];
        let opts = match getopt("id", args, "ugGn", "", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let uid = match opts.rest.first() {
            None => self.uid,
            Some(user) => match self.acc.uid(user).or_else(|| (user == "root").then_some(0)) {
                Some(uid) => uid,
                None => {
                    return CmdOut::fail(
                        format!("id: ‘{user}’: no such user\n  → 이 실습에 없는 사용자예요.\n"),
                        1,
                    );
                }
            },
        };
        let (c, gid) = (self.acc.cred(uid), self.acc.primary_gid(uid));
        let user = self.acc.user_name(uid).unwrap_or("root");
        let group = |g: u32| self.acc.group_name(g).unwrap_or("root");
        let show = |id: u32, name: &str| {
            if opts.has('n') {
                name.to_string()
            } else {
                id.to_string()
            }
        };
        let line = if opts.has('u') {
            show(uid, user)
        } else if opts.has('g') {
            show(gid, group(gid))
        } else if opts.has('G') {
            let all: Vec<_> = c.gids.iter().map(|g| show(*g, group(*g))).collect();
            all.join(" ")
        } else if opts.has('n') {
            return CmdOut::fail(
                "id: cannot print only names or real IDs in default format\n  → -n은 -u, -g, -G와 함께 써요. 예: id -un\n"
                    .into(),
                1,
            );
        } else {
            let name = |g: u32| format!("{g}({})", group(g));
            let groups: Vec<_> = c.gids.iter().map(|g| name(*g)).collect();
            format!(
                "uid={uid}({user}) gid={} groups={}",
                name(gid),
                groups.join(",")
            )
        };
        CmdOut::ok(line + "\n")
    }

    fn cmd_cd(&mut self, args: &[String]) -> CmdOut {
        let opts = match getopt("cd", args, "LP", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        if opts.rest.len() > 1 {
            return CmdOut::fail(
                "bash: cd: too many arguments\n  → 폴더 이름은 하나만 적어 주세요. 빈칸이 있으면 따옴표로 감싸세요.\n".into(),
                1,
            );
        }
        let home = self.var("HOME");
        let target = opts.rest.first().map_or(home.as_str(), String::as_str);
        let old = self.prev.as_deref().map(vfs::display);
        let back = target == "-";
        let target = match target {
            // `cd ""`는 그대로 있다.
            "" if !opts.rest.is_empty() => return CmdOut::default(),
            "" => {
                return CmdOut::fail(
                    "bash: cd: HOME not set\n  → HOME 변수가 비어 있어요.\n".into(),
                    1,
                );
            }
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

    fn long_line(&self, rows: &[(String, &Node)], short: bool, classify: bool) -> String {
        let cells: Vec<[String; 5]> = rows
            .iter()
            .map(|(_, n)| {
                let links = match &n.data {
                    Data::File(_) | Data::Link(_) => 1,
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
        for (c, (name, n)) in cells.iter().zip(rows) {
            let mark = match &n.data {
                Data::Link(to) => format!(" -> {to}"),
                _ if classify => mark(n).to_string(),
                _ => String::new(),
            };
            out.push_str(&format!(
                "{} {:>wl$} {:<wo$} {:<wg$} {:>ws$} Dec  9 09:00 {name}{mark}\n",
                c[0], c[1], c[2], c[3], c[4]
            ));
        }
        out
    }

    fn cmd_ls(&self, args: &[String]) -> CmdOut {
        let long_names = [
            ("all", 'a'),
            ("almost-all", 'A'),
            ("human-readable", 'h'),
            ("recursive", 'R'),
            ("reverse", 'r'),
            ("directory", 'd'),
            ("classify", 'F'),
            ("color", '\x01'),
        ];
        let mut opts = match getopt("ls", args, "laAhRr1dtSF\x01", "", &long_names) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let (long, all, almost) = (opts.has('l'), opts.has('a'), opts.has('A'));
        let (short, deep, classify) = (opts.has('h'), opts.has('R'), opts.has('F'));
        if opts.rest.is_empty() {
            opts.rest.push(".".into());
        }
        let sort = |rows: &mut Vec<(String, &Node)>| {
            rows.sort_by_cached_key(|(n, _)| (n.trim_start_matches('.').to_lowercase(), n.clone()));
            match opts.last("tS") {
                Some('t') => rows.sort_by_key(|(_, n)| std::cmp::Reverse(n.mtime)),
                Some(_) => rows.sort_by_key(|(_, n)| std::cmp::Reverse(n.size())),
                None => {}
            }
            if opts.has('r') {
                rows.reverse();
            }
        };
        let render = |rows: &[(String, &Node)]| -> String {
            if long {
                return self.long_line(rows, short, classify);
            }
            let names = rows
                .iter()
                .map(|(name, n)| format!("{name}{}", if classify { mark(n) } else { "" }));
            if self.mark_listings && self.stdout_tty && !opts.has('1') && !rows.is_empty() {
                format!("\x1d{}\x1d\n", names.collect::<Vec<_>>().join("\x1f"))
            } else {
                names.map(|n| n + "\n").collect()
            }
        };
        let cred = self.cred();
        let (mut out, mut err) = (String::new(), String::new());
        let (mut files, mut dirs) = (Vec::new(), Vec::new());
        for op in &opts.rest {
            let as_link = long || classify || opts.has('d');
            let found = self.path(op).and_then(|p| {
                let link = self.fs.lget(&p, &cred)?;
                let node = if as_link {
                    link
                } else {
                    self.fs.get(&p, &cred)?
                };
                Ok((node, p))
            });
            match found {
                Ok((n, p)) if n.is_dir() && !opts.has('d') => dirs.push((op.clone(), n, p)),
                Ok((n, _)) => files.push((op.clone(), n)),
                Err(e) => err.push_str(&errline("ls", &format!("cannot access '{op}'"), &e)),
            }
        }
        sort(&mut files);
        out.push_str(&render(&files));
        let headers = opts.rest.len() > 1 || deep;
        let mut listed: Vec<_> = dirs.iter().map(|(op, n, _)| (op.clone(), *n)).collect();
        sort(&mut listed);
        // 스택이라 뒤에서부터 꺼낸다.
        let mut stack: Vec<(String, Comps)> = listed
            .iter()
            .rev()
            .filter_map(|(op, _)| {
                let p = dirs.iter().find(|d| &d.0 == op)?.2.clone();
                Some((op.clone(), p))
            })
            .collect();
        while let Some((op, p)) = stack.pop() {
            if out.len() > self.limits.max_output {
                break;
            }
            let p = &p;
            let list = match self.fs.list(p, &cred) {
                Ok(l) => l,
                Err(e) => {
                    err.push_str(&errline("ls", &format!("cannot open directory '{op}'"), &e));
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
            rows.extend(
                list.iter()
                    .filter(|(n, _)| all || almost || !n.starts_with('.'))
                    .map(|(n, node)| (n.clone(), node)),
            );
            sort(&mut rows);
            if deep {
                stack.extend(
                    rows.iter()
                        .rev()
                        .filter(|(n, node)| node.is_dir() && n != "." && n != "..")
                        .map(|(n, _)| {
                            let label = format!("{}/{n}", op.trim_end_matches('/'));
                            (label, [p.clone(), vec![n.clone()]].concat())
                        }),
                );
            }
            if long {
                let blocks: usize = rows.iter().map(|(_, n)| n.size().div_ceil(4096) * 4).sum();
                let total = if short {
                    human(blocks * 1024)
                } else {
                    blocks.to_string()
                };
                out.push_str(&format!("total {total}\n"));
            }
            out.push_str(&render(&rows));
        }
        CmdOut::done(out, err, 2)
    }

    fn cmd_mkdir(&mut self, args: &[String]) -> CmdOut {
        let long = [("parents", 'p'), ("verbose", 'v'), ("mode", 'm')];
        let opts = match getopt("mkdir", args, "pv", "m", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if opts.rest.is_empty() {
            return CmdOut::fail(
                "mkdir: missing operand\nTry 'mkdir --help' for more information.\n  → 만들 폴더 이름을 적어 주세요. 예: mkdir notes\n"
                    .into(),
                1,
            );
        }
        let mode = match opts.value('m') {
            None => None,
            Some(spec) => match apply_mode(spec, 0o777, true) {
                Some(mode) => Some(mode),
                None => {
                    return CmdOut::fail(
                        format!("mkdir: invalid mode ‘{spec}’\n  → 예: mkdir -m 700 폴더\n"),
                        1,
                    );
                }
            },
        };
        let (cred, gid) = (self.cred(), self.gid());
        let (mut out, mut err) = (String::new(), String::new());
        let created = |out: &mut String, name: &str| {
            if opts.has('v') {
                out.push_str(&format!("mkdir: created directory '{name}'\n"));
            }
        };
        for op in &opts.rest {
            let res = self.path(op).and_then(|p| {
                if !opts.has('p') {
                    self.fs.mkdir(&p, &cred, gid)?;
                    created(&mut out, op);
                    if let Some(mode) = mode {
                        self.fs.set_mode(&p, mode, &cred)?;
                    }
                    return Ok(());
                }
                for end in 1..=p.len() {
                    match self.fs.mkdir(&p[..end], &cred, gid) {
                        Err(Errno::Exist) if self.fs.get(&p[..end], &cred)?.is_dir() => {}
                        r => {
                            r?;
                            created(&mut out, &vfs::display(&p[..end]));
                            if let Some(mode) = mode.filter(|_| end == p.len()) {
                                self.fs.set_mode(&p, mode, &cred)?;
                            }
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
        let opts = match getopt("touch", args, "cam", "", &[("no-create", 'c')]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if opts.rest.is_empty() {
            return CmdOut::fail(
                "touch: missing file operand\nTry 'touch --help' for more information.\n  → 파일 이름을 적어 주세요. 예: touch memo.txt\n"
                    .into(),
                1,
            );
        }
        let (cred, gid) = (self.cred(), self.gid());
        let mut err = String::new();
        for op in &opts.rest {
            let res = self.path(op).and_then(|p| match self.fs.get(&p, &cred) {
                Ok(_) => self.fs.touch(&p, &cred),
                Err(Errno::NoEnt) if opts.has('c') => Ok(()),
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
        let long = [
            ("recursive", 'r'),
            ("force", 'f'),
            ("interactive", 'i'),
            ("dir", 'd'),
            ("verbose", 'v'),
        ];
        let opts = match getopt("rm", args, "rRfidv", "", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        // -i와 -f는 나중에 적은 쪽이 이긴다.
        let last = opts.last("if");
        let (recursive, force) = (opts.has('r') || opts.has('R'), last == Some('f'));
        if opts.rest.is_empty() {
            return if force {
                CmdOut::default()
            } else {
                CmdOut::fail(
                    "rm: missing operand\nTry 'rm --help' for more information.\n  → 지울 대상을 적어 주세요. 예: rm memo.txt\n".into(),
                    1,
                )
            };
        }
        let cred = self.cred();
        let (mut out, mut err) = (String::new(), String::new());
        for op in &opts.rest {
            let what = format!("cannot remove '{op}'");
            let mut removed = Vec::new();
            let last_part = op.trim_end_matches('/').rsplit('/').next();
            if matches!(last_part, Some("." | "..")) {
                err.push_str(&format!(
                    "rm: refusing to remove '.' or '..' directory: skipping '{op}'\n  → . 과 .. 는 지울 수 없어요. 폴더 이름을 적어 주세요.\n"
                ));
                continue;
            }
            if recursive && self.path(op).is_ok_and(|p| p.is_empty()) {
                err.push_str(
                    "rm: it is dangerous to operate recursively on '/'\n  → 맨 위(/)는 지울 수 없어요.\n",
                );
                continue;
            }
            let res = self.path(op).and_then(|p| {
                if self.holds_cwd(&p) {
                    return Err(Errno::Other(
                        "Device or resource busy",
                        "지금 있는 폴더(또는 그 위 폴더)는 지울 수 없어요. cd로 다른 곳에 가서 지우세요.",
                    ));
                }
                let n = self.fs.lget(&p, &cred)?;
                if n.is_dir() && !recursive {
                    if !opts.has('d') {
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
                if opts.has('v') {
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
        let long = [("verbose", 'v'), ("parents", 'p')];
        let opts = match getopt("rmdir", args, "vp", "", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if opts.rest.is_empty() {
            return CmdOut::fail(
                "rmdir: missing operand\nTry 'rmdir --help' for more information.\n  → 지울 폴더 이름을 적어 주세요. 예: rmdir notes\n"
                    .into(),
                1,
            );
        }
        // `-p a/b/c`는 c, b, a를 차례로 지운다.
        let mut ops = Vec::new();
        for op in &opts.rest {
            let mut name = op.trim_end_matches('/');
            ops.push(op.as_str());
            while opts.has('p')
                && let Some((parent, _)) = name.rsplit_once('/')
                && !parent.is_empty()
            {
                ops.push(parent);
                name = parent;
            }
        }
        let cred = self.cred();
        let (mut out, mut err) = (String::new(), String::new());
        for op in ops {
            let res = self.path(op).and_then(|p| {
                if self.holds_cwd(&p) {
                    return Err(Errno::Other(
                        "Device or resource busy",
                        "지금 있는 폴더(또는 그 위 폴더)는 지울 수 없어요. cd로 다른 곳에 가서 지우세요.",
                    ));
                }
                match &self.fs.lget(&p, &cred)?.data {
                    Data::File(_) | Data::Link(_) => return Err(Errno::NotDir),
                    Data::Dir(ch) if !ch.is_empty() => return Err(Errno::NotEmpty),
                    Data::Dir(_) => {}
                }
                self.fs.remove(&p, &cred)
            });
            match res {
                Ok(()) if opts.has('v') => {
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
        let long = [
            ("interactive", 'i'),
            ("no-clobber", 'n'),
            ("force", 'f'),
            ("verbose", 'v'),
            ("recursive", 'r'),
            ("archive", 'a'),
            ("preserve", 'p'),
        ];
        let (flags, long) = if is_mv {
            ("infv", &long[..4])
        } else {
            ("rRinfvpa", &long[..])
        };
        let opts = match getopt(cmd, args, flags, "", long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let Some((dest_arg, sources)) = opts.rest.split_last().filter(|(_, s)| !s.is_empty())
        else {
            let en = match opts.rest.first() {
                None => "missing file operand".to_string(),
                Some(a) => format!("missing destination file operand after '{a}'"),
            };
            return CmdOut::fail(
                format!(
                    "{cmd}: {en}\nTry '{cmd} --help' for more information.\n  → 원본과 대상을 모두 적어 주세요. 예: {cmd} memo.txt backup.txt\n"
                ),
                1,
            );
        };
        let (cred, gid) = (self.cred(), self.gid());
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
        let last = opts.last("inf");
        let recursive = opts.has('r') || opts.has('R') || opts.has('a');
        let keep = opts.has('p') || opts.has('a');
        let verbose = opts.has('v');
        let (mut out, mut err) = (String::new(), String::new());
        for src_arg in sources {
            let what = format!(
                "cannot {} '{src_arg}' to '{dest_arg}'",
                if is_mv { "move" } else { "copy" }
            );
            let found = self.path(src_arg).and_then(|p| {
                let dir = if is_mv || recursive {
                    self.fs.lget(&p, &cred)?.is_dir()
                } else {
                    self.fs.get(&p, &cred)?.is_dir()
                };
                Ok((p, dir))
            });
            let (src, src_is_dir) = match found {
                Ok(f) => f,
                Err(e) => {
                    err.push_str(&errline(cmd, &format!("cannot stat '{src_arg}'"), &e));
                    continue;
                }
            };
            if !is_mv && src_is_dir && !recursive {
                err.push_str(&format!(
                    "cp: -r not specified; omitting directory '{src_arg}'\n  → 폴더를 복사하려면 cp -r를 쓰세요.\n"
                ));
                continue;
            }
            // `cp -r a/. b`는 a의 내용을 b에 넣는다.
            let contents = !is_mv && (src_arg == "." || src_arg.ends_with("/."));
            let name = src.last().filter(|_| !contents);
            let (target, shown) = match (dest_is_dir, name) {
                (true, Some(name)) => (
                    [dest.clone(), vec![name.clone()]].concat(),
                    format!("{}/{name}", dest_arg.trim_end_matches('/')),
                ),
                _ => (dest.clone(), dest_arg.clone()),
            };
            let exists = self.fs.get(&target, &cred).is_ok_and(|n| !n.is_dir());
            if exists && matches!(last, Some('i' | 'n')) {
                if last == Some('i') {
                    err.push_str(&errline(
                        cmd,
                        &what,
                        &Errno::Other(
                            "-i asks before overwriting; not overwritten",
                            "이 실습은 되묻는 질문에 답을 받을 수 없어 덮어쓰지 않았어요. 덮어쓰려면 -i를 빼고 다시 치세요.",
                        ),
                    ));
                }
                continue;
            }
            if src == target {
                err.push_str(&format!(
                    "{cmd}: '{src_arg}' and '{shown}' are the same file\n  → 같은 파일이에요. 다른 이름이나 위치를 적어 주세요.\n"
                ));
                continue;
            }
            // `mv a.txt 없는폴더/`는 이름 바꾸기가 아니다.
            let res = if dest_arg.ends_with('/') && !dest_is_dir && !src_is_dir {
                Err(Errno::NotDir)
            } else if is_mv {
                if self.holds_cwd(&src) {
                    Err(Errno::Other(
                        "Device or resource busy",
                        "지금 있는 폴더(또는 그 위 폴더)는 옮길 수 없어요.",
                    ))
                } else {
                    self.fs.rename(&src, &target, &cred).map(|()| {
                        if verbose {
                            out.push_str(&format!("renamed '{src_arg}' -> '{shown}'\n"));
                        }
                    })
                }
            } else {
                self.fs
                    .copy(&src, &target, &cred, gid, keep, !recursive)
                    .map(|()| {
                        if !verbose {
                            return;
                        }
                        let base = src_arg.trim_end_matches('/').len();
                        for (name, ..) in self.walk(cmd, src_arg, src.clone(), &mut String::new()) {
                            let rest = &name[base.min(name.len())..];
                            out.push_str(&format!("'{name}' -> '{shown}{rest}'\n"));
                        }
                    })
            };
            if let Err(e) = res {
                // 원본 때문에 거부된 경우는 기존 안내를 쓴다.
                err.push_str(&if self.fs.writable(&dest, &cred) {
                    errline(cmd, &what, &e)
                } else {
                    write_errline(cmd, &what, dest_arg, &e)
                });
            }
        }
        CmdOut::done(out, err, 1)
    }

    fn cmd_chmod(&mut self, args: &[String]) -> CmdOut {
        // 모드가 `-w`처럼 `-`로 시작할 수 있어 `getopt`를 쓰지 않는다.
        let (mut args, mut opts) = (args, String::new());
        while let Some((a, tail)) = args.split_first() {
            let Some(fl) = a.strip_prefix('-').filter(|f| !f.is_empty()) else {
                break;
            };
            let known = match a.as_str() {
                "--" => Some(""),
                "--recursive" => Some("R"),
                "--verbose" => Some("v"),
                "--changes" => Some("c"),
                "--silent" | "--quiet" => Some("f"),
                _ if fl.chars().all(|c| "Rvcf".contains(c)) => Some(fl),
                _ if fl.chars().all(|c| "rwxXugoa,+-=".contains(c)) => break,
                _ => None,
            };
            let Some(known) = known else {
                return CmdOut::fail(unsupported_opt("chmod", a, "Rvcf"), 1);
            };
            opts.push_str(known);
            args = tail;
            if a == "--" {
                break;
            }
        }
        let Some((spec, ops)) = args.split_first().filter(|(_, o)| !o.is_empty()) else {
            let after = args
                .first()
                .map_or(String::new(), |a| format!(" after ‘{a}’"));
            return CmdOut::fail(
                format!(
                    "chmod: missing operand{after}\nTry 'chmod --help' for more information.\n  → 모드와 파일을 적어 주세요. 예: chmod 600 memo.txt, chmod u+x run.sh\n"
                ),
                1,
            );
        };
        if apply_mode(spec, 0, false).is_none() {
            return CmdOut::fail(
                format!(
                    "chmod: invalid mode: '{spec}'\n  → 숫자(예: 644, 755) 또는 u+x, go-w, a=r 같은 형식으로 적어 주세요. 특수 권한(4자리의 앞자리)은 아직 없어요.\n"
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
                let found = self.fs.get(&p, &cred).map(|n| (n.mode, n.is_dir()));
                let res = found.and_then(|(cur, dir)| {
                    let new = apply_mode(spec, cur, dir).unwrap_or(cur);
                    self.fs.set_mode(&p, new, &cred)?;
                    Ok((cur, new))
                });
                match res {
                    Ok((cur, new)) if cur != new && opts.contains(['v', 'c']) => out.push_str(
                        &format!("mode of '{name}' changed from {cur:04o} to {new:04o}\n"),
                    ),
                    Ok((_, new)) if opts.contains('v') => {
                        out.push_str(&format!("mode of '{name}' retained as {new:04o}\n"));
                    }
                    Ok(_) => {}
                    Err(e) => {
                        let what = format!("changing permissions of '{name}'");
                        err.push_str(&errline("chmod", &what, &e));
                    }
                }
                if !opts.contains('R') || !self.fs.get(&p, &cred).is_ok_and(Node::is_dir) {
                    continue;
                }
                match self.fs.list(&p, &cred) {
                    // chmod -R은 속에서 만난 링크를 따라가지 않는다.
                    Ok(kids) => stack.extend(
                        kids.iter()
                            .rev()
                            .filter(|(_, n)| n.is_dir() || n.is_file())
                            .map(|(k, _)| {
                                let child = [p.clone(), vec![k.clone()]].concat();
                                (format!("{}/{k}", name.trim_end_matches('/')), child)
                            }),
                    ),
                    Err(e) => err.push_str(&errline("chmod", &name, &e)),
                }
            }
        }
        // `-f`는 오류 글만 숨기고 종료 코드는 남긴다.
        let code = i32::from(!err.is_empty());
        if opts.contains('f') {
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
