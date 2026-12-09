//! 실습 정의 하나가 만드는 세션: 터미널 실습 또는 가짜 웹 로그인 실습.
use crate::{Limits, Session, WebSession, def::LabDef, def::LabError};

pub enum LabSession {
    Shell(Box<Session>),
    Web(Box<WebSession>),
}

impl LabSession {
    /// 정의를 검증하고 처음 상태의 세션을 만든다.
    pub fn new(def: &LabDef, limits: Limits) -> Result<Self, LabError> {
        if def.web.is_some() {
            WebSession::new(def).map(|s| Self::Web(Box::new(s)))
        } else {
            Session::new(def, limits).map(|s| Self::Shell(Box::new(s)))
        }
    }

    /// 터미널 프롬프트. 웹 실습은 빈 글이다.
    pub fn prompt(&self) -> String {
        match self {
            Self::Shell(s) => s.prompt(),
            Self::Web(_) => String::new(),
        }
    }

    pub fn goals(&self) -> Vec<bool> {
        match self {
            Self::Shell(s) => s.goals(),
            Self::Web(s) => s.goals(),
        }
    }

    pub fn is_complete(&self) -> bool {
        match self {
            Self::Shell(s) => s.is_complete(),
            Self::Web(s) => s.is_complete(),
        }
    }

    pub fn next_hint(&mut self) -> Option<&str> {
        match self {
            Self::Shell(s) => s.next_hint(),
            Self::Web(s) => s.next_hint(),
        }
    }

    pub fn hints_shown(&self) -> usize {
        match self {
            Self::Shell(s) => s.hints_shown(),
            Self::Web(s) => s.hints_shown(),
        }
    }

    pub fn hints_total(&self) -> usize {
        match self {
            Self::Shell(s) => s.hints_total(),
            Self::Web(s) => s.hints_total(),
        }
    }
}
