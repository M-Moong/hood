use super::*;

fn env(max_sessions: usize) -> LabEnv {
    let cfg = EnvConfig {
        max_sessions,
        ..EnvConfig::default()
    };
    LabEnv::new(core_content::bundled_labs().unwrap(), cfg)
}

#[test]
fn lifecycle_start_input_reset_stop() {
    let mut e = env(1);
    let v = e.start("terminal-basics").unwrap();
    assert_eq!(v.lab_id, "terminal-basics");
    assert_eq!(v.prompt, "rookie@hoodlab:~$ ");
    assert!(v.goals.iter().all(|g| !g));
    assert_eq!(e.state(&v.session), Some(State::Ready));

    let r = e.input(&v.session, "mkdir ~/Documents/reports").unwrap();
    assert_eq!(e.state(&v.session), Some(State::Running));
    assert_eq!(r.goals, [false, false, true, false, false]);
    assert!(!r.completed);
    e.hint(&v.session).unwrap();

    // 초기화: 같은 세션 id, 파일·목표·힌트가 처음으로.
    let again = e.reset(&v.session).unwrap();
    assert_eq!(again.session, v.session);
    assert!(again.goals.iter().all(|g| !g));
    assert_eq!(e.state(&v.session), Some(State::Ready));
    assert!(
        e.input(&v.session, "ls Documents")
            .unwrap()
            .output
            .lines()
            .all(|l| l != "reports")
    );
    assert_eq!(e.hint(&v.session).unwrap().shown, 1);

    e.stop(&v.session).unwrap();
    assert_eq!(e.state(&v.session), None);
    assert_eq!(e.input(&v.session, "ls"), Err(EnvError::UnknownSession));
    assert_eq!(e.reset(&v.session), Err(EnvError::UnknownSession));
    assert_eq!(e.hint(&v.session), Err(EnvError::UnknownSession));
    // 이미 없는 세션을 또 종료해도 괜찮다.
    assert!(e.stop(&v.session).is_ok());
}

#[test]
fn sessions_do_not_share_state() {
    let mut e = env(3);
    let a = e.start("terminal-basics").unwrap().session;
    let b = e.start("terminal-basics").unwrap().session;
    let c = e.start("auth-log-hunt").unwrap().session;
    assert_eq!(e.session_count(), 3);
    e.input(&a, "rm -r Documents").unwrap();
    e.input(&a, "cd Downloads").unwrap();
    assert!(e.input(&b, "ls").unwrap().output.contains("Documents"));
    assert_eq!(e.input(&b, "pwd").unwrap().output, "/home/rookie\n");
    assert!(
        e.input(&c, "ls /var/log")
            .unwrap()
            .output
            .contains("auth.log")
    );
    assert!(
        e.input(&b, "ls /var/log")
            .unwrap()
            .output
            .contains("No such file")
    );
    assert!(
        e.input(&a, "history")
            .unwrap()
            .output
            .contains("cd Downloads")
    );
    assert!(
        !e.input(&b, "history")
            .unwrap()
            .output
            .contains("cd Downloads")
    );
    e.stop(&a).unwrap();
    assert!(e.input(&b, "ls").is_ok());
}

#[test]
fn full_environment_evicts_the_least_recently_used_session() {
    let mut e = env(2);
    let a = e.start("terminal-basics").unwrap().session;
    let b = e.start("terminal-basics").unwrap().session;
    e.input(&a, "pwd").unwrap();
    let c = e.start("terminal-basics").unwrap().session;
    assert_eq!(e.session_count(), 2);
    assert!(e.input(&b, "pwd").is_err());
    assert!(e.input(&a, "pwd").is_ok());
    assert!(e.input(&c, "pwd").is_ok());
    // 기본 설정은 동시에 하나(MVP).
    let mut one = env(1);
    let first = one.start("terminal-basics").unwrap().session;
    one.start("auth-log-hunt").unwrap();
    assert_eq!(one.session_count(), 1);
    assert_eq!(one.input(&first, "pwd"), Err(EnvError::UnknownSession));
}

#[test]
fn idle_sessions_expire() {
    let cfg = EnvConfig {
        idle_timeout: Duration::from_millis(20),
        ..EnvConfig::default()
    };
    let mut e = LabEnv::new(core_content::bundled_labs().unwrap(), cfg);
    let s = e.start("terminal-basics").unwrap().session;
    assert!(e.input(&s, "pwd").is_ok());
    std::thread::sleep(Duration::from_millis(60));
    assert_eq!(e.input(&s, "pwd"), Err(EnvError::UnknownSession));
    assert_eq!(e.session_count(), 0);
}

#[test]
fn ipc_inputs_are_validated() {
    let mut e = env(1);
    let s = e.start("terminal-basics").unwrap().session;
    for bad in [
        "",
        "x1",
        "s",
        "s1x",
        "../etc",
        "s-1",
        "S1",
        &"s1".repeat(40),
        "s１",
    ] {
        let err = e.input(bad, "pwd").unwrap_err();
        assert_eq!(err.code(), "invalid_input", "{bad:?}");
        assert!(e.hint(bad).is_err() && e.reset(bad).is_err() && e.stop(bad).is_err());
    }
    let long = "a".repeat(Limits::default().max_line + 1);
    assert_eq!(e.input(&s, &long).unwrap_err().code(), "invalid_input");
    assert_eq!(e.start("nope").unwrap_err(), EnvError::UnknownLab);
    assert_eq!(
        e.start("../terminal-basics").unwrap_err(),
        EnvError::UnknownLab
    );
    assert_eq!(
        e.start(&"a".repeat(65)).unwrap_err().code(),
        "invalid_input"
    );
    // 제어 문자는 엔진이 거절하고 상태는 그대로다.
    assert!(
        e.input(&s, "echo \u{1b}[31m")
            .unwrap()
            .output
            .contains("제어 문자")
    );
    assert!(e.input(&s, "pwd").is_ok());
}

#[test]
fn completion_is_reported_once_per_session() {
    let mut e = env(1);
    let s = e.start("terminal-basics").unwrap().session;
    for line in [
        "cat .hoodman-note",
        "cd Downloads",
        "mkdir ~/Documents/reports",
        "mv report.txt ~/Documents/reports/",
    ] {
        assert!(!e.input(&s, line).unwrap().newly_completed);
    }
    let r = e.input(&s, "chmod 600 ~/Documents/secret.txt").unwrap();
    assert!(r.completed && r.newly_completed);
    let r = e.input(&s, "ls").unwrap();
    assert!(r.completed && !r.newly_completed);
    // 초기화하면 다시 풀 수 있다.
    e.reset(&s).unwrap();
    assert!(!e.input(&s, "ls").unwrap().completed);
}

#[test]
fn environment_source_has_no_host_access() {
    let banned = [
        concat!("std::", "process"),
        concat!("Command", "::new"),
        concat!("std::", "net"),
        concat!("std::", "fs"),
        concat!("std::", "env"),
        concat!("reqw", "est"),
        concat!("Tcp", "Stream"),
        concat!("tok", "io"),
        concat!("File", "::open"),
        concat!("File", "::create"),
    ];
    for src in [include_str!("lib.rs"), include_str!("../Cargo.toml")] {
        for token in banned {
            assert!(!src.contains(token), "금지된 호스트 접근 코드: {token}");
        }
    }
}
