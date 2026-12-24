use crate::*;

fn file(path: &str, content: &str, mode: &str, owner: &str, group: &str) -> FileDef {
    FileDef {
        path: path.into(),
        dir: false,
        content: content.into(),
        mode: Some(mode.into()),
        owner: Some(owner.into()),
        group: Some(group.into()),
    }
}

fn dir(path: &str, mode: &str, owner: &str, group: &str) -> FileDef {
    FileDef {
        dir: true,
        ..file(path, "", mode, owner, group)
    }
}

fn goal(id: &str, check: Check) -> GoalDef {
    GoalDef {
        id: id.into(),
        text: id.into(),
        check,
    }
}

pub(crate) fn lab() -> LabDef {
    LabDef {
        http: Vec::new(),
        sqlite: None,
        net: None,
        id: "t".into(),
        title: "T".into(),
        summary: "s".into(),
        order: 1,
        minutes: 1,
        intro: "i".into(),
        user: "rookie".into(),
        cwd: "/home/rookie".into(),
        groups: vec![
            GroupDef {
                name: "rookie".into(),
                gid: 1000,
            },
            GroupDef {
                name: "adm".into(),
                gid: 4,
            },
            GroupDef {
                name: "guest".into(),
                gid: 1001,
            },
        ],
        users: vec![
            UserDef {
                name: "rookie".into(),
                uid: 1000,
                gid: 1000,
                groups: vec!["adm".into()],
            },
            UserDef {
                name: "guest".into(),
                uid: 1001,
                gid: 1001,
                groups: vec![],
            },
        ],
        files: vec![
            dir("/home/rookie", "755", "rookie", "rookie"),
            file(
                "/home/rookie/a.txt",
                "hello\nworld\nHello again\n",
                "644",
                "rookie",
                "rookie",
            ),
            file("/home/rookie/.hidden", "h\n", "644", "rookie", "rookie"),
            dir("/home/rookie/docs", "755", "rookie", "rookie"),
            file(
                "/home/rookie/docs/n.txt",
                "Foo\nbar\nfoo\n",
                "644",
                "rookie",
                "rookie",
            ),
            dir("/srv", "755", "root", "root"),
            file("/srv/private.txt", "root only\n", "600", "root", "root"),
            file("/srv/adm.txt", "adm can read\n", "640", "root", "adm"),
            file("/srv/guest.txt", "guest\n", "600", "guest", "guest"),
            dir("/srv/locked", "700", "root", "root"),
            file("/srv/locked/x.txt", "x\n", "644", "root", "root"),
        ],
        goals: vec![
            goal(
                "moved",
                Check::FileExists {
                    path: "/home/rookie/docs/a.txt".into(),
                },
            ),
            goal(
                "mode",
                Check::Mode {
                    path: "/home/rookie/docs/a.txt".into(),
                    mode: "600".into(),
                },
            ),
            goal(
                "ran",
                Check::Ran {
                    command: Some("grep".into()),
                    arg: Some("HELLO".into()),
                    with: vec![],
                },
            ),
        ],
        hints: vec!["첫째".into(), "둘째".into()],
        web: None,
    }
}

fn session() -> Session {
    Session::new(&lab(), Limits::default()).unwrap()
}

/// 화면으로 연 내용(`less` 등)까지, 사용자가 보게 되는 글.
pub(crate) fn shown(out: crate::Output) -> String {
    out.screens.into_iter().fold(out.text, |all, s| match s {
        crate::Screen::Less { text, .. } | crate::Screen::More { text } => all + &text,
        crate::Screen::Nano { .. } => all,
    })
}

fn run(s: &mut Session, line: &str) -> String {
    shown(s.run(line))
}

#[test]
fn basics_prompt_identity() {
    let mut s = session();
    assert_eq!(s.prompt(), "rookie@hoodlab:~$ ");
    assert_eq!(run(&mut s, "pwd"), "/home/rookie\n");
    assert_eq!(run(&mut s, "whoami"), "rookie\n");
    assert_eq!(
        run(&mut s, "id"),
        "uid=1000(rookie) gid=1000(rookie) groups=1000(rookie),4(adm)\n"
    );
    run(&mut s, "cd docs");
    assert_eq!(s.prompt(), "rookie@hoodlab:~/docs$ ");
    run(&mut s, "cd /srv");
    assert_eq!(s.prompt(), "rookie@hoodlab:/srv$ ");
    assert_eq!(run(&mut s, ""), "");
    assert_eq!(run(&mut s, "   "), "");
}

#[test]
fn ls_variants() {
    let mut s = session();
    assert_eq!(run(&mut s, "ls"), "a.txt\ndocs\n");
    assert_eq!(run(&mut s, "ls -a"), ".\n..\na.txt\ndocs\n.hidden\n");
    let long = run(&mut s, "ls -l");
    let lines: Vec<_> = long.lines().collect();
    assert_eq!(lines[0], "total 8");
    assert_eq!(
        lines[1],
        "-rw-r--r-- 1 rookie rookie   24 Dec  9 09:00 a.txt"
    );
    assert_eq!(
        lines[2],
        "drwxr-xr-x 2 rookie rookie 4096 Dec  9 09:00 docs"
    );
    assert_eq!(run(&mut s, "ls -la docs | wc -l"), "4\n");
    assert_eq!(run(&mut s, "ls a.txt docs"), "a.txt\n\ndocs:\nn.txt\n");
    assert!(run(&mut s, "ls /nope").contains("cannot access '/nope': No such file or directory"));
    assert!(run(&mut s, "ls /srv/locked").contains("Permission denied"));
    assert!(run(&mut s, "ls -z").contains("아직 지원하지 않는 옵션"));
    assert_eq!(
        run(&mut s, "ls -l /srv/private.txt"),
        "-rw------- 1 root root 10 Dec  9 09:00 /srv/private.txt\n"
    );
}

#[test]
fn cd_and_paths() {
    let mut s = session();
    run(&mut s, "cd docs");
    assert_eq!(run(&mut s, "pwd"), "/home/rookie/docs\n");
    run(&mut s, "cd ..");
    run(&mut s, "cd ./docs/../docs/.");
    assert_eq!(run(&mut s, "pwd"), "/home/rookie/docs\n");
    run(&mut s, "cd");
    assert_eq!(run(&mut s, "pwd"), "/home/rookie\n");
    run(&mut s, "cd /");
    run(&mut s, "cd ~/docs");
    assert_eq!(run(&mut s, "pwd"), "/home/rookie/docs\n");
    assert!(run(&mut s, "cd /nope").contains("No such file"));
    assert!(run(&mut s, "cd /srv/locked").contains("Permission denied"));
    assert!(run(&mut s, "cd n.txt").contains("Not a directory"));
    assert_eq!(run(&mut s, "pwd"), "/home/rookie/docs\n");
    run(&mut s, "cd ../../..");
    assert_eq!(run(&mut s, "pwd"), "/\n");
    run(&mut s, "cd ../..");
    assert_eq!(run(&mut s, "pwd"), "/\n");
}

#[test]
fn cat_echo_redirect_quotes_pipes() {
    let mut s = session();
    assert_eq!(run(&mut s, "cat a.txt docs/n.txt | wc -l"), "6\n");
    assert_eq!(run(&mut s, "echo   hi   there"), "hi there\n");
    assert_eq!(
        run(&mut s, "echo \"hi   there\" 'x  y'"),
        "hi   there x  y\n"
    );
    assert_eq!(run(&mut s, "echo -n hi"), "hi");
    assert_eq!(run(&mut s, "echo one > f.txt"), "");
    run(&mut s, "echo two >> f.txt");
    assert_eq!(run(&mut s, "cat f.txt"), "one\ntwo\n");
    run(&mut s, "echo three > f.txt");
    assert_eq!(run(&mut s, "cat f.txt"), "three\n");
    assert_eq!(
        run(&mut s, "cat nofile"),
        "cat: nofile: No such file or directory\n  → 그런 파일이나 폴더가 없어요. ls로 이름과 위치를 확인해 보세요.\n"
    );
    // 오류는 파이프로 흐르지 않고 화면에 보인다.
    assert!(run(&mut s, "cat nofile | wc -l").contains("No such file"));
    assert!(run(&mut s, "cat nofile | wc -l").ends_with("0\n"));
    assert!(run(&mut s, "cat docs").contains("Is a directory"));
    assert!(run(&mut s, "echo x > /srv/new").contains("Permission denied"));
    assert!(run(&mut s, "echo x > docs").contains("Is a directory"));
    assert!(run(&mut s, "echo x > /nope/f").contains("No such file"));
    assert_eq!(run(&mut s, "echo a | cat | cat"), "a\n");
    assert!(run(&mut s, "cat").contains("파일 이름"));
}

#[test]
fn mkdir_touch_cp_mv_rm() {
    let mut s = session();
    run(&mut s, "mkdir a/b/c");
    assert_eq!(
        run(&mut s, "mkdir a/b/c"),
        "mkdir: cannot create directory 'a/b/c': No such file or directory\n  → 그런 파일이나 폴더가 없어요. ls로 이름과 위치를 확인해 보세요.\n"
    );
    run(&mut s, "mkdir -p a/b/c");
    run(&mut s, "mkdir -p a/b/c");
    assert!(run(&mut s, "mkdir docs").contains("File exists"));
    run(&mut s, "touch a/new.txt");
    assert_eq!(run(&mut s, "ls a"), "b\nnew.txt\n");
    run(&mut s, "touch a.txt");
    assert_eq!(run(&mut s, "cat a.txt | wc -c"), "24\n");

    run(&mut s, "cp a.txt b.txt");
    assert_eq!(run(&mut s, "cat b.txt | head -1"), "hello\n");
    run(&mut s, "cp a.txt docs");
    assert_eq!(run(&mut s, "ls docs"), "a.txt\nn.txt\n");
    assert!(run(&mut s, "cp docs d2").contains("-r"));
    run(&mut s, "cp -r docs d2");
    assert_eq!(run(&mut s, "ls d2"), "a.txt\nn.txt\n");
    assert!(run(&mut s, "cp a.txt a.txt").contains("same file"));
    assert!(run(&mut s, "cp -r docs docs/in").contains("itself"));
    assert!(run(&mut s, "cp /srv/private.txt .").contains("Permission denied"));
    assert!(run(&mut s, "cp a.txt b.txt docs/nope").contains("not a directory"));
    assert!(run(&mut s, "cp a.txt").contains("원본과 대상"));

    run(&mut s, "mv b.txt c.txt");
    assert!(run(&mut s, "cat b.txt").contains("No such file"));
    run(&mut s, "mv c.txt a");
    assert_eq!(run(&mut s, "ls a"), "b\nc.txt\nnew.txt\n");
    run(&mut s, "mv a d3");
    assert_eq!(run(&mut s, "ls d3"), "b\nc.txt\nnew.txt\n");
    assert!(run(&mut s, "mv /srv/adm.txt .").contains("Permission denied"));
    assert!(run(&mut s, "mv d3 d3/b").contains("itself"));
    assert!(run(&mut s, "mv nope x").contains("No such file"));
    assert!(run(&mut s, "mv docs a.txt").contains("Not a directory"));

    assert!(run(&mut s, "rm d3").contains("Is a directory"));
    assert!(run(&mut s, "rm d3").contains("rm -r"));
    assert_eq!(run(&mut s, "rm -r d3"), "");
    assert!(run(&mut s, "ls d3").contains("No such file"));
    assert!(run(&mut s, "rm nope").contains("No such file"));
    assert_eq!(run(&mut s, "rm -f nope"), "");
    assert_eq!(
        run(&mut s, "rm c.txt a.txt"),
        "rm: cannot remove 'c.txt': No such file or directory\n  → 그런 파일이나 폴더가 없어요. ls로 이름과 위치를 확인해 보세요.\n"
    );
    assert!(run(&mut s, "ls a.txt").contains("No such file"));
    // 지금 있는 폴더와 맨 위는 지울 수 없다.
    assert!(run(&mut s, "rm -rf /").contains("지울 수 없어요"));
    assert!(run(&mut s, "rm -rf .").contains("지울 수 없어요"));
    assert!(run(&mut s, "rm -rf ../..").contains("지울 수 없어요"));
    assert!(run(&mut s, "mv ../rookie /tmpx").contains("옮길 수 없어요"));
    assert!(run(&mut s, "rm /srv/private.txt").contains("Permission denied"));
    assert!(run(&mut s, "rm").contains("지울 대상"));
}

#[test]
fn chmod_changes_what_can_be_read_and_written() {
    let mut s = session();
    run(&mut s, "chmod 000 a.txt");
    assert!(run(&mut s, "cat a.txt").contains("Permission denied"));
    assert!(run(&mut s, "echo x >> a.txt").contains("Permission denied"));
    run(&mut s, "chmod 444 a.txt");
    assert!(run(&mut s, "cat a.txt").contains("hello"));
    assert!(run(&mut s, "echo x >> a.txt").contains("Permission denied"));
    run(&mut s, "chmod u+w a.txt");
    assert_eq!(run(&mut s, "echo x >> a.txt"), "");
    assert!(run(&mut s, "ls -l a.txt").starts_with("-rw-r--r--"));
    run(&mut s, "chmod go-r,u=rwx a.txt");
    assert!(run(&mut s, "ls -l a.txt").starts_with("-rwx------"));
    run(&mut s, "chmod +x a.txt");
    assert!(run(&mut s, "ls -l a.txt").starts_with("-rwx--x--x"));
    run(&mut s, "chmod 0644 a.txt");
    assert!(run(&mut s, "ls -l a.txt").starts_with("-rw-r--r--"));
    run(&mut s, "chmod 600 a.txt docs/n.txt");
    assert!(run(&mut s, "ls -l docs").contains("\n-rw-------"));
    // 폴더 권한: x가 없으면 들어갈 수 없다.
    run(&mut s, "chmod 600 docs");
    assert!(run(&mut s, "cd docs").contains("Permission denied"));
    assert!(run(&mut s, "cat docs/n.txt").contains("Permission denied"));
    run(&mut s, "chmod 755 docs");
    assert!(run(&mut s, "cat docs/n.txt").contains("Foo"));
    // 쓰기 권한이 없는 폴더에는 새 파일을 못 만든다.
    run(&mut s, "chmod 555 docs");
    assert!(run(&mut s, "touch docs/z").contains("Permission denied"));
    assert!(run(&mut s, "rm docs/n.txt").contains("Permission denied"));
    // 주인이 아니면 바꿀 수 없다.
    assert!(run(&mut s, "chmod 777 /srv/adm.txt").contains("Operation not permitted"));
    // 잘못된 모드.
    for bad in [
        "chmod 999 a.txt",
        "chmod rwx a.txt",
        "chmod u+q a.txt",
        "chmod 7777 a.txt",
    ] {
        assert!(run(&mut s, bad).contains("invalid mode"), "{bad}");
    }
    assert!(run(&mut s, "chmod 644").contains("모드와 파일"));
    assert!(run(&mut s, "chmod 644 nope").contains("No such file"));
}

#[test]
fn group_permission_uses_supplementary_groups() {
    let mut s = session();
    assert_eq!(run(&mut s, "cat /srv/adm.txt"), "adm can read\n");
    assert!(run(&mut s, "cat /srv/private.txt").contains("Permission denied"));
    assert!(run(&mut s, "cat /srv/guest.txt").contains("Permission denied"));
}

#[test]
fn grep_head_tail_wc() {
    let mut s = session();
    assert_eq!(run(&mut s, "grep hello a.txt"), "hello\n");
    assert_eq!(run(&mut s, "grep -i hello a.txt"), "hello\nHello again\n");
    assert_eq!(
        run(&mut s, "grep -n -i hello a.txt"),
        "1:hello\n3:Hello again\n"
    );
    assert_eq!(
        run(&mut s, "grep -in hello a.txt"),
        "1:hello\n3:Hello again\n"
    );
    assert_eq!(run(&mut s, "grep -v hello a.txt"), "world\nHello again\n");
    assert_eq!(run(&mut s, "grep -vi hello a.txt"), "world\n");
    assert_eq!(run(&mut s, "grep wor a.txt docs/n.txt"), "a.txt:world\n");
    assert_eq!(
        run(&mut s, "grep -i foo a.txt docs/n.txt"),
        "docs/n.txt:Foo\ndocs/n.txt:foo\n"
    );
    assert_eq!(run(&mut s, "cat a.txt | grep world"), "world\n");
    assert_eq!(run(&mut s, "grep \"Hello again\" a.txt"), "Hello again\n");
    assert_eq!(run(&mut s, "grep zzz a.txt"), "");
    assert_eq!(run(&mut s, "grep zzz a.txt | wc -l"), "0\n");
    assert!(run(&mut s, "grep x nope").contains("No such file"));
    assert!(run(&mut s, "grep").contains("찾을 글자"));
    assert_eq!(run(&mut s, "grep -E 'h|w' a.txt"), "hello\nworld\n");
    assert!(run(&mut s, "grep x").contains("파일 이름"));

    assert_eq!(run(&mut s, "head -n 1 a.txt"), "hello\n");
    assert_eq!(run(&mut s, "head -1 a.txt"), "hello\n");
    assert_eq!(run(&mut s, "head -n2 a.txt"), "hello\nworld\n");
    assert_eq!(run(&mut s, "tail -n 1 a.txt"), "Hello again\n");
    assert_eq!(run(&mut s, "tail -2 a.txt"), "world\nHello again\n");
    assert_eq!(run(&mut s, "tail a.txt | wc -l"), "3\n");
    assert_eq!(run(&mut s, "head -n 0 a.txt"), "");
    assert_eq!(
        run(&mut s, "head -n 1 a.txt docs/n.txt"),
        "==> a.txt <==\nhello\n\n==> docs/n.txt <==\nFoo\n"
    );
    assert!(run(&mut s, "head -n x a.txt").contains("숫자"));

    assert_eq!(run(&mut s, "wc -l a.txt"), "3 a.txt\n");
    assert_eq!(run(&mut s, "wc -w a.txt"), "4 a.txt\n");
    assert_eq!(run(&mut s, "wc -c a.txt"), "24 a.txt\n");
    assert_eq!(run(&mut s, "wc a.txt"), " 3  4 24 a.txt\n");
    assert_eq!(run(&mut s, "cat a.txt | wc -l"), "3\n");
    assert_eq!(
        run(&mut s, "wc -l a.txt docs/n.txt"),
        " 3 a.txt\n 3 docs/n.txt\n 6 total\n"
    );
}

#[test]
fn grep_options() {
    let mut s = session();
    assert_eq!(run(&mut s, "grep -c hello a.txt"), "1\n");
    assert_eq!(run(&mut s, "grep -ci hello a.txt"), "2\n");
    assert_eq!(run(&mut s, "grep -c zzz a.txt"), "0\n");
    assert_eq!(
        run(&mut s, "grep -c wor a.txt docs/n.txt"),
        "a.txt:1\ndocs/n.txt:0\n"
    );
    run(&mut s, "grep -c hello a.txt > count.txt");
    assert_eq!(run(&mut s, "cat count.txt"), "1\n");
    assert_eq!(run(&mut s, "grep -w hell a.txt"), "");
    assert_eq!(run(&mut s, "grep -w again a.txt"), "Hello again\n");
    assert_eq!(run(&mut s, "grep -o l a.txt"), "l\nl\nl\nl\nl\n");
    assert_eq!(run(&mut s, "grep -oi HELLO a.txt"), "hello\nHello\n");
    assert_eq!(run(&mut s, "grep -l hello a.txt docs/n.txt"), "a.txt\n");
    assert_eq!(
        run(&mut s, "cat a.txt | grep -l hello"),
        "(standard input)\n"
    );
    assert_eq!(run(&mut s, "grep -h wor a.txt docs/n.txt"), "world\n");
    assert_eq!(run(&mut s, "grep -F world a.txt"), "world\n");
    assert_eq!(run(&mut s, "grep -r Foo docs"), "docs/n.txt:Foo\n");
    assert_eq!(run(&mut s, "grep -R Foo docs/n.txt"), "Foo\n");
    run(&mut s, "cd docs");
    assert_eq!(run(&mut s, "grep -r Foo"), "n.txt:Foo\n");
    assert_eq!(run(&mut s, "grep -r Foo ."), "./n.txt:Foo\n");
}

#[test]
fn ls_cat_echo_cd_options() {
    let mut s = session();
    run(&mut s, "mkdir -p t/sub");
    run(&mut s, "touch t/a t/sub/b");
    assert_eq!(run(&mut s, "ls -R t"), "t:\na\nsub\n\nt/sub:\nb\n");
    assert_eq!(run(&mut s, "ls -r t"), "sub\na\n");
    assert_eq!(run(&mut s, "ls -1 t"), "a\nsub\n");
    assert_eq!(run(&mut s, "ls -d t"), "t\n");
    assert!(run(&mut s, "ls -ld t").starts_with("drwx"));
    assert!(run(&mut s, "ls -lh t").contains("4.0K"));

    assert_eq!(run(&mut s, "echo hi | cat -n"), "     1\thi\n");
    assert!(run(&mut s, "cat -n a.txt").starts_with("     1\thello\n     2\t"));

    assert_eq!(run(&mut s, "echo -e 'a\\nb'"), "a\nb\n");
    assert_eq!(run(&mut s, "echo -ne 'a\\tb'"), "a\tb");
    assert_eq!(run(&mut s, "echo 'a\\nb'"), "a\\nb\n");

    assert!(run(&mut s, "cd -").contains("OLDPWD"));
    run(&mut s, "cd t");
    assert_eq!(run(&mut s, "cd -"), "/home/rookie\n");
    assert!(run(&mut s, "cd -").ends_with("/t\n"));
}

#[test]
fn file_command_options() {
    let mut s = session();
    assert_eq!(run(&mut s, "mkdir -v d"), "mkdir: created directory 'd'\n");
    assert!(run(&mut s, "mkdir -pv d/e/f").contains("d/e/f'"));
    run(&mut s, "touch -c nofile");
    assert!(run(&mut s, "cat nofile").contains("No such file"));

    run(&mut s, "echo old > x");
    run(&mut s, "echo new > y");
    assert!(run(&mut s, "cp -i y x").contains("덮어쓰지 않았어요"));
    run(&mut s, "cp -n y x");
    run(&mut s, "mv -n y x");
    assert_eq!(run(&mut s, "cat x y"), "old\nnew\n");
    assert!(run(&mut s, "mv -i y x").contains("덮어쓰지 않았어요"));
    assert_eq!(run(&mut s, "cp -iv y z"), "'y' -> 'z'\n");
    assert_eq!(run(&mut s, "cp -f y x"), "");
    assert_eq!(run(&mut s, "mv -v z d"), "renamed 'z' -> 'd/z'\n");
    assert!(run(&mut s, "cp -rv d d2").contains("'d/z' -> 'd2/z'\n"));

    assert!(run(&mut s, "rm -i x").contains("지우지 않았어요"));
    assert_eq!(run(&mut s, "cat x"), "new\n");
    assert_eq!(run(&mut s, "rm -if x"), "");
    assert!(run(&mut s, "rm -d d2").contains("Directory not empty"));
    run(&mut s, "mkdir empty");
    assert_eq!(run(&mut s, "rm -dv empty"), "removed directory 'empty'\n");
    assert!(run(&mut s, "rm -rv d2").ends_with("removed directory 'd2'\n"));

    run(&mut s, "chmod -R 700 d");
    assert!(run(&mut s, "ls -ld d/e/f").starts_with("drwx------"));
    assert_eq!(
        run(&mut s, "chmod -v 600 d/z"),
        "mode of 'd/z' changed from 0700 to 0600\n"
    );
    run(&mut s, "chmod -w d/z");
    assert!(run(&mut s, "ls -l d/z").starts_with("-r--------"));
}

#[test]
fn head_tail_wc_options_and_unsupported() {
    let mut s = session();
    assert_eq!(run(&mut s, "head -c 3 a.txt"), "hel");
    assert_eq!(run(&mut s, "tail -c 6 a.txt"), "again\n");
    assert_eq!(run(&mut s, "tail -n +3 a.txt"), "Hello again\n");
    assert_eq!(run(&mut s, "echo 가나 | wc -m"), "3\n");
    for line in [
        "grep -z x a.txt",
        "ls -i",
        "head -z a.txt",
        "chmod --reference=a a.txt",
        "sort -R a.txt",
    ] {
        let out = run(&mut s, line);
        assert!(out.contains("아직 지원하지 않는"), "{line}: {out}");
        assert!(out.contains("실수가 아니"), "{line}: {out}");
    }
}

#[test]
fn history_clear_help_and_unknown() {
    let mut s = session();
    run(&mut s, "pwd");
    run(&mut s, "nonsense");
    assert_eq!(
        run(&mut s, "history"),
        "    1  pwd\n    2  nonsense\n    3  history\n"
    );
    assert!(s.run("clear").clear);
    assert!(!s.run("pwd").clear);
    assert!(run(&mut s, "help").contains("chmod"));

    let u = run(&mut s, "foo");
    assert!(u.starts_with("bash: foo: command not found"));
    assert!(u.contains("help"));
    assert!(run(&mut s, "sl").contains("'ls'"));
    assert!(run(&mut s, "cta a.txt").contains("'cat'"));
    assert!(run(&mut s, "chmdo").contains("'chmod'"));
    let n = run(&mut s, "curl http://example.com");
    assert!(n.contains("네트워크"));
    assert!(!run(&mut s, "sudo ls").contains("'ls'을"));
    assert!(run(&mut s, "./run.sh").contains("No such file"));
    assert!(run(&mut s, "id nobody").contains("no such user"));
}

#[test]
fn limits_are_enforced() {
    let mut s = session();
    assert!(run(&mut s, &"a".repeat(1025)).contains("너무 길어요"));
    assert!(run(&mut s, &"a".repeat(1024)).contains("command not found"));
    assert!(run(&mut s, "echo a\u{1b}[2J").contains("제어 문자"));
    assert!(run(&mut s, "echo a\nls").contains("제어 문자"));
    assert!(run(&mut s, "cat a.txt | ".repeat(9).trim_end_matches("| ")).contains("8개"));
    assert!(run(&mut s, &format!("cd {}", "a/".repeat(40))).contains("Path too deep"));
    assert!(run(&mut s, &format!("touch {}", "x".repeat(300))).contains("File name too long"));
    // 기록은 상한까지만 보관한다.
    for i in 0..250 {
        run(&mut s, &format!("echo {i}"));
    }
    assert!(run(&mut s, "history").lines().count() <= 200);
}

#[test]
fn output_and_disk_are_capped() {
    let limits = Limits {
        max_output: 100,
        max_bytes: 400,
        max_nodes: 20,
        ..Limits::default()
    };
    let mut s = Session::new(&lab(), limits).unwrap();
    run(
        &mut s,
        "echo 0123456789012345678901234567890123456789 > big.txt",
    );
    for _ in 0..4 {
        run(&mut s, "cat big.txt >> big2.txt");
    }
    let out = run(&mut s, "cat big2.txt big2.txt big2.txt");
    assert!(out.len() < 100 + 100, "{}", out.len());
    assert!(out.contains("잘라") || out.contains("출력이 너무"));
    // 디스크가 가득 차면 쓰기가 실패하고 기존 내용은 남는다.
    let before = run(&mut s, "cat big.txt");
    let mut full = false;
    for _ in 0..20 {
        full |= run(&mut s, "cat big.txt >> big.txt").contains("No space left");
        full |= run(
            &mut s,
            "echo 0123456789012345678901234567890123456789 >> big.txt",
        )
        .contains("No space left");
    }
    assert!(full);
    assert!(run(&mut s, "cat big.txt").starts_with(before.trim_end()));
    // 파일 개수도 제한한다.
    let mut nodes_full = false;
    for i in 0..20 {
        nodes_full |= run(&mut s, &format!("touch f{i}")).contains("No space left");
    }
    assert!(nodes_full);
    // 초기 파일 정의가 한도를 넘으면 세션을 만들 수 없다.
    let tiny = Limits {
        max_nodes: 3,
        ..Limits::default()
    };
    assert!(Session::new(&lab(), tiny).is_err());
}

#[test]
fn sessions_are_isolated_and_reset_recreates() {
    let def = lab();
    let mut a = Session::new(&def, Limits::default()).unwrap();
    let mut b = Session::new(&def, Limits::default()).unwrap();
    run(&mut a, "rm a.txt");
    run(&mut a, "mkdir only-a");
    run(&mut a, "cd docs");
    assert!(run(&mut b, "ls").contains("a.txt"));
    assert!(!run(&mut b, "ls").contains("only-a"));
    assert_eq!(run(&mut b, "pwd"), "/home/rookie\n");
    assert_eq!(
        run(&mut b, "history"),
        "    1  ls\n    2  ls\n    3  pwd\n    4  history\n"
    );
    // 초기화 = 새 세션: 파일·위치·기록·목표·힌트가 모두 처음으로 돌아간다.
    run(&mut a, "mv n.txt a.txt");
    a.next_hint();
    let mut a = Session::new(&def, Limits::default()).unwrap();
    assert_eq!(run(&mut a, "ls"), "a.txt\ndocs\n");
    assert_eq!(a.goals(), [false; 3]);
    assert_eq!((a.hints_shown(), a.hints_total()), (0, 2));
}

#[test]
fn goals_are_sticky_and_hints_reveal_in_order() {
    let mut s = session();
    assert_eq!(s.goals(), [false, false, false]);
    run(&mut s, "cp a.txt docs/a.txt");
    assert_eq!(s.goals(), [true, false, false]);
    run(&mut s, "chmod 600 docs/a.txt");
    run(&mut s, "cat a.txt | grep -i hello");
    assert_eq!(s.goals(), [true, true, true]);
    assert!(s.is_complete());
    run(&mut s, "rm docs/a.txt");
    assert!(s.is_complete());
    assert_eq!(s.next_hint(), Some("첫째"));
    assert_eq!(s.next_hint(), Some("둘째"));
    assert_eq!(s.next_hint(), None);
    assert_eq!(s.hints_shown(), 2);
}

#[test]
fn ran_check_with_needs_whole_words_in_the_same_line() {
    let with = |groups: &[&[&str]]| {
        let mut d = lab();
        d.goals[2].check = Check::Ran {
            command: Some("echo".into()),
            arg: None,
            with: groups
                .iter()
                .map(|g| g.iter().map(|w| w.to_string()).collect())
                .collect(),
        };
        Session::new(&d, Limits::default()).unwrap()
    };
    // 낱말 전체가 같아야 한다(부분 일치 안 됨). 묶음 안에서는 하나면 되고, 묶음끼리는 모두 한 줄에 있어야 한다.
    let mut s = with(&[&["hello", "hi"], &["world"]]);
    run(&mut s, "echo hellox world");
    run(&mut s, "echo hello");
    run(&mut s, "echo world");
    assert!(!s.goals()[2]);
    run(&mut s, "echo HI world");
    assert!(s.goals()[2]);
    assert!(
        Session::new(
            &{
                let mut d = lab();
                d.goals[2].check = Check::Ran {
                    command: Some("echo".into()),
                    arg: None,
                    with: vec![vec![]],
                };
                d
            },
            Limits::default()
        )
        .is_err()
    );
}

#[test]
fn ran_check_ignores_failed_commands() {
    let mut s = session();
    run(&mut s, "grep -i hello nofile");
    assert!(!s.goals()[2]);
    run(&mut s, "echo hello | grep hello");
    assert!(s.goals()[2]);
}

#[test]
fn bad_definitions_are_rejected() {
    let check = |f: fn(&mut LabDef)| {
        let mut d = lab();
        f(&mut d);
        Session::new(&d, Limits::default())
            .err()
            .unwrap_or_else(|| panic!("거절되어야 함"))
            .0
    };
    assert!(check(|d| d.id = "Bad_Id".into()).contains("id"));
    assert!(check(|d| d.user = "nobody".into()).contains("user"));
    assert!(check(|d| d.cwd = "relative".into()).contains("절대"));
    assert!(check(|d| d.cwd = "/nope".into()).contains("cwd"));
    assert!(check(|d| d.goals.clear()).contains("목표"));
    assert!(check(|d| d.goals[1].id = d.goals[0].id.clone()).contains("중복"));
    assert!(check(|d| d.files[1].mode = Some("999".into())).contains("mode"));
    assert!(check(|d| d.files[1].owner = Some("ghost".into())).contains("owner"));
    assert!(check(|d| d.files[1].path = "/home/rookie/docs/n.txt".into()).contains("n.txt"));
    assert!(check(|d| d.files[1].path = "no-slash".into()).contains("no-slash"));
    assert!(check(|d| d.users[0].uid = 0).contains("사용자"));
    assert!(check(|d| d.users[0].groups = vec!["ghost".into()]).contains("ghost"));
    assert!(
        check(|d| d.goals[1].check = Check::Mode {
            path: "/a".into(),
            mode: "9".into()
        })
        .contains("mode")
    );
    assert!(
        check(|d| d.goals[2].check = Check::Ran {
            command: None,
            arg: None,
            with: vec![]
        })
        .contains("ran")
    );
    assert!(check(|d| d.hints = vec![" ".into()]).contains("힌트"));
}

#[test]
fn engine_source_has_no_host_access() {
    // 금지 토큰은 조각으로 이어 붙여 이 파일 자신이 검색에 걸리지 않게 한다.
    let banned = [
        concat!("std::", "process"),
        concat!("Command", "::new"),
        concat!("std::", "net"),
        concat!("std::", "fs"),
        concat!("std::", "env"),
        concat!("std::", "os"),
        concat!("reqw", "est"),
        concat!("Tcp", "Stream"),
        concat!("Udp", "Socket"),
        concat!("tok", "io"),
        concat!("File", "::open"),
        concat!("File", "::create"),
        concat!("libc", "::"),
        concat!("rus", "qlite"),
        concat!("TcpList", "ener"),
    ];
    let sources = [
        include_str!("lib.rs"),
        include_str!("cmds.rs"),
        include_str!("def.rs"),
        include_str!("glob.rs"),
        include_str!("lab.rs"),
        include_str!("parse.rs"),
        include_str!("session.rs"),
        include_str!("sql.rs"),
        include_str!("sqli.rs"),
        include_str!("vfs.rs"),
        include_str!("expand.rs"),
        include_str!("grep.rs"),
        include_str!("opts.rs"),
        include_str!("text.rs"),
        include_str!("../Cargo.toml"),
    ];
    for src in sources {
        for token in banned {
            assert!(!src.contains(token), "금지된 호스트 접근 코드: {token}");
        }
    }
}

#[test]
fn arbitrary_input_never_panics_or_escapes_limits() {
    let tokens = [
        "ls",
        "cd",
        "cat",
        "echo",
        "mkdir",
        "touch",
        "mv",
        "cp",
        "rm",
        "chmod",
        "grep",
        "head",
        "tail",
        "wc",
        "-r",
        "-rf",
        "-l",
        "-a",
        "-n",
        "-i",
        "-v",
        "|",
        ">",
        ">>",
        "'",
        "\"",
        "\\",
        "~",
        "..",
        ".",
        "/",
        "a",
        "docs",
        "a.txt",
        "/srv/locked",
        "한글",
        "\u{1F600}",
        "600",
        "u+x",
        "999",
        "-5",
        "--",
        "-",
        "*",
        "$",
        ";",
        "&&",
        "?",
        "for",
        "in",
        "do",
        "done",
        "if",
        "then",
        "fi",
        "while",
        "case",
        "esac",
        ";;",
        "(",
        ")",
        "{",
        "}",
        "f()",
        "$((",
        "))",
        "<<EOF",
        "${a:-",
        "${a%",
        "!",
        "ln",
        "-s",
        "alias",
        "x='x y'",
        "rmdir",
        "-u",
        " ",
        "  ",
    ];
    let mut seed = 0x2545_f491_u64;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize
    };
    let mut s = session();
    for _ in 0..4000 {
        let line: Vec<_> = (0..next() % 8)
            .map(|_| tokens[next() % tokens.len()])
            .collect();
        let out = s.run(&line.join(" "));
        assert!(out.text.len() < Limits::default().max_output + 200);
        // 끝나지 않은 줄은 이어 치기 프롬프트가 된다. Ctrl+C로 빠져나온다.
        if s.prompt() == "> " {
            s.run("\x03");
        }
        assert!(s.prompt().ends_with("$ "));
    }
}

#[test]
fn root_path_denied_guidance() {
    let mut def = lab();
    def.files.push(dir("/home/other", "755", "root", "root"));
    let mut s = Session::new(&def, Limits::default()).unwrap();
    let root = |out: String| {
        assert!(out.contains("Permission denied"), "{out}");
        crate::cmds::ROOT_DENIED.iter().any(|m| out.contains(m))
    };
    for cmd in [
        "cp a.txt /b",
        "mv a.txt /b",
        "touch /b",
        "mkdir /b",
        "echo x > /b",
    ] {
        assert!(root(run(&mut s, cmd)), "{cmd}");
    }
    // 더 깊은 경로, 상대 경로, 원본 때문에 난 권한 오류는 기존 안내.
    for cmd in [
        "cp a.txt /home/other/b",
        "mkdir -p /home/other/b/c",
        "touch ../../srv/new",
        "cp /srv/private.txt .",
        "cp /srv/private.txt /home/rookie/x",
        "mv /srv/adm.txt /home/rookie",
        "cat /srv/private.txt",
    ] {
        let out = run(&mut s, cmd);
        assert!(out.contains(crate::vfs::Errno::Acces.ko()), "{cmd}: {out}");
        assert!(!root(out), "{cmd}");
    }
}

#[test]
fn sort_uniq_cut() {
    let mut s = session();
    run(
        &mut s,
        "echo -e '10.0.0.2 /a\\n10.0.0.1 /b\\n10.0.0.2 /c\\n10.0.0.2 /d' > access.log",
    );
    assert_eq!(
        run(
            &mut s,
            "cut -d' ' -f1 access.log | sort | uniq -c | sort -rn"
        ),
        "      3 10.0.0.2\n      1 10.0.0.1\n"
    );
    assert_eq!(
        run(&mut s, "cut -d ' ' -f 1 access.log | uniq"),
        "10.0.0.2\n10.0.0.1\n10.0.0.2\n"
    );

    run(&mut s, "echo -e '9\\n10\\n-1\\nb\\nB\\n1.5' > n");
    assert_eq!(run(&mut s, "sort n"), "-1\n1.5\n10\n9\nB\nb\n");
    assert_eq!(run(&mut s, "sort -n n"), "-1\nB\nb\n1.5\n9\n10\n");
    assert_eq!(run(&mut s, "cat n | sort -n -r"), "10\n9\n1.5\nb\nB\n-1\n");
    assert_eq!(run(&mut s, "sort -r n | head -n 1"), "b\n");

    run(&mut s, "echo a:b:c:d > f");
    run(&mut s, "echo plain >> f");
    assert_eq!(run(&mut s, "cut -d: -f2 f"), "b\nplain\n");
    assert_eq!(run(&mut s, "cut -d : -f3,1 f"), "a:c\nplain\n");
    assert_eq!(run(&mut s, "cut -d: -f2-3 f"), "b:c\nplain\n");
    assert_eq!(run(&mut s, "cut -d: -f-2 f"), "a:b\nplain\n");
    assert_eq!(run(&mut s, "cut -d: -f3- f"), "c:d\nplain\n");
    assert_eq!(run(&mut s, "cut -d: -f9 f"), "\nplain\n");
    assert_eq!(run(&mut s, "echo -e 'x\\ty' | cut -f2"), "y\n");

    for (line, want) in [
        ("cut f", "you must specify"),
        ("cut -f0 f", "invalid field"),
        ("cut -f3-1 f", "invalid field"),
        ("cut -f- f", "invalid field"),
        ("cut -dab -f1 f", "single character"),
        ("cut -f", "requires an argument"),
        ("uniq n f g", "extra operand"),
        ("sort", "파일 이름"),
        ("sort n nope", "No such file"),
    ] {
        let out = run(&mut s, line);
        assert!(out.contains(want), "{line}: {out}");
    }
    assert!(!run(&mut s, "sort n nope").contains("10\n"));
}

#[test]
fn wildcards_expand_outside_quotes_only() {
    let mut s = session();
    assert_eq!(run(&mut s, "echo *"), "a.txt docs\n");
    assert_eq!(run(&mut s, "echo .h*"), ".hidden\n");
    assert_eq!(run(&mut s, "echo '*' \"a?\" \\*"), "* a? *\n");
    assert_eq!(
        run(&mut s, "echo ?.txt d*/n.t?t */"),
        "a.txt docs/n.txt docs/\n"
    );
    assert_eq!(run(&mut s, "echo ~/*.txt"), "/home/rookie/a.txt\n");
    assert_eq!(run(&mut s, "echo hi? *.md *.txt"), "hi? *.md a.txt\n");
    assert_eq!(run(&mut s, "echo hi? > f && cat f"), "hi?\n");
    // 맞는 파일이 없으면 bash처럼 글자 그대로 넘어간다.
    assert!(run(&mut s, "ls hi?").contains("cannot access 'hi?'"));
    let out = run(&mut s, "cat *.md > a.txt");
    assert!(out.contains("cat: *.md: No such file"), "{out}");
    assert_eq!(run(&mut s, "cat a.txt"), "");
    assert_eq!(run(&mut s, "cd docs && echo *.txt"), "n.txt\n");
}

#[test]
fn and_and_semicolon_follow_status() {
    let mut s = session();
    assert_eq!(run(&mut s, "echo a; echo b;"), "a\nb\n");
    assert_eq!(run(&mut s, "echo a && echo b"), "a\nb\n");
    let out = run(&mut s, "cat no && echo XX && echo YY; echo z");
    assert!(
        out.contains("No such file") && out.ends_with("z\n"),
        "{out}"
    );
    assert!(!out.contains("XX") && !out.contains("YY"), "{out}");
    let cleared = s.run("echo a; clear; echo b");
    assert!(cleared.clear);
    assert_eq!(cleared.text, "b\n");
}

#[test]
fn goals_are_graded_after_each_command_on_a_line() {
    let mut def = lab();
    def.goals = vec![
        goal(
            "there",
            Check::Cwd {
                path: "/home/rookie/docs".into(),
            },
        ),
        goal(
            "both",
            Check::All {
                checks: vec![
                    Check::Cwd {
                        path: "/home/rookie".into(),
                    },
                    Check::Ran {
                        command: Some("cat".into()),
                        arg: None,
                        with: vec![],
                    },
                ],
            },
        ),
    ];
    let mut s = Session::new(&def, Limits::default()).unwrap();
    // 앞 명령의 `ran`은 뒤 명령의 상태와 섞이지 않는다.
    run(&mut s, "cd docs; cat n.txt; cd ..");
    assert_eq!(s.goals(), [true, false]);
    assert_eq!(s.ran().collect::<Vec<_>>(), ["cd", "cat", "cd"]);
    run(&mut s, "pwd && cat a.txt");
    assert!(s.is_complete());
}

#[test]
fn sort_unique_rmdir_and_guidance() {
    let mut s = session();
    assert_eq!(run(&mut s, "echo -e 'b\\na\\nb' | sort -u"), "a\nb\n");
    assert_eq!(
        run(&mut s, "echo -e '2 x\\n1\\n2 a' | sort -nu"),
        "1\n2 x\n"
    );
    assert!(run(&mut s, "rmdir docs").contains("Directory not empty"));
    assert!(run(&mut s, "rmdir a.txt").contains("Not a directory"));
    assert_eq!(run(&mut s, "mkdir e && rmdir e && echo ok"), "ok\n");
    assert!(run(&mut s, "cat >> a.txt").contains("echo 글 >> a.txt"));
    assert!(run(&mut s, "cat > a.txt").contains("echo 글 > a.txt"));
    assert!(run(&mut s, "cat a.txt").contains("hello"));
    assert!(run(&mut s, "yes").contains("아직 없어요"));
    assert!(run(&mut s, "info ls").contains("man"));
    let help = run(&mut s, "help");
    for name in crate::cmds::COMMANDS {
        assert!(help.contains(name), "{name}");
        // echo는 bash처럼 --help도 그대로 출력한다.
        if *name != "echo" {
            assert!(crate::opts::help_of(name).is_some(), "man {name}");
        }
    }
}

#[test]
fn tab_completion() {
    let mut s = session();
    let c = |s: &Session, line: &str| {
        let c = s.complete(line);
        (c.insert, c.options)
    };
    let none = Vec::<String>::new();
    assert_eq!(c(&s, "who"), ("ami ".into(), none.clone()));
    assert_eq!(c(&s, "ls | gr"), ("ep ".into(), none.clone()));
    assert_eq!(c(&s, "pwd && mkd"), ("ir ".into(), none.clone()));
    assert_eq!(
        c(&s, "bas"),
        ("e".into(), vec!["base64".into(), "basename".into()])
    );
    assert_eq!(c(&s, ""), ("".into(), none.clone()));
    assert_eq!(c(&s, "cat a"), (".txt ".into(), none.clone()));
    assert_eq!(c(&s, "cat do"), ("cs/".into(), none.clone()));
    assert_eq!(c(&s, "cat ~/docs/n"), (".txt ".into(), none.clone()));
    assert_eq!(c(&s, "cat .h"), ("idden ".into(), none.clone()));
    assert_eq!(c(&s, "cat '.h"), ("idden' ".into(), none.clone()));
    assert_eq!(
        c(&s, "cat "),
        ("".into(), vec!["a.txt".into(), "docs/".into()])
    );
    assert_eq!(c(&s, "cat nope/"), ("".into(), none.clone()));
    run(&mut s, "touch 'my memo1' 'my memo2'");
    assert_eq!(
        c(&s, "cat my"),
        ("\\ memo".into(), vec!["my memo1".into(), "my memo2".into()])
    );
}

#[test]
fn ls_marks_only_listings_that_reach_the_screen() {
    let mut s = session();
    s.run("mkdir d && touch d/a d/b");
    assert_eq!(s.run("ls d").text, "a\nb\n");
    s.mark_listings();
    assert_eq!(s.run("ls d").text, "\x1da\x1fb\x1d\n");
    assert_eq!(s.run("for x in 1; do ls d; done").text, "\x1da\x1fb\x1d\n");
    for line in [
        "ls d | cat",
        "ls d > f; cat f",
        "ls -1 d",
        "x=$(ls d); echo \"$x\"",
        "for x in 1; do ls d; done | cat",
    ] {
        assert_eq!(s.run(line).text, "a\nb\n", "{line}");
    }
    assert!(!s.run("ls -l d").text.contains('\x1d'));
}

#[test]
fn sudo_runs_the_command_without_raising_privileges() {
    let both = |line: &str| {
        let (mut a, mut b) = (session(), session());
        let (plain, sudo) = (a.run(line), b.run(&format!("sudo {line}")));
        (plain, sudo)
    };
    for line in [
        "pwd",
        "cat a.txt",
        "ls -a",
        "wc -l < a.txt",
        "cat nope",
        "false",
    ] {
        let (plain, sudo) = both(line);
        assert_eq!(
            (plain.text, plain.failed),
            (sudo.text, sudo.failed),
            "{line}"
        );
    }
    let mut s = session();
    for line in [
        "sudo -u root -E -n -- whoami",
        "sudo -uroot whoami",
        "sudo --user=root whoami",
        "sudo X=1 sudo whoami",
        "echo x | sudo tee t >/dev/null && sudo whoami",
        "echo whoami | xargs sudo",
    ] {
        assert_eq!(run(&mut s, line), "rookie\n", "{line}");
    }

    let note = "관리자 권한을 주지 않아요";
    run(&mut s, "echo x > locked; chmod 000 locked");
    for line in [
        "sudo cat locked",
        "sudo echo y > locked",
        "sudo chown root a.txt",
        "sudo -i",
        "sudo -s",
        "sudo su",
        "sudo su -",
        "su",
        "sudo -l",
    ] {
        let out = s.run(line);
        assert!(
            out.failed && out.text.contains(note),
            "{line}\n{}",
            out.text
        );
    }
    // 파일·파이프로 가는 오류에는 안내를 붙이지 않는다.
    assert_eq!(
        run(&mut s, "sudo cat locked 2>&1 | cat"),
        "cat: locked: Permission denied\n"
    );
    assert!(run(&mut s, "sudo -l").starts_with("Sorry, user rookie may not run sudo on "));
    assert!(run(&mut s, "sudo").starts_with("usage: sudo -h"));
    assert!(run(&mut s, "sudo cd /tmp").starts_with("sudo: cd: command not found\n"));
    assert!(run(&mut s, "f() { echo hi; }; sudo f").contains("command not found"));
    assert_eq!(run(&mut s, "pwd"), "/home/rookie\n");
}

#[test]
fn tab_completes_the_command_after_sudo() {
    assert_eq!(session().complete("sudo whoa").insert, "mi ");
}
