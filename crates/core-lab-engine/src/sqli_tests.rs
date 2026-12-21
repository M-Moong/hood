//! SQL 해석기·가짜 로그인 서버 테스트.
use crate::sql::{MAX_ROWS, Select, Table};
use crate::{LabDef, LabSession, Limits, WebAction, WebSession};

fn users() -> Vec<Table> {
    let row = |i: &str, u: &str, p: &str, r: &str| vec![i.into(), u.into(), p.into(), r.into()];
    vec![Table {
        name: "users".into(),
        columns: ["id", "username", "password", "role"]
            .map(String::from)
            .to_vec(),
        rows: vec![
            row("1", "admin", "s3cret", "admin"),
            row("2", "alice", "pw-a", "member"),
        ],
    }]
}

fn names(sql: &str, params: &[&str]) -> Result<Vec<String>, String> {
    let params: Vec<String> = params.iter().map(|s| s.to_string()).collect();
    let rows = Select::parse(sql)
        .and_then(|s| s.run(&users(), &params))
        .map_err(|e| e.0)?;
    let i = rows.columns.iter().position(|c| c == "username").unwrap();
    Ok(rows.rows.iter().map(|r| r[i].clone()).collect())
}

#[test]
fn where_and_or_literals_comments() {
    let q = "SELECT * FROM users WHERE username = 'alice' AND password = 'pw-a'";
    assert_eq!(names(q, &[]).unwrap(), ["alice"]);
    let q = "select username from users where username = 'x' or role = 'admin'";
    assert_eq!(names(q, &[]).unwrap(), ["admin"]);
    // AND가 OR보다 먼저, 괄호가 우선.
    let q = "SELECT * FROM users WHERE username = 'x' OR role = 'admin' AND password = 'no'";
    assert!(names(q, &[]).unwrap().is_empty());
    let q = "SELECT * FROM users WHERE (username = 'x' OR role = 'admin') AND password = 's3cret'";
    assert_eq!(names(q, &[]).unwrap(), ["admin"]);
    // 항상 참, 다른 비교, 따옴표 두 개 이스케이프, 주석.
    assert_eq!(
        names("SELECT * FROM users WHERE 1 = 1", &[]).unwrap().len(),
        2
    );
    assert_eq!(
        names("SELECT * FROM users WHERE '1'='1'", &[])
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        names("SELECT * FROM users WHERE role <> 'admin'", &[]).unwrap(),
        ["alice"]
    );
    assert_eq!(
        names("SELECT * FROM users WHERE username != 'admin';", &[]).unwrap(),
        ["alice"]
    );
    assert!(
        names("SELECT * FROM users WHERE username = 'o''x'", &[])
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        names(
            "SELECT * FROM users WHERE username = 'alice' -- AND password = 'zz'",
            &[]
        )
        .unwrap(),
        ["alice"]
    );
}

#[test]
fn union_like_and_ordering() {
    let q = |sql: &str| names(sql, &[]).unwrap();
    assert_eq!(
        q("SELECT username FROM users WHERE username LIKE 'A%'"),
        ["admin", "alice"]
    );
    assert_eq!(
        q("SELECT username FROM users WHERE username LIKE 'al_ce'"),
        ["alice"]
    );
    assert_eq!(
        q("SELECT username FROM users WHERE id >= 2 AND id < 3"),
        ["alice"]
    );
    assert_eq!(
        q("SELECT username FROM users WHERE 10 > 9 AND id <= 1 UNION SELECT 'x'"),
        ["admin", "x"]
    );
    // UNION은 겹치는 줄을 한 번만 돌려준다.
    assert_eq!(
        q("SELECT username FROM users WHERE id = 1 UNION SELECT 'admin'"),
        ["admin"]
    );
    let e = names("SELECT username FROM users UNION SELECT 1, 2", &[]).unwrap_err();
    assert!(e.contains("앞 1개, 뒤 2개"), "{e}");
    let found = Select::parse("SELECT name FROM sqlite_master WHERE sql LIKE '%password%'")
        .and_then(|s| s.run(&users(), &[]))
        .unwrap();
    assert_eq!(found.rows, [["users"]]);
    let run = |sql: &str| {
        Select::parse(sql)
            .and_then(|s| s.run(&users(), &[]))
            .unwrap()
    };
    assert_eq!(
        run("SELECT name FROM sqlite_master WHERE type = 'table'").rows,
        [["users"]]
    );
    assert_eq!(run("SELECT * FROM sqlite_master").columns, ["name", "sql"]);
}

#[test]
fn out_of_scope_sql_is_refused_in_korean() {
    for (sql, hint) in [
        ("DROP TABLE users", "다루지 않는"),
        ("SELECT * FROM users; DROP TABLE users", "한 문장"),
        (
            "SELECT * FROM users WHERE id = 1 ORDER BY id",
            "다루지 않는",
        ),
        ("SELECT * FROM users WHERE username = 'a' /* x */", "주석"),
        ("SELECT * FROM users WHERE username = 'a' #", "주석"),
        ("SELECT * FROM users WHERE username = 'a", "닫히지"),
        ("SELECT * FROM users WHERE 1", "비교 연산자"),
        ("SELECT FROM users", "열 이름"),
        ("SELECT * FROM users WHERE id ! 1", "`!=`"),
        ("SELECT * FROM users WHERE role = \"admin\"", "작은따옴표"),
        ("SELECT count(id) FROM users", "함수"),
        ("SELECT * FROM nobody", "표가 없어요"),
        ("SELECT secret FROM users", "열이 없어요"),
        ("SELECT * FROM users WHERE nope = 'a'", "열이 없어요"),
        ("SELECT * FROM users WHERE 1 = 1 + 2", "기호"),
        ("", "SELECT"),
    ] {
        let e = names(sql, &[]).unwrap_err();
        assert!(e.contains(hint), "{sql:?} → {e}");
    }
}

#[test]
fn bound_values_are_never_sql() {
    let q = "SELECT * FROM users WHERE username = ? AND password = ?";
    assert_eq!(Select::parse(q).unwrap().params(), 2);
    assert_eq!(names(q, &["admin", "s3cret"]).unwrap(), ["admin"]);
    // 같은 글이 값으로 들어가면 그냥 비교할 글자다.
    assert!(names(q, &["admin' --", "x"]).unwrap().is_empty());
    assert!(names(q, &["' OR 1=1 --", "x"]).unwrap().is_empty());
    assert!(names(q, &["x", "' OR '1'='1"]).unwrap().is_empty());
    assert!(names(q, &["a"]).unwrap_err().contains("바인딩"));
}

#[test]
fn limits_on_tokens_and_rows() {
    let long = format!(
        "SELECT * FROM users WHERE {}",
        "1 = 1 AND ".repeat(100) + "1 = 1"
    );
    assert!(names(&long, &[]).unwrap_err().contains("너무 길어요"));
    let rows = (0..MAX_ROWS + 5).map(|i| vec![i.to_string()]).collect();
    let t = Table {
        name: "t".into(),
        columns: vec!["a".into()],
        rows,
    };
    let r = Select::parse("SELECT * FROM t")
        .unwrap()
        .run(&[t], &[])
        .unwrap();
    assert_eq!((r.rows.len(), r.truncated), (MAX_ROWS, true));
}

pub(crate) fn lab() -> LabDef {
    use crate::{Check, GoalDef, TableDef, WebDef};
    let ev = |id: &str, name: &str| GoalDef {
        id: id.into(),
        text: "t".into(),
        check: Check::Event { name: name.into() },
    };
    LabDef {
        http: Vec::new(),
        sqlite: None,
        net: None,
        id: "w".into(),
        title: "T".into(),
        summary: "s".into(),
        order: 1,
        minutes: 1,
        intro: "i".into(),
        user: String::new(),
        cwd: String::new(),
        groups: vec![],
        users: vec![],
        files: vec![],
        goals: vec![
            ev("a", "login_failed"),
            ev("b", "log_viewed"),
            ev("c", "admin_injected"),
            ev("d", "safe_blocked"),
        ],
        hints: vec!["h1".into(), "h2".into()],
        web: Some(WebDef {
            address: "hood.lab/login".into(),
            login_query:
                "SELECT * FROM users WHERE username = '{username}' AND password = '{password}'"
                    .into(),
            vulnerable_code: "v".into(),
            safe_code: "s".into(),
            outro: "o".into(),
            tables: vec![TableDef {
                name: "users".into(),
                columns: ["id", "username", "password", "role"]
                    .map(String::from)
                    .to_vec(),
                rows: vec![
                    ["1", "admin", "s3cret", "admin"].map(String::from).to_vec(),
                    ["2", "alice", "pw-a", "member"].map(String::from).to_vec(),
                ],
            }],
        }),
    }
}

fn login(w: &mut WebSession, u: &str, p: &str) -> crate::Exchange {
    w.act(&WebAction::Login {
        username: u.into(),
        password: p.into(),
    })
    .exchange
    .unwrap()
}

#[test]
fn injection_succeeds_when_vulnerable_and_is_blocked_when_safe() {
    let mut w = WebSession::new(&lab()).unwrap();
    assert!(login(&mut w, "admin", "s3cret").ok);
    assert!(!login(&mut w, "admin", "wrong").ok);
    let x = login(&mut w, "admin' --", "anything");
    assert!(x.ok && x.status == 200 && x.page.contains("admin 님") && x.page.contains("admin"));
    assert!(x.request.starts_with("POST /login") && x.request.contains("username=admin%27+--"));
    assert!(login(&mut w, "' OR 1=1 --", "").ok);
    let r = login(&mut w, "'", "x");
    assert_eq!(r.status, 500);
    assert!(
        !r.page.contains("따옴표"),
        "화면에는 SQL 오류 내용을 숨긴다"
    );

    w.act(&WebAction::Mode { safe: true });
    for (u, p) in [("admin' --", "anything"), ("' OR 1=1 --", ""), ("'", "x")] {
        let x = login(&mut w, u, p);
        assert!(!x.ok && x.status == 401, "{u}");
    }
    assert!(
        login(&mut w, "admin", "s3cret").ok,
        "정상 로그인은 안전 모드에서도 된다"
    );

    let log = w.act(&WebAction::ViewLog).log.join("\n");
    assert!(log.contains("[취약한 코드]") && log.contains("[안전한 코드]"));
    assert!(log.contains("username = 'admin' --' AND password = 'anything'"));
    assert!(log.contains("username = ? AND password = ?") && log.contains("\"admin' --\""));
    assert!(log.contains("SQL 오류"));
}

#[test]
fn replaying_placeholders_in_input_is_not_refilled() {
    let mut w = WebSession::new(&lab()).unwrap();
    login(&mut w, "{password}", "zzz");
    assert!(
        w.act(&WebAction::ViewLog).log[0].contains("username = '{password}' AND password = 'zzz'")
    );
}

#[test]
fn goals_follow_the_story_and_input_is_limited() {
    let mut w = WebSession::new(&lab()).unwrap();
    assert_eq!(w.goals(), [false; 4]);
    // 요청 전에 로그를 열어도 읽은 것이 아니다.
    w.act(&WebAction::ViewLog);
    assert_eq!(w.goals(), [false; 4]);
    login(&mut w, "x", "y");
    assert_eq!(w.goals(), [true, false, false, false]);
    w.act(&WebAction::ViewLog);
    // 정상 로그인, 다른 사용자로의 우회는 admin 목표가 아니다.
    login(&mut w, "admin", "s3cret");
    login(&mut w, "alice' --", "");
    assert_eq!(w.goals(), [true, true, false, false]);
    // 안전 모드에서 먼저 시도해도 인젝션 전에는 "막힘" 목표가 아니다.
    w.act(&WebAction::Mode { safe: true });
    login(&mut w, "admin' --", "x");
    assert!(!w.goals()[3]);
    w.act(&WebAction::Mode { safe: false });
    login(&mut w, "admin' --", "x");
    assert_eq!(w.goals(), [true, true, true, false]);
    // 다른 입력이 막히는 것은 목표가 아니다. 같은 입력이어야 한다.
    w.act(&WebAction::Mode { safe: true });
    login(&mut w, "admin' -- ", "x");
    assert!(!w.is_complete());
    login(&mut w, "admin' --", "x");
    assert!(w.is_complete());

    let long = "a".repeat(101);
    assert_eq!(login(&mut w, &long, "").status, 400);
    assert_eq!(login(&mut w, "a\nb", "").status, 400);
    assert_eq!(
        w.act(&WebAction::ViewLog).log.len(),
        7,
        "거절한 요청은 로그에 남지 않는다"
    );
}

#[test]
fn log_is_capped() {
    let mut w = WebSession::new(&lab()).unwrap();
    for i in 0..120 {
        login(&mut w, &format!("u{i}"), "p");
    }
    let log = w.act(&WebAction::ViewLog).log;
    assert_eq!(log.len(), 50);
    assert!(log[0].starts_with("#71 ") && log[49].starts_with("#120 "));
}

#[test]
fn definition_is_validated() {
    let bad = |f: &dyn Fn(&mut LabDef)| {
        let mut d = lab();
        f(&mut d);
        LabSession::new(&d, Limits::default())
            .err()
            .map(|e| e.0)
            .unwrap_or_default()
    };
    assert!(LabSession::new(&lab(), Limits::default()).is_ok());
    assert!(bad(&|d| d.user = "rookie".into()).contains("웹 실습에는"));
    assert!(
        bad(&|d| d.web.as_mut().unwrap().login_query =
            "SELECT * FROM users WHERE username = '{username}'".into())
        .contains("login_query")
    );
    assert!(
        bad(&|d| d.web.as_mut().unwrap().login_query =
            "SELECT * FROM users WHERE username = {username} AND password = '{password}'".into())
        .contains("login_query")
    );
    assert!(
        bad(&|d| d.web.as_mut().unwrap().login_query =
            "DROP TABLE users '{username}' '{password}'".into())
        .contains("실행할 수 없")
    );
    assert!(
        bad(&|d| d.web.as_mut().unwrap().tables[0].rows[0]
            .pop()
            .map(drop)
            .unwrap_or(()))
        .contains("행")
    );
    assert!(
        bad(&|d| d.web.as_mut().unwrap().tables[0].name = "members".into()).contains("users 표")
    );
    assert!(
        bad(&|d| d.goals[0].check = crate::Check::Event {
            name: "nope".into()
        })
        .contains("event")
    );
    assert!(
        bad(&|d| d.goals[0].check = crate::Check::DirExists { path: "/".into() }).contains("event")
    );
    assert!(bad(&|d| d.web.as_mut().unwrap().outro = " ".into()).contains("outro"));
    // 터미널 실습에서는 event를 쓸 수 없다.
    let mut shell = crate::tests::lab();
    shell.goals[0].check = crate::Check::Event {
        name: "login_failed".into(),
    };
    assert!(
        LabSession::new(&shell, Limits::default())
            .err()
            .unwrap()
            .0
            .contains("웹 실습")
    );
}
