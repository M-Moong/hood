//! 퍼징성 테스트: 극단 입력과 무작위 입력이 패닉·무한 루프 없이 끝나고 한도를 지키는지 본다.
//! 난수는 고정 시드의 xorshift라 실패를 그대로 재현할 수 있다.
use crate::sqli_tests::lab as web_lab;
use crate::tests::lab;
use crate::{Limits, Session, WebAction, WebSession};
use std::time::{Duration, Instant};

const BUDGET: Duration = Duration::from_secs(20);

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.next() as usize % items.len()]
    }
}

const SPECIAL: &[&str] = &[
    "'",
    "\"",
    "\\",
    "|",
    "||",
    ">",
    ">>",
    "<",
    ";",
    "&",
    "&&",
    "`",
    "$",
    "$(",
    "(",
    ")",
    "*",
    "?",
    "~",
    "~/",
    "..",
    "../",
    "/",
    "//",
    "-",
    "--",
    "-n",
    "-rf",
    " ",
    "\t",
    "\0",
    "\u{1b}[2J",
    "\r",
    "\n",
    "한글",
    "😀",
    "\u{202e}",
    "%",
    "{",
    "}",
    "ls",
    "cd",
    "cat",
    "echo",
    "rm",
    "cp",
    "mv",
    "chmod",
    "grep",
    "head",
    "tail",
    "wc",
    "sort",
    "uniq",
    "cut",
    "-d",
    "-f",
    "-f1-",
    ",",
    "mkdir",
    "touch",
    "history",
    "find",
    "-name",
    "-exec",
    "{}",
    "\\;",
    "+",
    "-delete",
    "!",
    "-o",
    "-perm",
    "-size",
    "xargs",
    "-I",
    "sed",
    "s/a/b/g",
    "s/",
    "1,3p",
    "-i",
    "awk",
    "'{print $1}'",
    "'BEGIN{for(;;){}}'",
    "'{a[$1]++}'",
    "tr",
    "a-z",
    "[:upper:]",
    "tee",
    "-a",
    "test",
    "[",
    "]",
    "less",
    "man",
    "777",
    "u+x",
    "0000",
    ".",
    "a",
    "file.txt",
    "/etc/passwd",
    "~root",
    "<<<",
    "2>",
    "2>&1",
    "&>",
    "$((",
    "${",
    "$x",
    "x=",
    "{1..3}",
    "!!",
    "!",
    "[",
    "]",
    "#",
    "/dev/null",
    "grep",
    "-E",
    "-A2",
    "-k2,2n",
    "sort",
    "printf",
    "%s",
    "export",
];

fn shell() -> Session {
    Session::new(&lab(), Limits::default()).unwrap()
}

fn done(start: Instant) {
    assert!(
        start.elapsed() < BUDGET,
        "너무 오래 걸림: {:?}",
        start.elapsed()
    );
}

#[test]
fn shell_survives_long_lines_and_limits_output() {
    let t = Instant::now();
    let lim = Limits::default();
    let mut s = shell();
    for line in [
        "a".repeat(10_000_000),
        "ls ".repeat(100_000),
        "echo ".to_string() + &"x".repeat(lim.max_line),
        "\"".repeat(lim.max_line),
        "'".repeat(lim.max_line),
        "\\".repeat(lim.max_line),
        "~".repeat(lim.max_line),
    ] {
        let out = s.run(&line);
        assert!(out.text.len() <= lim.max_output + 256);
    }
    // 한도 안에서 가능한 가장 긴 출력.
    let big = "y".repeat(1000);
    for _ in 0..200 {
        s.run(&format!("echo {big} >> /home/rookie/big.txt"));
    }
    for _ in 0..3 {
        let out = s.run("cat /home/rookie/big.txt");
        assert!(out.text.len() <= lim.max_output + 256);
    }
    done(t);
}

#[test]
fn shell_survives_deep_paths_and_node_floods() {
    let t = Instant::now();
    let lim = Limits::default();
    let mut s = shell();
    let deep = "d/".repeat(500);
    for cmd in [
        "mkdir -p",
        "mkdir",
        "cd",
        "ls",
        "cat",
        "touch",
        "rm -r",
        "cp x",
        "mv x",
        "chmod 777",
    ] {
        s.run(&format!("{cmd} {deep}"));
    }
    s.run(&format!("echo hi > {deep}f"));
    s.run(&format!("cd {}", "../".repeat(300)));
    assert_eq!(s.run("pwd").text, "/\n");
    // 폴더를 한 단계씩 깊이 만들어도 max_depth에서 멈춘다.
    s.run("cd /");
    for _ in 0..(lim.max_depth + 20) {
        s.run("mkdir d");
        s.run("cd d");
    }
    let depth = s.run("pwd").text.trim().matches('/').count();
    assert!(depth <= lim.max_depth, "{depth}단계까지 만들어짐");
    // 노드 수 한도.
    s.run("cd /home/rookie");
    for i in 0..(lim.max_nodes + 50) {
        s.run(&format!("touch f{i}"));
    }
    let ls = s.run("ls /home/rookie").text;
    assert!(ls.lines().count() <= lim.max_nodes);
    done(t);
}

#[test]
fn shell_pipe_repeats_are_capped() {
    let t = Instant::now();
    let lim = Limits::default();
    let mut s = shell();
    for n in [1, lim.max_stages, lim.max_stages + 1, 100, 500] {
        let line = vec!["cat /home/rookie/.hoodman-note"; n].join(" | ");
        let out = s.run(&line);
        assert!(out.text.len() <= lim.max_output + 256);
    }
    for line in [
        "|".repeat(500),
        "| ls".into(),
        "ls |".into(),
        "ls | | cat".into(),
        "> >".into(),
        "ls > > x".into(),
        ">".repeat(500),
    ] {
        s.run(&line);
    }
    done(t);
}

#[test]
fn shell_random_special_chars_never_panic() {
    let t = Instant::now();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut s = shell();
    for _ in 0..20_000 {
        let n = rng.next() as usize % 12 + 1;
        let line: String = (0..n).map(|_| rng.pick(SPECIAL)).collect::<Vec<_>>().join(
            if rng.next().is_multiple_of(3) {
                ""
            } else {
                " "
            },
        );
        let out = s.run(&line);
        assert!(out.text.len() <= Limits::default().max_output + 256);
    }
    done(t);
}

fn web() -> WebSession {
    WebSession::new(&web_lab()).unwrap()
}

#[test]
fn web_login_survives_long_and_special_input() {
    let t = Instant::now();
    let mut w = web();
    let long = "a".repeat(1_000_000);
    let quotes = "'".repeat(100);
    let parens = "(".repeat(100);
    let ors = "' OR ".repeat(20);
    let mut inputs = vec![
        long.as_str(),
        quotes.as_str(),
        parens.as_str(),
        ors.as_str(),
        "",
        "\0",
        "\n",
        "' OR '1'='1' --",
        "'; DROP TABLE users; --",
        "' UNION SELECT * FROM users --",
        "\\' OR 1=1 --",
        "😀한글\u{202e}",
        "?",
        "%s%n",
        "{username}{password}",
    ];
    let mut rng = Rng(0xDEAD_BEEF_CAFE_F00D);
    let random: Vec<String> = (0..3_000)
        .map(|_| {
            (0..rng.next() % 10 + 1)
                .map(|_| rng.pick(SPECIAL))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    inputs.extend(random.iter().map(String::as_str));
    for safe in [false, true] {
        w.act(&WebAction::Mode { safe });
        for (i, u) in inputs.iter().enumerate() {
            let p = inputs[(i * 7 + 3) % inputs.len()];
            let r = w.act(&WebAction::Login {
                username: u.to_string(),
                password: p.to_string(),
            });
            assert!(r.log.len() <= 50, "로그가 한도를 넘음");
            if let Some(x) = r.exchange {
                assert!(x.status > 0);
            }
        }
        w.act(&WebAction::ViewLog);
    }
    done(t);
}

#[test]
fn sql_interpreter_survives_extreme_sql() {
    use crate::Select;
    let t = Instant::now();
    let big = format!(
        "SELECT * FROM users WHERE {}1=1{}",
        "(".repeat(100_000),
        ")".repeat(100_000)
    );
    let cases = [
        big,
        format!(
            "SELECT * FROM users WHERE {}",
            "1=1 OR ".repeat(100_000) + "1=1"
        ),
        format!(
            "SELECT * FROM users WHERE username = '{}'",
            "'".repeat(100_000)
        ),
        format!("SELECT {} FROM users", "a,".repeat(100_000)),
        "SELECT".repeat(100_000),
        "-- ".repeat(100_000),
        "\0\u{1b}[31m".repeat(1000),
    ];
    for sql in &cases {
        let _ = Select::parse(sql).map(|s| s.run(&[], &[]));
    }
    done(t);
}
