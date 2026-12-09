//! 번들된 실습 세 개를 끝까지 푼다. UI 없이 엔진·콘텐츠만 쓴다.
use core_lab_env::{EnvConfig, LabEnv, WebAction};

fn start(lab: &str) -> (LabEnv, String) {
    let mut env = LabEnv::new(core_content::bundled_labs().unwrap(), EnvConfig::default());
    let id = env.start(lab).unwrap().session;
    (env, id)
}

/// 명령을 차례로 실행하고 (출력, 달성 목표 수)를 돌려준다.
fn steps(env: &mut LabEnv, id: &str, lines: &[&str]) -> Vec<(String, usize)> {
    lines
        .iter()
        .map(|l| {
            let r = env.input(id, l).unwrap();
            (r.output, r.goals.iter().filter(|g| **g).count())
        })
        .collect()
}

#[test]
fn terminal_basics_can_be_solved() {
    let (mut env, id) = start("terminal-basics");
    let out = steps(
        &mut env,
        &id,
        &[
            "ls",
            "ls -a",
            "cat .hoodman-note",
            "cd Downloads",
            "ls",
            "mkdir ../Documents/reports",
            "mv report.txt ../Documents/reports",
            "ls -l ../Documents",
            "chmod 600 ../Documents/secret.txt",
        ],
    );
    // 숨김 파일은 ls에는 안 보이고 ls -a에서만 보인다.
    assert!(!out[0].0.contains(".hoodman-note"));
    assert!(out[1].0.contains(".hoodman-note"));
    // 목표는 하나씩 늘어난다.
    let counts: Vec<_> = out.iter().map(|o| o.1).collect();
    assert_eq!(counts, [0, 0, 1, 2, 2, 3, 4, 4, 5]);
    assert!(out[7].0.contains("-rw-r--r-- 1 student student"));
    assert!(
        env.input(&id, "ls -l ../Documents/secret.txt")
            .unwrap()
            .output
            .starts_with("-rw------- ")
    );
    assert!(env.input(&id, "ls").unwrap().completed);
}

#[test]
fn terminal_basics_copy_instead_of_move_does_not_count() {
    let (mut env, id) = start("terminal-basics");
    steps(
        &mut env,
        &id,
        &[
            "mkdir Documents/reports",
            "cp Downloads/report.txt Documents/reports",
        ],
    );
    let r = env.input(&id, "chmod 644 Documents/secret.txt").unwrap();
    assert_eq!(r.goals, [false, false, true, false, false]);
}

#[test]
fn auth_log_hunt_can_be_solved() {
    let (mut env, id) = start("auth-log-hunt");
    let out = steps(
        &mut env,
        &id,
        &[
            "ls /var/log",
            "head -n 5 /var/log/auth.log",
            "grep Failed /var/log/auth.log",
            "grep Failed /var/log/auth.log | grep 203.0.113.77 | wc -l",
            "grep Failed /var/log/auth.log | grep 198.51.100.23 | wc -l",
            "grep -i failed /var/log/auth.log | grep 192.0.2.14 | wc -l",
            "echo 203.0.113.77 > answer.txt",
            "grep Accepted /var/log/auth.log | grep 203.0.113.77",
            "echo deploy > account.txt",
        ],
    );
    assert_eq!(out[3].0, "34\n");
    assert_eq!(out[4].0, "3\n");
    assert_eq!(out[5].0, "2\n");
    assert!(out[7].0.contains("Accepted password for deploy"));
    let counts: Vec<_> = out.iter().map(|o| o.1).collect();
    assert_eq!(counts, [0, 1, 2, 2, 2, 2, 3, 3, 4]);
    assert!(env.input(&id, "cat answer.txt").unwrap().completed);
}

#[test]
fn auth_log_hunt_wrong_answers_do_not_complete() {
    let (mut env, id) = start("auth-log-hunt");
    steps(
        &mut env,
        &id,
        &["cat /var/log/auth.log", "grep Failed /var/log/auth.log"],
    );
    // 두 번째로 많은 IP, 성공 로그인한 다른 사용자.
    steps(
        &mut env,
        &id,
        &[
            "echo 198.51.100.23 > answer.txt",
            "echo student > account.txt",
        ],
    );
    let r = env.input(&id, "ls").unwrap();
    assert_eq!(r.goals, [true, true, false, false]);
    assert!(!r.completed);
    // 로그는 읽기만 가능: student는 adm 그룹이라 읽을 수 있지만 쓸 수는 없다.
    assert!(
        env.input(&id, "echo x >> /var/log/auth.log")
            .unwrap()
            .output
            .contains("Permission denied")
    );
    assert!(
        env.input(&id, "rm /var/log/auth.log")
            .unwrap()
            .output
            .contains("Permission denied")
    );
}

#[test]
fn every_lab_has_working_hints_and_can_be_reset_mid_way() {
    for lab in ["terminal-basics", "auth-log-hunt"] {
        let (mut env, id) = start(lab);
        let total = env.hint(&id).unwrap().total;
        assert!(total >= 4);
        for i in 2..=total {
            assert_eq!(env.hint(&id).unwrap().shown, i);
        }
        assert_eq!(env.hint(&id).unwrap().text, None);
        env.input(&id, "touch junk.txt").unwrap();
        env.input(&id, "cd /").unwrap();
        let v = env.reset(&id).unwrap();
        assert_eq!(v.prompt, "student@hood:~$ ");
        assert!(!env.input(&id, "ls -a").unwrap().output.contains("junk.txt"));
    }
}

fn login(env: &mut LabEnv, id: &str, u: &str, p: &str) -> core_lab_env::WebOutcome {
    let a = WebAction::Login {
        username: u.into(),
        password: p.into(),
    };
    env.web(id, &a).unwrap()
}

#[test]
fn mock_login_sqli_can_be_solved() {
    let mut env = LabEnv::new(core_content::bundled_labs().unwrap(), EnvConfig::default());
    let v = env.start("mock-login-sqli").unwrap();
    assert_eq!(
        (v.prompt.as_str(), v.goals.len(), v.hints_total),
        ("", 4, 6)
    );
    let id = v.session;

    // 터미널 입력은 웹 실습에서 받지 않는다.
    assert!(env.input(&id, "ls").is_err());

    let o = login(&mut env, &id, "hoodman", "1234");
    assert_eq!(o.goals, [true, false, false, false]);
    assert_eq!(o.reply.exchange.unwrap().status, 401);
    let o = env.web(&id, &WebAction::ViewLog).unwrap();
    assert_eq!(o.goals, [true, true, false, false]);
    assert!(o.reply.log[0].contains("username = 'hoodman' AND password = '1234'"));

    let o = login(&mut env, &id, "admin' --", "아무거나");
    let x = o.reply.exchange.unwrap();
    assert!(x.ok && x.page.contains("admin"));
    assert_eq!(o.goals, [true, true, true, false]);
    assert!(!o.completed);

    env.web(&id, &WebAction::Mode { safe: true }).unwrap();
    let o = login(&mut env, &id, "admin' --", "아무거나");
    assert!(!o.reply.exchange.unwrap().ok);
    assert!(o.completed && o.newly_completed);
    // 완료는 세션당 한 번만 알린다.
    assert!(!login(&mut env, &id, "admin' --", "아무거나").newly_completed);

    // 초기화하면 목표·로그·코드 모드가 처음으로 돌아간다.
    env.reset(&id).unwrap();
    let o = env.web(&id, &WebAction::ViewLog).unwrap();
    assert!(o.reply.log.is_empty() && !o.reply.safe);
    assert_eq!(o.goals, [false; 4]);
    assert_eq!(env.hint(&id).unwrap().shown, 1);

    // 과대한 입력은 IPC에서 거절한다.
    let long = "a".repeat(5000);
    assert!(
        env.web(
            &id,
            &WebAction::Login {
                username: long,
                password: String::new()
            }
        )
        .is_err()
    );
}

#[test]
fn web_actions_are_rejected_on_terminal_labs() {
    let (mut env, id) = start("terminal-basics");
    assert!(env.web(&id, &WebAction::ViewLog).is_err());
}
