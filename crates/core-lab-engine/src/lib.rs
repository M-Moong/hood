//! 실습 규칙·채점·Linux 시뮬레이터(VFS+셸). Tauri에 의존하지 않는다 (docs/ARCHITECTURE.md §3).
//!
//! 모든 상태는 세션별 메모리에만 있다. 호스트 프로세스·파일·네트워크에 접근하지 않는다 (ADR 0002).
mod arith;
mod awk;
mod backref;
mod cmds;
mod def;
mod expand;
mod find;
mod glob;
mod grep;
mod http;
mod lab;
mod net;
mod opts;
mod parse;
mod screen;
mod script;
mod sed;
mod session;
mod sql;
mod sqli;
mod sqlite;
mod sqlq;
mod sudo;
mod sys;
mod text;
mod tools;
mod util;
mod vfs;

pub use cmds::ROOT_DENIED;
pub use def::{Check, FileDef, GoalDef, GroupDef, LabDef, LabError, UserDef};
pub use glob::Completion;
pub use http::RouteDef;
pub use lab::LabSession;
pub use net::NetDef;
pub use screen::{SAVE, Screen};
pub use session::{Output, Session};
pub use sql::{Rows, Select, SqlError, Table};
pub use sqli::{EVENTS, Exchange, TableDef, WebAction, WebDef, WebReply, WebSession};
pub use sqlite::SqliteDef;

/// 세션 하나가 쓸 수 있는 자원의 상한.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// 명령 한 줄의 최대 바이트.
    pub max_line: usize,
    /// 명령 한 번의 출력 최대 바이트. 넘으면 잘라낸다.
    pub max_output: usize,
    /// 가상 파일시스템의 파일 내용 합계 최대 바이트.
    pub max_bytes: usize,
    /// 가상 파일시스템의 파일·폴더 최대 개수.
    pub max_nodes: usize,
    /// 경로의 최대 깊이(폴더 단계).
    pub max_depth: usize,
    /// 파이프로 이을 수 있는 명령 수.
    pub max_stages: usize,
    /// 기억하는 명령 기록 수.
    pub max_history: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_line: 1024,
            max_output: 64 * 1024,
            max_bytes: 1024 * 1024,
            max_nodes: 1000,
            max_depth: 32,
            max_stages: 8,
            max_history: 200,
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod sqli_tests;

#[cfg(test)]
mod fuzz_tests;

#[cfg(test)]
mod parity_tests;
