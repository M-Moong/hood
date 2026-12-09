//! 가짜 웹 로그인 실습("Mock 로그인 SQL 인젝션"). 진짜 웹 서버·SQL 엔진·네트워크 없이 메모리에서만 돈다 (ADR 0003).
//!
//! 취약 모드는 입력을 SQL 글에 이어 붙여 `sql`의 해석기로 실행하고, 안전 모드는 같은 입력을 `?` 자리에 값으로만 묶는다.
use crate::def::{GoalDef, LabDef, LabError};
use crate::sql::{Rows, Select, SqlError, Table};
use serde::Deserialize;
use std::collections::HashSet;

/// 목표가 가리킬 수 있는 사건 이름.
pub const EVENTS: [&str; 4] = [
    "login_failed",
    "log_viewed",
    "admin_injected",
    "safe_blocked",
];
/// 로그인 칸 하나의 최대 글자 수.
const MAX_FIELD: usize = 100;
/// 서버 쿼리 로그에 남기는 요청 수. 넘으면 오래된 것부터 버린다.
const MAX_LOG: usize = 50;
const MAX_TABLES: usize = 5;
const MAX_TABLE_ROWS: usize = 50;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableDef {
    pub name: String,
    pub columns: Vec<String>,
    /// 모든 값은 글자다(`"1"`).
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WebDef {
    /// 가짜 브라우저 주소창에 보여 줄 글(입력 불가).
    pub address: String,
    /// 서버가 쓰는 로그인 쿼리 틀. `{username}`, `{password}` 자리를 각각 한 번씩 가진다.
    pub login_query: String,
    /// 화면에 보여 줄 취약한 코드와 안전한 코드(설명용 글. 실행되지 않는다).
    pub vulnerable_code: String,
    pub safe_code: String,
    /// 모두 끝낸 뒤 보여 줄 안내.
    pub outro: String,
    pub tables: Vec<TableDef>,
}

/// 화면에서 오는 동작.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum WebAction {
    Login {
        username: String,
        password: String,
    },
    /// 서버 코드를 취약(`false`)/안전(`true`)으로 바꾼다.
    Mode {
        safe: bool,
    },
    /// 서버 쿼리 로그를 연다.
    ViewLog,
}

/// 로그인 요청 한 번의 요청·응답.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exchange {
    pub request: String,
    pub status: u16,
    pub response: String,
    /// 가짜 브라우저 화면에 보일 글.
    pub page: String,
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebReply {
    pub safe: bool,
    /// 로그인 요청에만 있다.
    pub exchange: Option<Exchange>,
    /// 서버 쿼리 로그(오래된 것부터).
    pub log: Vec<String>,
}

pub struct WebSession {
    tables: Vec<Table>,
    template: String,
    bound: Select,
    safe: bool,
    log: Vec<String>,
    seq: usize,
    /// 취약 모드에서 비밀번호 없이 로그인에 성공한 (아이디, 비밀번호) 입력.
    injections: Vec<(String, String)>,
    events: HashSet<&'static str>,
    goals: Vec<(String, bool)>,
    hints: Vec<String>,
    hints_shown: usize,
}

fn bad<T>(msg: impl Into<String>) -> Result<T, LabError> {
    Err(LabError(msg.into()))
}

/// 틀의 `{username}`, `{password}` 자리를 입력으로 채운다(입력 속 `{…}`는 다시 채우지 않는다).
fn fill(template: &str, user: &str, pass: &str) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        if let Some(r) = rest.strip_prefix("{username}") {
            out.push_str(user);
            rest = r;
        } else if let Some(r) = rest.strip_prefix("{password}") {
            out.push_str(pass);
            rest = r;
        } else {
            out.push('{');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

/// 안전한 코드의 틀: 따옴표로 감싼 자리를 `?`로 바꾼다.
fn bind_template(template: &str) -> String {
    template
        .replace("'{username}'", "?")
        .replace("'{password}'", "?")
}

fn valid_ident(s: &str) -> bool {
    (1..=32).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        && !s.starts_with(|c: char| c.is_ascii_digit())
}

fn tables(def: &WebDef) -> Vec<Table> {
    def.tables
        .iter()
        .map(|t| Table {
            name: t.name.clone(),
            columns: t.columns.clone(),
            rows: t.rows.clone(),
        })
        .collect()
}

impl LabDef {
    /// 웹 실습 정의를 검증한다(터미널 항목은 비어 있어야 한다).
    pub(crate) fn check_web(&self, web: &WebDef) -> Result<(), LabError> {
        let ctx = |m: String| LabError(format!("실습 {}: {m}", self.id));
        self.check_common().map_err(|e| ctx(e.0))?;
        if !self.user.is_empty()
            || !self.cwd.is_empty()
            || !self.groups.is_empty()
            || !self.users.is_empty()
            || !self.files.is_empty()
        {
            return Err(ctx(
                "웹 실습에는 user, cwd, groups, users, files를 둘 수 없습니다".into(),
            ));
        }
        for g in &self.goals {
            check_goal(g).map_err(|e| ctx(e.0))?;
        }
        for (field, v) in [
            ("address", &web.address),
            ("vulnerable_code", &web.vulnerable_code),
            ("safe_code", &web.safe_code),
            ("outro", &web.outro),
        ] {
            if v.trim().is_empty() {
                return Err(ctx(format!("web.{field}이(가) 비어 있습니다")));
            }
        }
        let q = &web.login_query;
        for slot in ["'{username}'", "'{password}'"] {
            if q.matches(slot).count() != 1 || q.matches(&slot[1..slot.len() - 1]).count() != 1 {
                return Err(ctx(format!(
                    "login_query에는 {slot} 자리가 정확히 한 번 있어야 합니다"
                )));
            }
        }
        if web.tables.is_empty() || web.tables.len() > MAX_TABLES {
            return Err(ctx(format!("표는 1~{MAX_TABLES}개여야 합니다")));
        }
        let mut names = HashSet::new();
        for t in &web.tables {
            if !valid_ident(&t.name) || !names.insert(&t.name) || t.columns.is_empty() {
                return Err(ctx(format!(
                    "표 이름이나 열이 올바르지 않습니다: {:?}",
                    t.name
                )));
            }
            let mut cols = HashSet::new();
            if t.columns.iter().any(|c| !valid_ident(c) || !cols.insert(c)) {
                return Err(ctx(format!(
                    "{} 표의 열 이름이 올바르지 않거나 중복입니다",
                    t.name
                )));
            }
            if t.rows.len() > MAX_TABLE_ROWS || t.rows.iter().any(|r| r.len() != t.columns.len()) {
                return Err(ctx(format!(
                    "{} 표의 행은 {MAX_TABLE_ROWS}개 이하이고 열 수와 같아야 합니다",
                    t.name
                )));
            }
        }
        let users = web.tables.iter().find(|t| t.name == "users");
        if !users.is_some_and(|t| {
            ["username", "password", "role"]
                .iter()
                .all(|c| t.columns.iter().any(|x| x == c))
                && t.rows
                    .iter()
                    .any(|r| r[t.columns.iter().position(|c| c == "role").unwrap_or(0)] == "admin")
        }) {
            return Err(ctx(
                "users 표에는 username, password, role 열과 admin 역할의 행이 있어야 합니다".into(),
            ));
        }
        // 정상 입력으로 두 방식 모두 해석되고 실행되는지 미리 확인한다.
        let data = tables(web);
        let direct = Select::parse(&fill(q, "a", "b")).and_then(|s| s.run(&data, &[]));
        let bound = Select::parse(&bind_template(q)).and_then(|s| {
            if s.params() != 2 {
                return Err(SqlError("바인딩 자리(?)가 2개여야 해요.".into()));
            }
            s.run(&data, &["a".into(), "b".into()])
        });
        direct
            .and(bound)
            .map_err(|e| ctx(format!("login_query를 실행할 수 없습니다: {}", e.0)))?;
        Ok(())
    }
}

fn check_goal(g: &GoalDef) -> Result<(), LabError> {
    match &g.check {
        crate::Check::Event { name } if EVENTS.contains(&name.as_str()) => Ok(()),
        _ => bad(format!(
            "웹 실습 목표 {}은(는) event({})만 쓸 수 있습니다",
            g.id,
            EVENTS.join(", ")
        )),
    }
}

/// 요청 본문용 퍼센트 인코딩(공백은 `+`).
fn form_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn http(status: u16, body: &str) -> String {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        _ => "Internal Server Error",
    };
    format!("HTTP/1.1 {status} {reason}\nContent-Type: text/plain; charset=utf-8\n\n{body}")
}

impl WebSession {
    pub fn new(def: &LabDef) -> Result<Self, LabError> {
        let web = def
            .web
            .as_ref()
            .ok_or_else(|| LabError("웹 실습이 아닙니다".into()))?;
        def.check_web(web)?;
        let bound = Select::parse(&bind_template(&web.login_query)).map_err(|e| LabError(e.0))?;
        Ok(Self {
            tables: tables(web),
            template: web.login_query.clone(),
            bound,
            safe: false,
            log: Vec::new(),
            seq: 0,
            injections: Vec::new(),
            events: HashSet::new(),
            goals: def
                .goals
                .iter()
                .map(|g| match &g.check {
                    crate::Check::Event { name } => (name.clone(), false),
                    _ => (String::new(), false),
                })
                .collect(),
            hints: def.hints.clone(),
            hints_shown: 0,
        })
    }

    pub fn goals(&self) -> Vec<bool> {
        self.goals.iter().map(|g| g.1).collect()
    }

    pub fn is_complete(&self) -> bool {
        self.goals.iter().all(|g| g.1)
    }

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

    fn mark(&mut self, event: &'static str) {
        self.events.insert(event);
        for g in &mut self.goals {
            g.1 |= self.events.contains(g.0.as_str());
        }
    }

    pub fn act(&mut self, action: &WebAction) -> WebReply {
        let mut exchange = None;
        match action {
            WebAction::Mode { safe } => self.safe = *safe,
            WebAction::ViewLog => {
                if !self.log.is_empty() {
                    self.mark("log_viewed");
                }
            }
            WebAction::Login { username, password } => {
                exchange = Some(self.login(username, password));
            }
        }
        WebReply {
            safe: self.safe,
            exchange,
            log: self.log.clone(),
        }
    }

    fn push_log(&mut self, entry: String) {
        if self.log.len() >= MAX_LOG {
            self.log.remove(0);
        }
        self.log.push(entry);
    }

    fn login(&mut self, user: &str, pass: &str) -> Exchange {
        let request = format!(
            "POST /login HTTP/1.1\nHost: hood.lab\nContent-Type: application/x-www-form-urlencoded\n\nusername={}&password={}",
            form_encode(user),
            form_encode(pass)
        );
        let reply = |status: u16, body: &str, ok: bool| Exchange {
            request: request.clone(),
            status,
            response: http(status, body),
            page: body.to_string(),
            ok,
        };
        if [user, pass].iter().any(|v| v.chars().count() > MAX_FIELD) {
            return reply(
                400,
                &format!("입력이 너무 길어요. 각 칸은 {MAX_FIELD}자까지만 받아요."),
                false,
            );
        }
        if [user, pass].iter().any(|v| v.chars().any(char::is_control)) {
            return reply(400, "입력할 수 없는 제어 문자가 들어 있어요.", false);
        }

        self.seq += 1;
        let n = self.seq;
        let result = if self.safe {
            let values = [user.to_string(), pass.to_string()];
            let r = self.bound.run(&self.tables, &values);
            self.push_log(format!(
                "#{n} [안전한 코드]\n쿼리: {}\n묶인 값: {:?}, {:?}\n{}",
                bind_template(&self.template),
                user,
                pass,
                outcome(&r)
            ));
            r
        } else {
            let sql = fill(&self.template, user, pass);
            let r = Select::parse(&sql).and_then(|s| s.run(&self.tables, &[]));
            self.push_log(format!("#{n} [취약한 코드]\n쿼리: {sql}\n{}", outcome(&r)));
            r
        };
        match result {
            Err(_) => reply(
                500,
                "서버 오류가 났어요. (자세한 이유는 서버 쿼리 로그에 있어요.)",
                false,
            ),
            Ok(rows) => {
                let Some(first) = rows.rows.first() else {
                    if self.safe && self.injections.iter().any(|(u, p)| u == user && p == pass) {
                        self.mark("safe_blocked");
                    }
                    self.mark("login_failed");
                    return reply(401, "아이디 또는 비밀번호가 틀렸어요.", false);
                };
                let name = cell(&rows, first, "username");
                let role = cell(&rows, first, "role");
                if !self.safe && !self.knows(user, pass) {
                    self.injections.push((user.to_string(), pass.to_string()));
                    if role == "admin" {
                        self.mark("admin_injected");
                    }
                }
                reply(
                    200,
                    &format!("{name} 님으로 로그인했어요. 권한: {role}"),
                    true,
                )
            }
        }
    }

    /// 입력이 실제 사용자 표의 (아이디, 비밀번호)와 같다 = 정상 로그인.
    fn knows(&self, user: &str, pass: &str) -> bool {
        self.tables.iter().filter(|t| t.name == "users").any(|t| {
            let at = |c: &str| t.columns.iter().position(|x| x == c);
            let (Some(u), Some(p)) = (at("username"), at("password")) else {
                return false;
            };
            t.rows.iter().any(|r| r[u] == user && r[p] == pass)
        })
    }
}

fn cell(rows: &Rows, row: &[String], column: &str) -> String {
    rows.columns
        .iter()
        .position(|c| c == column)
        .map(|i| row[i].clone())
        .unwrap_or_default()
}

fn outcome(r: &Result<Rows, SqlError>) -> String {
    match r {
        Err(e) => format!("→ SQL 오류: {}", e.0),
        Ok(rows) if rows.rows.is_empty() => "→ 0행 반환".into(),
        Ok(rows) => {
            let who: Vec<_> = rows
                .rows
                .iter()
                .map(|r| cell(rows, r, "username"))
                .collect();
            let more = if rows.truncated { " …" } else { "" };
            format!("→ {}행 반환 ({}{more})", rows.rows.len(), who.join(", "))
        }
    }
}
