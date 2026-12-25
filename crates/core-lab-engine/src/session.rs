//! 실습 세션: 가상 파일시스템·현재 사용자·기록·목표 상태. 세션끼리는 아무것도 공유하지 않는다.
use crate::Limits;
use crate::cmds::write_errline;
use crate::def::{Accounts, Check, LabDef, LabError, parse_mode};
use crate::expand::Var;
use crate::opts::wants_help;
use crate::parse::{self, Compound, INCOMPLETE, Link, Pipeline, Redirect, Script, Stage, Word};
use crate::screen::{SAVE, Screen};
use crate::script::Ctl;
use crate::sudo::{explain, is_sudo};
use crate::vfs::{self, Comps, Cred, Data, Errno, Vfs};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

/// 한 줄에서 쓸 수 있는 `$( )`의 수.
const MAX_SUBS: usize = 32;
/// 변수 하나의 길이와 변수 개수의 상한.
const MAX_VAR: usize = 16 * 1024;
const MAX_VARS: usize = 128;
/// 여러 줄로 이어 치는 명령 하나의 최대 바이트.
const MAX_PENDING: usize = 16 * 1024;

/// 1번(출력)과 2번(오류)이 가는 곳.
#[derive(Clone)]
enum Dest {
    /// 파이프의 다음 명령, 마지막이면 화면.
    Out,
    Screen,
    File(Comps, String),
}

/// `$( )`와 파이프 단계가 끝나면 되돌리는 것(bash의 하위 셸).
pub(crate) struct Shell {
    cwd: Comps,
    prev: Option<Comps>,
    vars: BTreeMap<String, Var>,
    funcs: BTreeMap<String, Arc<Compound>>,
    aliases: BTreeMap<String, String>,
    args: Vec<String>,
}

/// 명령 한 줄의 결과.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Output {
    pub text: String,
    /// 화면을 지워야 한다(`clear`).
    pub clear: bool,
    /// 줄 안의 명령 중 하나라도 실패했거나 해석하지 못했다.
    pub failed: bool,
    /// 이 줄이 연 전체 화면 프로그램(차례대로).
    pub screens: Vec<Screen>,
}

pub struct Session {
    pub(crate) fs: Vfs,
    pub(crate) acc: Accounts,
    pub(crate) uid: u32,
    pub(crate) home: Comps,
    pub(crate) cwd: Comps,
    /// `cd -`가 돌아갈 직전 폴더.
    pub(crate) prev: Option<Comps>,
    pub(crate) limits: Limits,
    pub(crate) history: Vec<String>,
    /// 상한을 넘어 버린 기록 수(`history`의 번호가 이어지게).
    pub(crate) history_dropped: usize,
    pub(crate) vars: BTreeMap<String, Var>,
    pub(crate) funcs: BTreeMap<String, Arc<Compound>>,
    pub(crate) aliases: BTreeMap<String, String>,
    /// 함수의 인자 `$1…`
    pub(crate) args: Vec<String>,
    /// 함수마다 `local`이 가린 값들.
    pub(crate) locals: Vec<Vec<(String, Option<Var>)>>,
    /// `done < 파일`처럼 복합 명령이 받은 입력과, `read`가 읽은 자리.
    pub(crate) input: Option<(String, usize)>,
    /// 복합 명령에 붙은 `2>`: 안쪽 명령의 오류가 갈 곳.
    err_to: Dest,
    /// 아직 끝나지 않은 입력(`if …; then`, `<<EOF`).
    pending: Option<String>,
    pub(crate) ctl: Option<Ctl>,
    pub(crate) steps: usize,
    pub(crate) started: Instant,
    pub(crate) depth: usize,
    pub(crate) loops: usize,
    pub(crate) calls: usize,
    /// `$?`
    pub(crate) status: i32,
    /// 표준 입력이 `< 파일`인가(`wc`의 칸 너비가 달라진다).
    pub(crate) stdin_file: bool,
    /// 지금 단계를 `sudo`로 쳤다(리다이렉트 오류에도 안내를 붙인다).
    sudo: bool,
    /// 지금 명령의 출력이 화면으로 바로 간다(`ls`가 여러 칸으로 낸다).
    pub(crate) stdout_tty: bool,
    pub(crate) mark_listings: bool,
    /// 이번 파이프라인에서 화면에 바로 보일 글.
    pub(crate) screen: String,
    pub(crate) failed: bool,
    clear: bool,
    pub(crate) screens: Vec<Screen>,
    pub(crate) cut: bool,
    subs: usize,
    /// 이번 줄에서 `>`가 명령보다 먼저 비운, 그 명령이 읽을 파일: (이유, 비우기 전 내용).
    clobbered: Option<(String, String)>,
    /// 이번 줄에서 `find -exec`·`xargs`가 부른 명령 수, 그중 서버에 묻는 것, 겹친 깊이.
    pub(crate) runs: usize,
    pub(crate) server_runs: usize,
    pub(crate) nest: usize,
    sub_status: Option<i32>,
    /// 이번 줄에서 성공한 명령 (이름, 인자를 소문자로 이은 글).
    pub(crate) ran: Vec<(String, String)>,
    /// `ran` 가운데 채점할 파이프라인이 시작하는 곳.
    pub(crate) ran_from: usize,
    goals: Vec<(Check, bool)>,
    hints: Vec<String>,
    hints_shown: usize,
    pub(crate) http: Vec<crate::http::RouteDef>,
    pub(crate) sqlite: Option<crate::sqlite::SqliteDef>,
    pub(crate) net: Option<crate::net::NetDef>,
}

impl Session {
    /// 정의를 검증하고 처음 상태의 세션을 만든다.
    pub fn new(def: &LabDef, limits: Limits) -> Result<Self, LabError> {
        let (acc, fs) = def.build(limits)?;
        let uid = acc.uid(&def.user).unwrap_or(0);
        let home = if uid == 0 {
            vec!["root".to_string()]
        } else {
            vec!["home".to_string(), def.user.clone()]
        };
        let cwd = vfs::normalize(&[], &def.cwd, limits.max_depth).unwrap_or_default();
        let mut vars = BTreeMap::new();
        let shown_home = vfs::display(&home);
        for (name, value, exported) in [
            ("HOME", shown_home.as_str(), true),
            ("USER", def.user.as_str(), true),
            ("LOGNAME", def.user.as_str(), true),
            ("SHELL", "/bin/bash", true),
            ("PATH", "/usr/local/bin:/usr/bin:/bin", true),
            ("HOSTNAME", "hoodlab", false),
        ] {
            let value = value.to_string();
            vars.insert(name.to_string(), Var { value, exported });
        }
        Ok(Self {
            fs,
            acc,
            uid,
            home,
            cwd,
            prev: None,
            limits,
            history: Vec::new(),
            history_dropped: 0,
            vars,
            funcs: BTreeMap::new(),
            aliases: BTreeMap::new(),
            args: Vec::new(),
            locals: Vec::new(),
            input: None,
            err_to: Dest::Screen,
            pending: None,
            ctl: None,
            steps: 0,
            started: Instant::now(),
            depth: 0,
            loops: 0,
            calls: 0,
            status: 0,
            stdin_file: false,
            sudo: false,
            stdout_tty: false,
            mark_listings: false,
            screen: String::new(),
            failed: false,
            clear: false,
            screens: Vec::new(),
            cut: false,
            subs: 0,
            clobbered: None,
            runs: 0,
            server_runs: 0,
            nest: 0,
            sub_status: None,
            ran: Vec::new(),
            ran_from: 0,
            goals: def.goals.iter().map(|g| (g.check.clone(), false)).collect(),
            hints: def.hints.clone(),
            hints_shown: 0,
            http: def.http.clone(),
            sqlite: def.sqlite.clone(),
            net: def.net.clone(),
        })
    }

    /// 화면에 내는 `ls` 목록을 `\x1d이름\x1f이름\x1d`로 표시한다. 칸 배치는 폭을 아는 터미널이 한다.
    pub fn mark_listings(&mut self) {
        self.mark_listings = true;
    }

    /// `rookie@hoodlab:~/Downloads$ ` 꼴 프롬프트.
    pub fn prompt(&self) -> String {
        // bash의 이어 치기 프롬프트.
        if self.pending.is_some() {
            return "> ".to_string();
        }
        let place = match self.cwd.strip_prefix(self.home.as_slice()) {
            Some([]) => "~".to_string(),
            Some(rest) => format!("~/{}", rest.join("/")),
            None => vfs::display(&self.cwd),
        };
        let name = self.acc.user_name(self.uid).unwrap_or("?");
        format!(
            "{name}@hoodlab:{place}{} ",
            if self.uid == 0 { '#' } else { '$' }
        )
    }

    /// 목표별 달성 여부(정의 순서).
    pub fn goals(&self) -> Vec<bool> {
        self.goals.iter().map(|g| g.1).collect()
    }

    pub fn is_complete(&self) -> bool {
        self.goals.iter().all(|g| g.1)
    }

    /// 지금 상태만으로 다시 채점한다(한 번 달성했어도 되돌렸으면 미달).
    pub fn goals_now(&self) -> Vec<bool> {
        self.goals.iter().map(|g| self.eval(&g.0)).collect()
    }

    /// `text`를 통째로 담은 파일이 하나라도 있는가.
    pub fn holds_text(&self, text: &str) -> bool {
        self.fs.any_file(|t| t.contains(text))
    }

    /// `path`에 파일이 없고 `text`도 어느 파일에도 남지 않았다(옮긴 것은 잃은 게 아니다).
    pub fn lost(&self, path: &str, text: &str) -> bool {
        !self.eval(&Check::FileExists { path: path.into() }) && !self.holds_text(text)
    }

    /// 다음 힌트를 공개하고 돌려준다. 모두 공개했으면 `None`.
    pub fn next_hint(&mut self) -> Option<&str> {
        let h = self.hints.get(self.hints_shown)?;
        self.hints_shown += 1;
        Some(h)
    }

    pub fn hints_shown(&self) -> usize {
        self.hints_shown
    }

    pub fn hints_total(&self) -> usize {
        self.hints.len()
    }

    /// 마지막 줄에서 `sort f > f`처럼 읽을 파일을 먼저 비웠으면 (이유, 비우기 전 내용).
    pub fn clobbered(&self) -> Option<(&str, &str)> {
        let (why, old) = self.clobbered.as_ref()?;
        Some((why, old))
    }

    /// 마지막 줄에서 성공한 명령 이름.
    pub fn ran(&self) -> impl Iterator<Item = &str> {
        self.ran.iter().map(|(name, _)| name.as_str())
    }

    /// 명령 한 줄을 실행한다. 어떤 입력이든 패닉하지 않고 안내 문장을 돌려준다.
    /// `if …; then`이나 `<<EOF`처럼 끝나지 않은 줄은 다음 줄들과 이어서 실행한다.
    pub fn run(&mut self, line: &str) -> Output {
        let msg = |t: String| Output {
            text: t,
            failed: true,
            ..Output::default()
        };
        let too_long = || {
            msg(format!(
                "명령이 너무 길어요(최대 {}바이트).\n",
                self.limits.max_line
            ))
        };
        self.ran.clear();
        self.ran_from = 0;
        self.clobbered = None;
        self.screens.clear();
        if let Some(request) = line.strip_prefix(SAVE) {
            return self.save(request);
        }
        // Ctrl+C: 이어 치던 것을 버린다.
        if line == "\x03" {
            self.pending = None;
            return Output::default();
        }
        if line.len() > self.limits.max_line {
            return too_long();
        }
        if line.chars().any(|c| c.is_control() && c != '\t') {
            return msg("입력할 수 없는 제어 문자가 들어 있어요.\n".into());
        }
        let mut recalled = None;
        let waited = self.pending.is_some();
        let text = match self.pending.take() {
            // 히어독 본문은 앞 빈칸도 내용이라 다듬지 않는다.
            Some(before) => format!("{before}\n{line}"),
            None => {
                let line = line.trim();
                if line.is_empty() {
                    return Output::default();
                }
                recalled = match self.recall(line) {
                    Ok(r) => r,
                    Err(m) => {
                        self.status = 1;
                        return msg(m);
                    }
                };
                if recalled.as_ref().is_some_and(|l| l.len() > MAX_PENDING) {
                    return too_long();
                }
                recalled.clone().unwrap_or_else(|| line.to_string())
            }
        };
        if text.len() > MAX_PENDING {
            return msg("이어 친 명령이 너무 길어요. 처음부터 더 짧게 다시 쳐 주세요.\n".into());
        }
        let parsed = parse::parse(&text, &self.aliases);
        if matches!(&parsed, Err(e) if e == INCOMPLETE) {
            self.pending = Some(text);
            return Output {
                text: if waited {
                    String::new()
                } else {
                    "  → 명령이 아직 끝나지 않았어요. 이어서 치세요. 그만두려면 Ctrl+C\n".into()
                },
                ..Output::default()
            };
        }
        if self.history.len() >= self.limits.max_history {
            self.history.remove(0);
            self.history_dropped += 1;
        }
        self.history.push(text);

        (self.subs, self.cut) = (0, false);
        (self.runs, self.server_runs) = (0, 0);
        self.start_line_budget();
        let mut out = self.exec_line(parsed);
        self.cut |= out.text.len() > self.limits.max_output;
        truncate(&mut out.text, self.limits.max_output);
        if self.cut {
            out.text
                .push_str("\n… 출력이 너무 길어서 여기까지만 보여 드려요.\n");
        }
        // bash처럼 불러온 명령을 먼저 보여 준다.
        if let Some(l) = &recalled {
            out.text = format!("{l}\n{}", out.text);
        }
        self.update_goals();
        out.screens = std::mem::take(&mut self.screens);
        out
    }

    fn exec_line(&mut self, parsed: Result<Script, String>) -> Output {
        let mut all = Output::default();
        let error = match parsed {
            Err(m) => format!("{m}\n"),
            Ok(list) if self.too_many_stages(&list) => format!(
                "파이프(|)는 {}개까지만 이을 수 있어요.\n",
                self.limits.max_stages
            ),
            Ok(list) => {
                for p in &list {
                    if matches!(self.ctl, Some(Ctl::Abort)) {
                        break;
                    }
                    if self.skipped(p) {
                        continue;
                    }
                    self.ran_from = self.ran.len();
                    self.screen.clear();
                    (self.failed, self.clear) = (false, false);
                    let out = self.pipeline(p, false);
                    if self.clear {
                        all.text.clear();
                        all.clear = true;
                    }
                    all.text.push_str(&self.screen);
                    all.text.push_str(&out);
                    all.failed |= self.failed;
                    self.cut |= all.text.len() > self.limits.max_output;
                    truncate(&mut all.text, self.limits.max_output);
                    // 한 줄씩 친 것과 같게, 명령마다 채점한다.
                    self.update_goals();
                }
                return all;
            }
        };
        self.status = 2;
        all.text = error;
        all.failed = true;
        all
    }

    fn too_many_stages(&self, list: &[Pipeline]) -> bool {
        list.iter().any(|p| p.stages.len() > self.limits.max_stages)
    }

    pub(crate) fn skipped(&self, p: &Pipeline) -> bool {
        match p.link {
            Link::Then => false,
            Link::And => self.status != 0,
            Link::Or => self.status == 0,
        }
    }

    pub(crate) fn snapshot(&self) -> Shell {
        Shell {
            cwd: self.cwd.clone(),
            prev: self.prev.clone(),
            vars: self.vars.clone(),
            funcs: self.funcs.clone(),
            aliases: self.aliases.clone(),
            args: self.args.clone(),
        }
    }

    pub(crate) fn restore(&mut self, s: Shell) {
        (self.cwd, self.prev, self.vars) = (s.cwd, s.prev, s.vars);
        (self.funcs, self.aliases, self.args) = (s.funcs, s.aliases, s.args);
    }

    /// 마지막 단계의 표준 출력을 돌려준다. `capture`는 `$( )` 안.
    pub(crate) fn pipeline(&mut self, p: &Pipeline, capture: bool) -> String {
        let stages = &p.stages;
        let mut data = None;
        for (i, stage) in stages.iter().enumerate() {
            let last = i + 1 == stages.len();
            // 파이프 속의 cd·대입은 밖에 남지 않는다.
            let outer = (stages.len() > 1).then(|| self.snapshot());
            data = Some(self.stage(stage, data.take(), last && !capture));
            if let Some(outer) = outer {
                self.restore(outer);
            }
        }
        if p.negate && self.ctl.is_none() {
            self.status = i32::from(self.status == 0);
            self.failed = self.status != 0;
        }
        data.unwrap_or_default()
    }

    /// `$( )`. 끝의 줄바꿈은 떼고, 오류는 화면에 남긴다.
    pub(crate) fn substitute(&mut self, list: &[Pipeline]) -> String {
        // 반복 안에서는 명령 수 상한이 막는다.
        self.subs += usize::from(self.depth == 0);
        if self.subs > MAX_SUBS || self.too_many_stages(list) {
            self.screen
                .push_str("bash: 명령 치환 $( )이나 파이프가 너무 많아요. 나눠서 쳐 주세요.\n");
            (self.status, self.failed) = (1, true);
            return String::new();
        }
        let (outer, clear, from) = (self.snapshot(), self.clear, self.ran_from);
        let mut out = String::new();
        for p in list {
            if self.ctl.is_some() {
                break;
            }
            if !self.skipped(p) {
                out.push_str(&self.pipeline(p, true));
                self.cut |= out.len() > self.limits.max_output;
                truncate(&mut out, self.limits.max_output);
            }
        }
        if !matches!(self.ctl, Some(Ctl::Abort)) {
            self.ctl = None;
        }
        self.restore(outer);
        (self.clear, self.ran_from) = (clear, from);
        self.sub_status = Some(self.status);
        out.truncate(out.trim_end_matches('\n').len());
        out
    }

    pub(crate) fn assign(&mut self, name: &str, value: String, append: bool) -> Result<(), String> {
        let old = self.vars.get(name);
        let exported = old.is_some_and(|v| v.exported);
        let value = match old {
            Some(old) if append => old.value.clone() + &value,
            _ => value,
        };
        if value.len() > MAX_VAR || (old.is_none() && self.vars.len() >= MAX_VARS) {
            return Err(format!(
                "bash: {name}: 변수가 너무 크거나 많아요(값 {MAX_VAR}바이트, {MAX_VARS}개까지).\n"
            ));
        }
        self.vars.insert(name.to_string(), Var { value, exported });
        Ok(())
    }

    /// 리다이렉트 대상 낱말 하나.
    fn target(&mut self, word: &Word) -> Result<String, String> {
        let mut found = self.expand(std::slice::from_ref(word))?;
        match found.pop() {
            Some(name) if found.is_empty() => Ok(name),
            _ => Err(
                "bash: ambiguous redirect\n  → 리다이렉트 대상은 파일 이름 하나여야 해요.\n".into(),
            ),
        }
    }

    pub(crate) fn path_of(&self, name: &str) -> Result<Comps, Errno> {
        vfs::normalize(&self.cwd, name, self.limits.max_depth)
    }

    /// 파이프 한 단계. 다음 단계(마지막이면 화면)로 갈 표준 출력을 돌려준다.
    fn stage(&mut self, stage: &Stage, piped: Option<String>, to_screen: bool) -> String {
        let mut out = String::new();
        let (mut fd1, mut fd2) = (Dest::Out, self.err_to.clone());
        if let Err(mut e) = self.try_stage(stage, piped, to_screen, &mut fd1, &mut fd2, &mut out) {
            if self.sudo {
                explain(&mut e);
            }
            (self.status, self.failed) = (1, true);
            // `2>/dev/null > /없는/곳`처럼 이미 돌려놓은 곳으로 보낸다.
            self.route(&fd2, &e, true, to_screen, &mut out);
        }
        out
    }

    fn try_stage(
        &mut self,
        stage: &Stage,
        piped: Option<String>,
        to_screen: bool,
        fd1: &mut Dest,
        fd2: &mut Dest,
        out: &mut String,
    ) -> Result<(), String> {
        if !self.tick() {
            return Ok(());
        }
        self.sub_status = None;
        let mut words = self.expand(&stage.words)?;
        // `sudo 명령`은 뒤의 명령을 친 것과 같게 처리한다.
        let sudo = words.first().is_some_and(|w| is_sudo(w));
        self.sudo = sudo;
        if sudo {
            words = match self.unsudo(&words[1..]) {
                Ok(rest) => rest,
                Err(r) => {
                    self.status = r.code;
                    self.failed |= r.code != 0;
                    self.route(fd2, &r.err, true, to_screen, out);
                    self.route(fd1, &r.out, false, to_screen, out);
                    return Ok(());
                }
            };
        }
        for a in &stage.assigns {
            let value = self.expand_one(&a.value)?;
            // shortcut: `이름=값 명령`은 값을 버린다. 환경 변수를 읽는 명령이 생기면 그때 넘긴다.
            if words.is_empty() {
                self.assign(&a.name, value, a.append)?;
            }
        }
        let typed = stage.redirects.iter().any(|r| {
            matches!(
                r,
                Redirect::Input(_) | Redirect::Text(_) | Redirect::Here(_)
            )
        });
        // 키보드로 내용을 받는 `cat > f`는 없다. 파일을 비우지 않고 방법을 알려 준다.
        if words.len() == 1
            && words[0] == "cat"
            && piped.is_none()
            && !typed
            && self.input.is_none()
        {
            for r in &stage.redirects {
                if let Redirect::File {
                    out: true,
                    append,
                    target,
                    ..
                } = r
                {
                    let op = if *append { ">>" } else { ">" };
                    let name = self.target(target)?;
                    return Err(format!(
                        "cat: 키보드로 내용을 입력받는 기능은 없어요.\n  → 대신 이렇게 쓰세요: echo 글 {op} {name}\n"
                    ));
                }
            }
        }
        let (mut stdin, mut from_file, mut read) = (piped, false, Vec::new());
        let mut input_path = None;
        for r in &stage.redirects {
            match r {
                Redirect::Dup { from, to } => {
                    let dest = if *to == 1 { fd1.clone() } else { fd2.clone() };
                    *if *from == 1 { &mut *fd1 } else { &mut *fd2 } = dest;
                }
                Redirect::Text(word) => {
                    stdin = Some(self.expand_one(word)? + "\n");
                    from_file = false;
                }
                Redirect::Here(body) => {
                    stdin = Some(match body.get() {
                        Some(word) => self.expand_one(word)?,
                        None => String::new(),
                    });
                    from_file = false;
                }
                Redirect::Input(word) => {
                    let name = self.target(word)?;
                    let cred = self.acc.cred(self.uid);
                    let (text, path) = self
                        .path_of(&name)
                        .and_then(|p| Ok((self.fs.read(&p, &cred)?.to_string(), p)))
                        .map_err(|e| write_errline("bash", &name, &name, &e))?;
                    stdin = Some(text);
                    input_path = Some(path);
                    from_file = true;
                    read.push(name);
                }
                Redirect::File {
                    out: to_out,
                    err: to_err,
                    append,
                    target,
                } => {
                    let name = self.target(target)?;
                    let (cred, gid) = (self.acc.cred(self.uid), self.acc.primary_gid(self.uid));
                    let before = self
                        .path_of(&name)
                        .ok()
                        .filter(|_| !*append)
                        .and_then(|p| Some((self.fs.read(&p, &cred).ok()?.to_string(), p)));
                    // bash처럼 명령보다 먼저 열어서, 못 열면 명령을 실행하지 않는다.
                    let path = self
                        .path_of(&name)
                        .and_then(|p| self.fs.write(&p, "", *append, &cred, gid).map(|()| p))
                        .map_err(|e| write_errline("bash", &name, &name, &e))?;
                    if let Some((old, p)) = before {
                        let same_input = from_file && input_path.as_ref() == Some(&p);
                        // `< f > f`는 열어 둔 입력도 같이 비워진다.
                        if same_input {
                            stdin = Some(String::new());
                        }
                        if let Some((cmd, args)) = words.split_first()
                            && !old.is_empty()
                            && self.clobbered.is_none()
                            && (same_input
                                || args.iter().any(|a| self.path_of(a).is_ok_and(|a| a == p)))
                        {
                            let why = format!(
                                "{name} 파일이 비었어요. 셸은 {cmd}를 실행하기 전에 > 뒤의 파일부터 비워요. 그래서 {cmd}가 읽을 때는 이미 아무것도 없었어요. 결과는 다른 이름으로 저장하세요(예: > {name}.new)."
                            );
                            self.clobbered = Some((why, old));
                        }
                    }
                    let dest = Dest::File(path, name);
                    if *to_out {
                        *fd1 = dest.clone();
                    }
                    if *to_err {
                        *fd2 = dest;
                    }
                }
            }
        }
        // sudo는 셸 함수를 부르지 못한다.
        let function = words
            .first()
            .filter(|_| !sudo)
            .and_then(|w| self.funcs.get(w).cloned());
        if let Some(body) = stage.compound.clone().or_else(|| function.clone()) {
            // 안쪽 명령의 출력이 곧바로 화면에 갈 수 있으면 차례대로 쌓고, 아니면 모아서 보낸다.
            let capture = !(to_screen && matches!(fd1, Dest::Out));
            let err_to = std::mem::replace(&mut self.err_to, fd2.clone());
            let input = stdin.map(|text| self.input.replace((text, 0)));
            let text = if function.is_some() {
                self.call(&body, &words[1..], capture)
            } else {
                self.compound(&body, capture)
            };
            if let Some(before) = input {
                self.input = before;
            }
            self.err_to = err_to;
            self.route(fd1, &text, false, to_screen, out);
            return Ok(());
        }
        let Some((name, args)) = words.split_first() else {
            self.status = self.sub_status.unwrap_or(0);
            self.failed |= self.status != 0;
            return Ok(());
        };
        if let Some(r) = self.control(name, args, stdin.as_deref()) {
            self.status = r.code;
            self.failed |= r.code != 0;
            self.route(fd2, &r.err, true, to_screen, out);
            return Ok(());
        }
        if !self.may_ask_server(name) {
            return Ok(());
        }
        if stdin.is_none() {
            stdin = self.inherited_input(name, args);
        }
        self.stdin_file = from_file;
        self.stdout_tty = to_screen && matches!(fd1, Dest::Out);
        if self.stdout_tty
            && let Some((code, mut err)) = self.open_screen(name, args, stdin.as_deref())
        {
            if sudo {
                explain(&mut err);
            }
            self.status = code;
            self.failed |= code != 0;
            self.route(fd2, &err, true, to_screen, out);
            return Ok(());
        }
        let mut r = self.exec(name, args, stdin.as_deref());
        if sudo {
            explain(&mut r.err);
        }
        self.clear |= r.clear;
        self.status = r.code;
        self.failed |= r.code != 0;
        if r.code == 0 {
            self.note_ran(name, args, &read);
        }
        // 단계 사이에 흐르는 데이터도 한도를 넘지 않게 자른다.
        self.cut |= r.out.len() > self.limits.max_output;
        truncate(&mut r.out, self.limits.max_output);
        self.route(fd2, &r.err, true, to_screen, out);
        self.route(fd1, &r.out, false, to_screen, out);
        Ok(())
    }

    /// 복합 명령이 받은 입력의 남은 부분. 파일을 받지 않은 명령이면 읽은 것으로 친다.
    fn inherited_input(&mut self, name: &str, args: &[String]) -> Option<String> {
        const READERS: &[&str] = &[
            "cat",
            "sort",
            "uniq",
            "wc",
            "tr",
            "head",
            "tail",
            "grep",
            "sed",
            "awk",
            "cut",
            "tac",
            "nl",
            "rev",
            "tee",
            "base64",
            "xxd",
            "strings",
            "md5sum",
            "sha256sum",
            "less",
            "more",
            "xargs",
        ];
        let (text, at) = self.input.as_ref()?;
        if !READERS.contains(&name) {
            return None;
        }
        let rest = text[*at..].to_string();
        let cred = self.acc.cred(self.uid);
        let has_file = args.iter().any(|a| {
            !a.starts_with('-')
                && self
                    .path_of(a)
                    .is_ok_and(|p| self.fs.get(&p, &cred).is_ok())
        });
        if !has_file && let Some((text, at)) = &mut self.input {
            *at = text.len();
        }
        Some(rest)
    }

    /// 성공한 명령을 채점용으로 적는다. `read`는 `<`로 읽은 파일.
    pub(crate) fn note_ran(&mut self, name: &str, args: &[String], read: &[String]) {
        // `--help`와 파일을 다루지 않는 명령은 실행한 것으로 치지 않는다.
        if wants_help(name, args) || matches!(name, "true" | "false" | "test" | "[" | "man") {
            return;
        }
        // `less`, `more`, `tac`, `nl`로 읽은 것은 `cat`으로 읽은 것과 같다.
        let name = if matches!(name, "less" | "more" | "tac" | "nl") {
            "cat"
        } else {
            name
        };
        let args = [args, read].concat().join(" ").to_lowercase();
        self.ran.push((name.to_string(), args));
    }

    fn route(&mut self, dest: &Dest, text: &str, error: bool, to_screen: bool, out: &mut String) {
        // 파일이나 파이프로 가는 오류에는 우리말 안내를 빼서 실제 리눅스와 같은 줄만 남긴다.
        let plain = || -> String {
            text.split_inclusive('\n')
                .filter(|l| !l.starts_with("  → "))
                .collect()
        };
        match dest {
            Dest::Screen => self.screen.push_str(text),
            Dest::Out if !error => out.push_str(text),
            Dest::Out if to_screen => self.screen.push_str(text),
            Dest::Out => out.push_str(&plain()),
            Dest::File(path, name) => {
                let text = if error { plain() } else { text.to_string() };
                // 명령이 그 파일을 지웠다면 버린다(지워진 파일에 쓰는 것과 같다).
                if text.is_empty() || self.fs.get(path, &Cred::root()).is_err() {
                    return;
                }
                let gid = self.acc.primary_gid(self.uid);
                if let Err(e) = self.fs.write(path, &text, true, &Cred::root(), gid) {
                    self.screen.push_str(&write_errline("bash", name, name, &e));
                    (self.status, self.failed) = (1, true);
                }
            }
        }
    }

    pub(crate) fn update_goals(&mut self) {
        for i in 0..self.goals.len() {
            if !self.goals[i].1 {
                self.goals[i].1 = self.eval(&self.goals[i].0);
            }
        }
    }

    fn eval(&self, check: &Check) -> bool {
        let root = Cred::root();
        let node = |path: &str| {
            let p = vfs::normalize(&[], path, self.limits.max_depth).ok()?;
            self.fs.raw(&p, &root).ok()
        };
        match check {
            Check::Cwd { path } => {
                vfs::normalize(&[], path, self.limits.max_depth).is_ok_and(|p| p == self.cwd)
            }
            Check::DirExists { path } => node(path).is_some_and(|n| n.is_dir()),
            Check::FileExists { path } => node(path).is_some_and(|n| n.is_file()),
            Check::Missing { path } => node(path).is_none(),
            Check::Mode { path, mode } => node(path)
                .is_some_and(|n| (n.is_dir() || n.is_file()) && Some(n.mode) == parse_mode(mode)),
            Check::FileText { path, equals } => node(path)
                .is_some_and(|n| matches!(&n.data, Data::File(t) if same_text(body_of(t), equals))),
            Check::Versions {
                path,
                equals,
                at_least,
            } => node(path).is_some_and(
                |n| matches!(&n.data, Data::File(t) if same_versions(t, equals, at_least)),
            ),
            Check::Ran { command, arg, with } => {
                self.ran[self.ran_from..].iter().any(|(name, args)| {
                    command.as_ref().is_none_or(|c| {
                        // `cat` 목표는 "파일 읽기"라서 `head`·`tail`로 읽어도 된다.
                        c == name || (c == "cat" && matches!(name.as_str(), "head" | "tail"))
                    }) && arg
                        .as_ref()
                        .is_none_or(|a| args.contains(&a.to_lowercase()))
                        && with.iter().all(|group| {
                            group
                                .iter()
                                .any(|w| args.split_whitespace().any(|t| t == w.to_lowercase()))
                        })
                })
            }
            Check::All { checks } => checks.iter().all(|c| self.eval(c)),
            Check::Event { .. } => false,
        }
    }
}

/// `curl -i`로 저장한 응답은 상태 줄과 헤더를 빼고 본문만 채점한다.
fn body_of(text: &str) -> &str {
    match text.split_once("\n\n") {
        Some((head, body)) if head.starts_with("HTTP/1.1 ") => body,
        _ => text,
    }
}

/// 앞뒤 공백과 줄 안의 빈칸 폭은 따지지 않는다(`uniq -c`와 awk로 센 결과는 폭만 다르다).
fn same_text(a: &str, b: &str) -> bool {
    let words = |line: &'_ str| {
        line.split_whitespace()
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    a.trim().lines().map(words).eq(b.trim().lines().map(words))
}

fn same_versions(text: &str, equals: &str, at_least: &[String]) -> bool {
    let (got, want) = (text.trim().lines(), equals.trim().lines());
    got.clone().count() == want.clone().count()
        && got.zip(want).all(|(got, want)| {
            let (got, want) = (got.trim(), want.trim());
            got == want
                || want.split_once("==").is_some_and(|(name, min)| {
                    at_least.iter().any(|n| n == name)
                        && got
                            .strip_prefix(name)
                            .and_then(|rest| rest.strip_prefix("=="))
                            .and_then(version)
                            .zip(version(min))
                            .is_some_and(|(got, min)| got >= min)
                })
        })
}

/// 점으로 나눈 숫자. 끝의 0은 떼어 `4.3`과 `4.3.0`을 같게 본다.
fn version(text: &str) -> Option<Vec<u64>> {
    let mut parts = text
        .split('.')
        .map(|p| {
            p.bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| p.parse().ok())?
        })
        .collect::<Option<Vec<u64>>>()?;
    while parts.last() == Some(&0) {
        parts.pop();
    }
    Some(parts)
}

/// 글자 경계에 맞춰 `max` 바이트 이하로 자른다.
pub(crate) fn truncate(s: &mut String, max: usize) {
    if s.len() > max {
        let mut end = max;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
    }
}
