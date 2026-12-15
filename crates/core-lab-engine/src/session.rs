//! 실습 세션: 가상 파일시스템·현재 사용자·기록·목표 상태. 세션끼리는 아무것도 공유하지 않는다.
use crate::Limits;
use crate::cmds::write_errline;
use crate::def::{Accounts, Check, LabDef, LabError, parse_mode};
use crate::parse::{self, Redirect};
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
    goals: Vec<(Check, bool)>,
    hints: Vec<String>,
    hints_shown: usize,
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
            goals: def.goals.iter().map(|g| (g.check.clone(), false)).collect(),
            hints: def.hints.clone(),
            hints_shown: 0,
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
        let stages = match parse::parse(line, &home) {
            Ok(s) => s,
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
        if stages.len() > self.limits.max_stages {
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
        let (mut errs, mut clear, mut cut, mut data) =
            (String::new(), false, false, None::<String>);
        let mut failed = false;
        for stage in &stages {
            let (name, args) = stage
                .words
                .split_first()
                .expect("빈 단계는 파서가 거절한다");
            let r = self.exec(name, args, data.as_deref());
            errs.push_str(&r.err);
            clear |= r.clear;
            failed |= r.code != 0;
            if r.code == 0 {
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
                    failed = true;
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
            Check::FileText { path, equals } => node(path)
                .is_some_and(|n| matches!(&n.data, Data::File(t) if t.trim() == equals.trim())),
            Check::Ran { command, arg } => self.ran.iter().any(|(name, args)| {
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
