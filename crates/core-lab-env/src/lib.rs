//! 실습 환경 생명주기·격리·리소스 한도. Tauri에 의존하지 않는다 (docs/ARCHITECTURE.md §3, §5).
//!
//! 상태 전이: `start`(Ready) → `input`(Running) → `reset`(재생성 후 Ready) → `stop`(Destroyed).
//! 환경은 메모리에만 있고, 정리할 호스트 파일·프로세스가 없다. 앱이 끝나면 함께 사라진다.
pub use core_lab_engine::{Completion, Exchange, WebAction, WebReply};
use core_lab_engine::{LabDef, LabError, LabSession, Limits, Session};
pub use core_lab_engine::{SAVE, Screen};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum EnvError {
    #[error("알 수 없는 실습입니다")]
    UnknownLab,
    #[error("세션이 없거나 만료되었습니다")]
    UnknownSession,
    #[error("잘못된 입력: {0}")]
    InvalidInput(&'static str),
    #[error("{0}")]
    Engine(#[from] LabError),
}

impl EnvError {
    /// IPC 오류 코드.
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownLab => "unknown_lab",
            Self::UnknownSession => "unknown_session",
            Self::InvalidInput(_) => "invalid_input",
            Self::Engine(_) => "lab_failed",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EnvConfig {
    /// 동시에 둘 수 있는 세션 수. 가득 차면 가장 오래 쓰지 않은 세션을 종료한다.
    pub max_sessions: usize,
    /// 이 시간 동안 쓰지 않은 세션은 만료된다.
    pub idle_timeout: Duration,
    pub limits: Limits,
}

impl Default for EnvConfig {
    fn default() -> Self {
        Self {
            max_sessions: 1,
            idle_timeout: Duration::from_secs(30 * 60),
            limits: Limits::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// 만들어졌고 아직 입력이 없다(초기화 직후 포함).
    Ready,
    Running,
}

/// 세션의 현재 모습(시작·초기화 응답).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub session: String,
    pub lab_id: String,
    pub prompt: String,
    pub goals: Vec<bool>,
    pub hints_total: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub lab_id: String,
    pub output: String,
    pub clear: bool,
    pub screens: Vec<Screen>,
    /// 실패한 명령이 있었다.
    pub failed: bool,
    pub prompt: String,
    pub goals: Vec<bool>,
    /// 모든 목표를 달성했다.
    pub completed: bool,
    /// 이번 입력으로 처음 완료했다(세션당 한 번).
    pub newly_completed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebOutcome {
    pub lab_id: String,
    pub reply: WebReply,
    pub goals: Vec<bool>,
    pub completed: bool,
    pub newly_completed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hint {
    pub text: Option<String>,
    pub shown: usize,
    pub total: usize,
}

struct Entry {
    lab: usize,
    session: LabSession,
    state: State,
    last_used: Instant,
    completion_reported: bool,
}

pub struct LabEnv {
    labs: Vec<LabDef>,
    cfg: EnvConfig,
    sessions: HashMap<String, Entry>,
    next_id: u64,
}

/// 새 세션. 터미널 화면이 붙으므로 `ls` 목록을 칸으로 배치할 수 있게 표시한다.
fn terminal(lab: &LabDef, limits: Limits) -> Result<LabSession, LabError> {
    let mut session = LabSession::new(lab, limits)?;
    if let LabSession::Shell(shell) = &mut session {
        shell.mark_listings();
    }
    Ok(session)
}

/// 세션 id는 우리가 만든 `s<숫자>` 꼴만 받는다.
fn valid_session_id(id: &str) -> bool {
    (2..=21).contains(&id.len())
        && id.starts_with('s')
        && id[1..].bytes().all(|b| b.is_ascii_digit())
}

impl LabEnv {
    pub fn new(labs: Vec<LabDef>, cfg: EnvConfig) -> Self {
        Self {
            labs,
            cfg,
            sessions: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn labs(&self) -> &[LabDef] {
        &self.labs
    }

    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }

    pub fn state(&self, session: &str) -> Option<State> {
        self.sessions.get(session).map(|e| e.state)
    }

    fn sweep(&mut self) {
        let idle = self.cfg.idle_timeout;
        self.sessions.retain(|_, e| e.last_used.elapsed() <= idle);
    }

    fn entry(&mut self, id: &str) -> Result<&mut Entry, EnvError> {
        if !valid_session_id(id) {
            return Err(EnvError::InvalidInput("세션 id 형식이 올바르지 않습니다"));
        }
        self.sweep();
        self.sessions.get_mut(id).ok_or(EnvError::UnknownSession)
    }

    fn view(&self, session: &str, e: &Entry) -> View {
        View {
            session: session.to_string(),
            lab_id: self.labs[e.lab].id.clone(),
            prompt: e.session.prompt(),
            goals: e.session.goals(),
            hints_total: e.session.hints_total(),
        }
    }

    /// 새 환경을 만든다. 자리가 없으면 가장 오래 쓰지 않은 세션을 먼저 종료한다.
    pub fn start(&mut self, lab_id: &str) -> Result<View, EnvError> {
        if lab_id.len() > 64 {
            return Err(EnvError::InvalidInput("실습 id가 너무 깁니다"));
        }
        let lab = self
            .labs
            .iter()
            .position(|l| l.id == lab_id)
            .ok_or(EnvError::UnknownLab)?;
        let session = terminal(&self.labs[lab], self.cfg.limits)?;
        self.sweep();
        while self.sessions.len() >= self.cfg.max_sessions.max(1) {
            let oldest = self
                .sessions
                .iter()
                .min_by_key(|(_, e)| e.last_used)
                .map(|(id, _)| id.clone());
            match oldest {
                Some(id) => self.sessions.remove(&id),
                None => break,
            };
        }
        let id = format!("s{}", self.next_id);
        self.next_id += 1;
        let entry = Entry {
            lab,
            session,
            state: State::Ready,
            last_used: Instant::now(),
            completion_reported: false,
        };
        let view = self.view(&id, &entry);
        self.sessions.insert(id, entry);
        Ok(view)
    }

    /// 명령 한 줄을 실행한다.
    pub fn input(&mut self, session: &str, line: &str) -> Result<Reply, EnvError> {
        // nano의 저장 요청은 파일 내용을 담는다. 크기는 가상 디스크 한도로 막는다.
        let max = if line.starts_with(SAVE) {
            self.cfg.limits.max_bytes
        } else {
            self.cfg.limits.max_line
        };
        if line.len() > max {
            return Err(EnvError::InvalidInput("명령이 너무 깁니다"));
        }
        let e = self.entry(session)?;
        let LabSession::Shell(shell) = &mut e.session else {
            return Err(EnvError::InvalidInput("터미널 실습이 아닙니다"));
        };
        e.state = State::Running;
        e.last_used = Instant::now();
        let out = shell.run(line);
        let completed = e.session.is_complete();
        let newly_completed = completed && !e.completion_reported;
        e.completion_reported |= completed;
        let (prompt, goals) = (e.session.prompt(), e.session.goals());
        let lab = e.lab;
        let lab_id = self.labs[lab].id.clone();
        Ok(Reply {
            lab_id,
            output: out.text,
            clear: out.clear,
            screens: out.screens,
            failed: out.failed,
            prompt,
            goals,
            completed,
            newly_completed,
        })
    }

    /// 가짜 웹 실습에서 동작 하나(로그인·코드 바꾸기·로그 열기)를 처리한다.
    pub fn web(&mut self, session: &str, action: &WebAction) -> Result<WebOutcome, EnvError> {
        if let WebAction::Login { username, password } = action {
            // 칸 길이는 실습 쪽에서 400 응답으로 다루지만, IPC로 과대한 글이 들어오지 않게 먼저 거른다.
            if username.len().max(password.len()) > self.cfg.limits.max_line {
                return Err(EnvError::InvalidInput("입력이 너무 깁니다"));
            }
        }
        let e = self.entry(session)?;
        let LabSession::Web(web) = &mut e.session else {
            return Err(EnvError::InvalidInput("웹 실습이 아닙니다"));
        };
        e.state = State::Running;
        e.last_used = Instant::now();
        let reply = web.act(action);
        let completed = web.is_complete();
        let goals = web.goals();
        let newly_completed = completed && !e.completion_reported;
        e.completion_reported |= completed;
        let lab = e.lab;
        let lab_id = self.labs[lab].id.clone();
        Ok(WebOutcome {
            lab_id,
            reply,
            goals,
            completed,
            newly_completed,
        })
    }

    /// 터미널 세션의 지금 상태(채점용).
    pub fn shell(&mut self, session: &str) -> Result<&Session, EnvError> {
        let e = self.entry(session)?;
        e.last_used = Instant::now();
        match &e.session {
            LabSession::Shell(shell) => Ok(shell),
            LabSession::Web(_) => Err(EnvError::InvalidInput("터미널 실습이 아닙니다")),
        }
    }

    pub fn hint(&mut self, session: &str) -> Result<Hint, EnvError> {
        let e = self.entry(session)?;
        e.last_used = Instant::now();
        let text = e.session.next_hint().map(str::to_string);
        Ok(Hint {
            text,
            shown: e.session.hints_shown(),
            total: e.session.hints_total(),
        })
    }

    /// 환경을 버리고 처음 상태로 다시 만든다(같은 세션 id).
    pub fn reset(&mut self, session: &str) -> Result<View, EnvError> {
        let limits = self.cfg.limits;
        let e = self.entry(session)?;
        let lab = e.lab;
        let fresh = terminal(&self.labs[lab], limits)?;
        let e = self.entry(session)?;
        *e = Entry {
            lab,
            session: fresh,
            state: State::Ready,
            last_used: Instant::now(),
            completion_reported: false,
        };
        let e = &self.sessions[session];
        Ok(self.view(session, e))
    }

    /// 세션을 종료한다. 이미 없어도 오류가 아니다.
    pub fn stop(&mut self, session: &str) -> Result<(), EnvError> {
        if !valid_session_id(session) {
            return Err(EnvError::InvalidInput("세션 id 형식이 올바르지 않습니다"));
        }
        self.sessions.remove(session);
        Ok(())
    }

    pub fn stop_all(&mut self) {
        self.sessions.clear();
    }
}

#[cfg(test)]
mod tests;
