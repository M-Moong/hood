//! 실습 세션: 가상 파일시스템·현재 사용자·기록·목표 상태. 세션끼리는 아무것도 공유하지 않는다.
use crate::Limits;
use crate::cmds::write_errline;
use crate::def::{Accounts, Check, LabDef, LabError, parse_mode};
use crate::parse::{self, Redirect, Stage};
use crate::vfs::{self, Comps, Cred, Data, Vfs};

/// 명령 한 줄의 결과.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Output {
    pub text: String,
    /// 화면을 지워야 한다(`clear`).
    pub clear: bool,
    /// 줄 안의 명령 중 하나라도 실패했거나 해석하지 못했다.
    pub failed: bool,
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
    /// 이번 줄에서 성공한 명령 (이름, 인자를 소문자로 이은 글).
    ran: Vec<(String, String)>,
    /// `ran` 가운데 채점할 파이프라인이 시작하는 곳.
    ran_from: usize,
    goals: Vec<(Check, bool)>,
    hints: Vec<String>,
    hints_shown: usize,
    pub(crate) http: Vec<crate::http::RouteDef>,
    pub(crate) sqlite: Option<crate::sqlite::SqliteDef>,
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
        Ok(Self {
            fs,
            acc,
            uid,
            home,
            cwd,
            prev: None,
            limits,
            history: Vec::new(),
            ran: Vec::new(),
            ran_from: 0,
            goals: def.goals.iter().map(|g| (g.check.clone(), false)).collect(),
            hints: def.hints.clone(),
            hints_shown: 0,
            http: def.http.clone(),
            sqlite: def.sqlite.clone(),
        })
    }

    /// `rookie@hoodlab:~/Downloads$ ` 꼴 프롬프트.
    pub fn prompt(&self) -> String {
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

    /// 마지막 줄에서 성공한 명령 이름.
    pub fn ran(&self) -> impl Iterator<Item = &str> {
        self.ran.iter().map(|(name, _)| name.as_str())
    }

    /// 명령 한 줄을 실행한다. 어떤 입력이든 패닉하지 않고 안내 문장을 돌려준다.
    pub fn run(&mut self, line: &str) -> Output {
        let msg = |t: String| Output {
            text: t,
            clear: false,
            failed: true,
        };
        if line.len() > self.limits.max_line {
            return msg(format!(
                "명령이 너무 길어요(최대 {}바이트).\n",
                self.limits.max_line
            ));
        }
        if line.chars().any(|c| c.is_control() && c != '\t') {
            return msg("입력할 수 없는 제어 문자가 들어 있어요.\n".into());
        }
        let line = line.trim();
        if line.is_empty() {
            return Output::default();
        }
        if self.history.len() >= self.limits.max_history {
            self.history.remove(0);
        }
        self.history.push(line.to_string());

        self.ran.clear();
        self.ran_from = 0;
        let (mut out, mut cut) = self.exec_line(line);
        cut |= out.text.len() > self.limits.max_output;
        truncate(&mut out.text, self.limits.max_output);
        if cut {
            out.text
                .push_str("\n… 출력이 너무 길어서 여기까지만 보여 드려요.\n");
        }
        self.update_goals();
        out
    }

    /// 결과와 "출력이 한도를 넘어 잘렸는가".
    fn exec_line(&mut self, line: &str) -> (Output, bool) {
        let home = vfs::display(&self.home);
        let pipelines = match parse::parse(line, &home) {
            Ok(p) => p,
            Err(m) => {
                return (
                    Output {
                        text: format!("{m}\n"),
                        clear: false,
                        failed: true,
                    },
                    false,
                );
            }
        };
        if pipelines
            .iter()
            .any(|p| p.stages.len() > self.limits.max_stages)
        {
            let text = format!(
                "파이프(|)는 {}개까지만 이을 수 있어요.\n",
                self.limits.max_stages
            );
            let out = Output {
                text,
                clear: false,
                failed: true,
            };
            return (out, false);
        }
        let (mut all, mut cut, mut ok) = (Output::default(), false, true);
        for p in &pipelines {
            if p.and && !ok {
                continue;
            }
            self.ran_from = self.ran.len();
            let (out, succeeded, over) = self.pipeline(&p.stages);
            ok = succeeded;
            if out.clear {
                all.text.clear();
                all.clear = true;
            }
            all.text.push_str(&out.text);
            all.failed |= out.failed;
            cut |= over || all.text.len() > self.limits.max_output;
            truncate(&mut all.text, self.limits.max_output);
            // 한 줄씩 친 것과 같게, 명령마다 채점한다.
            self.update_goals();
        }
        (all, cut)
    }

    /// (출력, 마지막 단계가 성공했는가, 잘렸는가)
    fn pipeline(&mut self, stages: &[Stage]) -> (Output, bool, bool) {
        let (mut errs, mut clear, mut cut, mut data) =
            (String::new(), false, false, None::<String>);
        let (mut failed, mut ok) = (false, true);
        for stage in stages {
            let words = match self.expand(stage) {
                Ok(w) => w,
                Err(e) => {
                    errs.push_str(&e);
                    (failed, ok) = (true, false);
                    data = Some(String::new());
                    continue;
                }
            };
            let (name, args) = words.split_first().expect("빈 단계는 파서가 거절한다");
            // 키보드로 내용을 받는 `cat > f`는 없다. 파일을 비우지 않고 방법을 알려 준다.
            if let Some(rd) = &stage.redirect
                && name == "cat"
                && args.is_empty()
                && data.is_none()
            {
                let op = if rd.append { ">>" } else { ">" };
                errs.push_str(&format!(
                    "cat: 키보드로 내용을 입력받는 기능은 없어요.\n  → 대신 이렇게 쓰세요: echo 글 {op} {}\n",
                    rd.target
                ));
                (failed, ok) = (true, false);
                data = Some(String::new());
                continue;
            }
            let r = self.exec(name, args, data.as_deref());
            errs.push_str(&r.err);
            clear |= r.clear;
            ok = r.code == 0;
            failed |= !ok;
            if ok {
                let args = args.join(" ").to_lowercase();
                self.ran.push((name.clone(), args));
            }
            let mut out = r.out;
            // 단계 사이에 흐르는 데이터도 한도를 넘지 않게 자른다.
            cut |= out.len() > self.limits.max_output;
            truncate(&mut out, self.limits.max_output);
            if let Some(rd) = &stage.redirect {
                if let Err(e) = self.redirect(rd, &out) {
                    errs.push_str(&e);
                    (failed, ok) = (true, false);
                }
                out.clear();
            }
            data = Some(out);
        }
        let text = errs + &data.unwrap_or_default();
        (
            Output {
                text,
                clear,
                failed,
            },
            ok,
            cut,
        )
    }

    fn redirect(&mut self, rd: &Redirect, text: &str) -> Result<(), String> {
        let (cred, gid) = (self.acc.cred(self.uid), self.acc.primary_gid(self.uid));
        vfs::normalize(&self.cwd, &rd.target, self.limits.max_depth)
            .and_then(|p| self.fs.write(&p, text, rd.append, &cred, gid))
            .map_err(|e| write_errline("bash", &rd.target, &rd.target, &e))
    }

    fn update_goals(&mut self) {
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
            self.fs.get(&p, &root).ok()
        };
        match check {
            Check::Cwd { path } => {
                vfs::normalize(&[], path, self.limits.max_depth).is_ok_and(|p| p == self.cwd)
            }
            Check::DirExists { path } => node(path).is_some_and(|n| n.is_dir()),
            Check::FileExists { path } => node(path).is_some_and(|n| !n.is_dir()),
            Check::Missing { path } => node(path).is_none(),
            Check::Mode { path, mode } => {
                node(path).is_some_and(|n| Some(n.mode) == parse_mode(mode))
            }
            Check::FileText { path, equals } => node(path).is_some_and(
                |n| matches!(&n.data, Data::File(t) if body_of(t).trim() == equals.trim()),
            ),
            Check::Ran { command, arg } => self.ran[self.ran_from..].iter().any(|(name, args)| {
                command.as_ref().is_none_or(|c| c == name)
                    && arg
                        .as_ref()
                        .is_none_or(|a| args.contains(&a.to_lowercase()))
            }),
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

/// 글자 경계에 맞춰 `max` 바이트 이하로 자른다.
fn truncate(s: &mut String, max: usize) {
    if s.len() > max {
        let mut end = max;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
    }
}
