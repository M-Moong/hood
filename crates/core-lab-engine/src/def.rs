//! 실습 정의(데이터). `content/labs/*.yaml`에서 읽는다. 콘텐츠도 비신뢰 입력이므로 모두 검증한다.
//! 정의에는 실행할 코드가 없고, 목표 확인은 아래 `Check`의 고정된 종류만 쓴다.
use crate::vfs::{self, Cred, Data, Vfs};
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("{0}")]
pub struct LabError(pub String);

fn bad<T>(msg: impl Into<String>) -> Result<T, LabError> {
    Err(LabError(msg.into()))
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupDef {
    pub name: String,
    pub gid: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserDef {
    pub name: String,
    pub uid: u32,
    /// 기본 그룹 gid.
    pub gid: u32,
    /// 보조 그룹 이름.
    #[serde(default)]
    pub groups: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileDef {
    pub path: String,
    #[serde(default)]
    pub dir: bool,
    #[serde(default)]
    pub content: String,
    /// 8진수 문자열(예: "640"). 기본값은 파일 644, 폴더 755.
    pub mode: Option<String>,
    /// 기본값은 실습 사용자.
    pub owner: Option<String>,
    /// 기본값은 소유자의 기본 그룹.
    pub group: Option<String>,
}

/// 목표 달성 조건. 한 번 달성하면 이후 상태가 바뀌어도 달성으로 둔다.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Check {
    /// 현재 폴더가 `path`.
    Cwd {
        path: String,
    },
    DirExists {
        path: String,
    },
    FileExists {
        path: String,
    },
    /// `path`가 없다.
    Missing {
        path: String,
    },
    /// 권한이 `mode`(8진수 문자열).
    Mode {
        path: String,
        mode: String,
    },
    /// 파일 내용(앞뒤 공백, 줄 안의 빈칸 폭 제외)이 `equals`.
    FileText {
        path: String,
        equals: String,
    },
    /// `FileText`처럼 줄마다 같아야 하되, `at_least`에 적은 이름의 `이름==버전` 줄은 더 높은 버전도 된다.
    Versions {
        path: String,
        equals: String,
        at_least: Vec<String>,
    },
    /// 성공한 명령 중에 이름이 `command`이고 인자에 `arg`(대소문자 무시)가 들어 있는 것이 있다.
    /// `with`는 같은 명령 줄에 있어야 하는 낱말들이다. 묶음마다 그중 하나가 낱말 그대로(부분 일치 아님) 있으면 된다.
    Ran {
        command: Option<String>,
        arg: Option<String>,
        #[serde(default)]
        with: Vec<Vec<String>>,
    },
    /// 모두 만족.
    All {
        checks: Vec<Check>,
    },
    /// 웹 실습에서 일어난 사건(`sqli::EVENTS`). 웹 실습의 목표는 이것만 쓴다.
    Event {
        name: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalDef {
    pub id: String,
    pub text: String,
    pub check: Check,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabDef {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub order: u32,
    pub minutes: u32,
    /// 시작 안내(마크다운).
    pub intro: String,
    /// 실습 사용자 이름. (터미널 실습)
    #[serde(default)]
    pub user: String,
    /// 시작 폴더. (터미널 실습)
    #[serde(default)]
    pub cwd: String,
    #[serde(default)]
    pub groups: Vec<GroupDef>,
    #[serde(default)]
    pub users: Vec<UserDef>,
    #[serde(default)]
    pub files: Vec<FileDef>,
    pub goals: Vec<GoalDef>,
    pub hints: Vec<String>,
    /// 있으면 터미널이 아니라 가짜 웹 로그인 실습이다(위 터미널 항목은 비워 둔다).
    #[serde(default)]
    pub web: Option<crate::sqli::WebDef>,
    /// 흉내 낸 웹 서버의 응답표. 있으면 터미널에서 `curl`을 쓸 수 있다.
    #[serde(default)]
    pub http: Vec<crate::http::RouteDef>,
    /// 있으면 터미널에서 `sqlite3`를 쓸 수 있다.
    #[serde(default)]
    pub sqlite: Option<crate::sqlite::SqliteDef>,
    /// 흉내 낸 내부망. 있으면 터미널에서 `ip`, `ping`, `getent`, `nc`, `ss`, `nmap`을 쓸 수 있고, /etc/hosts도 여기서 만든다.
    #[serde(default)]
    pub net: Option<crate::net::NetDef>,
}

pub(crate) fn parse_mode(s: &str) -> Option<u16> {
    (s.len() == 3 || s.len() == 4)
        .then(|| u16::from_str_radix(s, 8).ok())
        .flatten()
        .filter(|m| *m <= 0o777)
}

fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn abs(path: &str) -> Result<(), LabError> {
    if path.starts_with('/') {
        Ok(())
    } else {
        bad(format!("절대 경로여야 합니다: {path:?}"))
    }
}

impl Check {
    fn validate(&self) -> Result<(), LabError> {
        match self {
            Self::Cwd { path }
            | Self::DirExists { path }
            | Self::FileExists { path }
            | Self::Missing { path }
            | Self::FileText { path, .. }
            | Self::Versions { path, .. } => abs(path),
            Self::Mode { path, mode } => {
                abs(path)?;
                parse_mode(mode)
                    .map(|_| ())
                    .ok_or_else(|| LabError(format!("mode는 8진수 3~4자리여야 합니다: {mode:?}")))
            }
            Self::Ran { command, arg, with } => {
                if command.is_none() && arg.is_none() {
                    bad("ran에는 command나 arg가 필요합니다")
                } else if with.iter().any(Vec::is_empty) {
                    bad("ran의 with 묶음이 비어 있습니다")
                } else {
                    Ok(())
                }
            }
            Self::All { checks } => {
                if checks.is_empty() {
                    return bad("all에 조건이 없습니다");
                }
                checks.iter().try_for_each(Check::validate)
            }
            Self::Event { .. } => bad("event는 웹 실습에서만 쓸 수 있습니다"),
        }
    }
}

/// 세션 시작 시 만들어지는 사용자·그룹 표.
#[derive(Debug, Clone)]
pub struct Accounts {
    pub users: Vec<(String, u32, u32, Vec<u32>)>,
    pub groups: Vec<(String, u32)>,
}

impl Accounts {
    pub fn user_name(&self, uid: u32) -> Option<&str> {
        self.users.iter().find(|u| u.1 == uid).map(|u| u.0.as_str())
    }

    pub fn group_name(&self, gid: u32) -> Option<&str> {
        self.groups
            .iter()
            .find(|g| g.1 == gid)
            .map(|g| g.0.as_str())
    }

    pub fn uid(&self, name: &str) -> Option<u32> {
        self.users.iter().find(|u| u.0 == name).map(|u| u.1)
    }

    pub fn gid(&self, name: &str) -> Option<u32> {
        self.groups.iter().find(|g| g.0 == name).map(|g| g.1)
    }

    pub fn cred(&self, uid: u32) -> Cred {
        let mut gids = Vec::new();
        if let Some(u) = self.users.iter().find(|u| u.1 == uid) {
            gids.push(u.2);
            gids.extend(&u.3);
        }
        Cred { uid, gids }
    }

    pub fn primary_gid(&self, uid: u32) -> u32 {
        self.users.iter().find(|u| u.1 == uid).map_or(uid, |u| u.2)
    }
}

impl LabDef {
    /// 정의를 검증하고 계정 표와 초기 파일시스템을 만든다.
    pub(crate) fn build(&self, limits: crate::Limits) -> Result<(Accounts, Vfs), LabError> {
        let ctx = |m: String| LabError(format!("실습 {}: {m}", self.id));
        self.check(limits).map_err(|e| ctx(e.0))?;

        let mut acc = Accounts {
            users: vec![("root".into(), 0, 0, vec![])],
            groups: vec![("root".into(), 0)],
        };
        acc.groups
            .extend(self.groups.iter().map(|g| (g.name.clone(), g.gid)));
        for u in &self.users {
            let extra = u
                .groups
                .iter()
                .map(|g| {
                    acc.gid(g)
                        .ok_or_else(|| ctx(format!("{} 사용자의 그룹 {g:?}이 없습니다", u.name)))
                })
                .collect::<Result<Vec<_>, _>>()?;
            acc.users.push((u.name.clone(), u.uid, u.gid, extra));
        }

        let user = acc
            .uid(&self.user)
            .ok_or_else(|| ctx(format!("user {:?}이 없습니다", self.user)))?;
        let mut fs = Vfs::new(limits);
        for f in &self.files {
            let owner = match &f.owner {
                Some(name) => acc
                    .uid(name)
                    .ok_or_else(|| ctx(format!("owner {name:?}이 없습니다")))?,
                None => user,
            };
            let gid = match &f.group {
                Some(name) => acc
                    .gid(name)
                    .ok_or_else(|| ctx(format!("group {name:?}이 없습니다")))?,
                None => acc.primary_gid(owner),
            };
            let mode = match &f.mode {
                Some(m) => {
                    parse_mode(m).ok_or_else(|| ctx(format!("mode가 올바르지 않습니다: {m:?}")))?
                }
                None if f.dir => 0o755,
                None => 0o644,
            };
            let node = if f.dir {
                vfs::Node::dir(mode, owner, gid)
            } else {
                vfs::Node::file(&f.content, mode, owner, gid)
            };
            let path = vfs::normalize(&[], &f.path, limits.max_depth)
                .map_err(|e| ctx(format!("{}: {}", f.path, e.en())))?;
            fs.seed(&path, node)
                .map_err(|e| ctx(format!("{}: {}", f.path, e.en())))?;
        }
        // 미션이 /etc/hosts를 직접 적었으면 그것을 쓴다.
        if let Some(net) = &self.net {
            let hosts = vec!["etc".to_string(), "hosts".to_string()];
            if fs.get(&hosts, &Cred::root()).is_err() {
                fs.seed(&hosts, vfs::Node::file(&net.hosts_file(), 0o644, 0, 0))
                    .map_err(|e| ctx(format!("/etc/hosts: {}", e.en())))?;
            }
        }
        let cwd = vfs::normalize(&[], &self.cwd, limits.max_depth)
            .map_err(|e| ctx(format!("cwd: {}", e.en())))?;
        match fs.get(&cwd, &Cred::root()) {
            Ok(n) if matches!(n.data, Data::Dir(_)) => {}
            _ => return Err(ctx(format!("cwd {:?}이 폴더가 아닙니다", self.cwd))),
        }
        Ok((acc, fs))
    }

    /// 터미널·웹 실습이 함께 지키는 항목(id, 글, 목표, 힌트)을 검증한다.
    pub(crate) fn check_common(&self) -> Result<(), LabError> {
        if !valid_id(&self.id) {
            return bad(format!("id는 a-z, 0-9, - 1~64자여야 합니다: {:?}", self.id));
        }
        for (field, v) in [
            ("title", &self.title),
            ("summary", &self.summary),
            ("intro", &self.intro),
        ] {
            if v.trim().is_empty() {
                return bad(format!("{field}이(가) 비어 있습니다"));
            }
        }
        if self.goals.is_empty() || self.goals.len() > 20 {
            return bad("목표는 1~20개여야 합니다");
        }
        if self.hints.len() > 20 || self.hints.iter().any(|h| h.trim().is_empty()) {
            return bad("힌트는 비어 있지 않은 글 20개 이하여야 합니다");
        }
        let mut seen = HashSet::new();
        for g in &self.goals {
            if !valid_id(&g.id) || !seen.insert(&g.id) {
                return bad(format!("목표 id가 올바르지 않거나 중복입니다: {:?}", g.id));
            }
            if g.text.trim().is_empty() {
                return bad(format!("목표 {} 설명이 비어 있습니다", g.id));
            }
        }
        Ok(())
    }

    fn check(&self, limits: crate::Limits) -> Result<(), LabError> {
        self.check_common()?;
        if self.web.is_some() {
            return bad("터미널 실습이 아닙니다");
        }
        abs(&self.cwd)?;
        crate::http::validate(&self.http)?;
        if let Some(net) = &self.net {
            net.validate()?;
        }
        if let Some(db) = &self.sqlite {
            abs(&db.file)?;
        }
        self.goals.iter().try_for_each(|g| g.check.validate())?;
        let mut uids = HashSet::new();
        let mut names = HashSet::new();
        for u in &self.users {
            if !self.groups.iter().any(|g| g.gid == u.gid) {
                return bad(format!(
                    "사용자 {}의 기본 그룹 gid {}이 없습니다",
                    u.name, u.gid
                ));
            }
            if u.uid == 0 || u.name == "root" || !uids.insert(u.uid) || !names.insert(&u.name) {
                return bad(format!(
                    "사용자 정의가 올바르지 않거나 중복입니다: {:?}",
                    u.name
                ));
            }
        }
        let mut gids = HashSet::new();
        if self
            .groups
            .iter()
            .any(|g| g.gid == 0 || g.name == "root" || !gids.insert(g.gid))
        {
            return bad("그룹 정의가 올바르지 않거나 중복입니다");
        }
        if self.files.len() > limits.max_nodes {
            return bad("파일이 너무 많습니다");
        }
        self.files.iter().try_for_each(|f| abs(&f.path))?;
        Ok(())
    }
}
