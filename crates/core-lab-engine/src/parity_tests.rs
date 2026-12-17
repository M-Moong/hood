//! 실제 리눅스와 결과가 같은지(docs/LINUX_PARITY.md).
//! `SHELL`의 기대 출력은 진짜 bash(3.2)에서 뽑았다. `GNU`는 GNU coreutils·grep 문서 기준이다.
use crate::*;

/// `more`면 `GNU` 표에서 쓰는 파일도 둔다.
fn session(more: bool) -> Session {
    let mut def = crate::tests::lab();
    let file = |name: &str, content: &str| FileDef {
        path: format!("/home/rookie/{name}"),
        dir: false,
        content: content.into(),
        mode: None,
        owner: None,
        group: None,
    };
    def.files.retain(|f| !f.path.starts_with("/home/rookie/"));
    def.files.extend([
        file("a.txt", "hello\nworld\nHello again\n"),
        file("b.txt", "bee\n"),
    ]);
    if more {
        def.files.extend([
            file("n.csv", "b:2:x\na:10:y\nc:1:z\n"),
            file("s.txt", "1K\n2M\n512\n"),
            file("t.txt", "a\tb\n"),
            file("u.txt", "a\na\nb\nB\nc\n"),
        ]);
    }
    Session::new(&def, Limits::default()).unwrap()
}

const SHELL: &[(&str, &str)] = &[
    (
        r##"x=1; echo $x"##,
        r##"1
"##,
    ),
    (
        r##"x="a   b"; echo $x; echo "$x""##,
        r##"a b
a   b
"##,
    ),
    (
        r##"x=1; echo '$x' "\$x" \$x "${x}y" ${x}y"##,
        r##"$x $x $x 1y 1y
"##,
    ),
    (
        r##"cat nofile 2>/dev/null; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"echo {a,b}{1..3} {3..1} "{a,b}" x{,y} {a} {} a{b{c,d},e}"##,
        r##"a1 a2 a3 b1 b2 b3 3 2 1 {a,b} x xy {a} {} abc abd ae
"##,
    ),
    (
        r##"echo *.txt [ab]* [!a]*.txt *.zzz"##,
        r##"a.txt b.txt a.txt b.txt b.txt *.zzz
"##,
    ),
    (
        r##"z=*.txt; echo $z "$z""##,
        r##"a.txt b.txt *.txt
"##,
    ),
    (
        r##"echo $(printf 'a\n\nb\n\n')"##,
        r##"a b
"##,
    ),
    (
        r##"echo "$(printf 'a\n\nb\n\n')""##,
        r##"a

b
"##,
    ),
    (
        r##"echo `echo hi` "`echo 'a  b'`""##,
        r##"hi a  b
"##,
    ),
    (
        r##"echo a#b "#c" # d"##,
        r##"a#b #c
"##,
    ),
    (
        r##"echo a\ \ b "a\qb" "$" a$"##,
        r##"a  b a\qb $ a$
"##,
    ),
    (
        r##"x=$(cat nofile 2>/dev/null); echo $?"##,
        r##"1
"##,
    ),
    (
        r##"echo ok && echo $(cat nofile 2>/dev/null) $?"##,
        r##"ok
1
"##,
    ),
    (
        r##"cat nofile 2>&1 > o; cat o"##,
        r##"cat: nofile: No such file or directory
"##,
    ),
    (
        r##"cat nofile a.txt > o 2>&1; cat o"##,
        r##"cat: nofile: No such file or directory
hello
world
Hello again
"##,
    ),
    (
        r##"cat nofile 2>&1 | cat"##,
        r##"cat: nofile: No such file or directory
"##,
    ),
    (
        r##"cat nofile &> o; cat o"##,
        r##"cat: nofile: No such file or directory
"##,
    ),
    (
        r##"cat < a.txt"##,
        r##"hello
world
Hello again
"##,
    ),
    (
        r##"cat <<< "x  y""##,
        r##"x  y
"##,
    ),
    (
        r##"echo x >&2 | cat"##,
        r##"x
"##,
    ),
    (
        r##"> o; cat o; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"cat a.txt || echo no"##,
        r##"hello
world
Hello again
"##,
    ),
    (
        r##"cat nofile 2>/dev/null || echo no && echo yes"##,
        r##"no
yes
"##,
    ),
    (
        r##"cat nofile 2>/dev/null && echo no || echo other"##,
        r##"other
"##,
    ),
    (
        r##"x=a; x+=b; echo $x ${#x}"##,
        r##"ab 2
"##,
    ),
    (
        r##"echo -e 'a\tb\c'; echo end"##,
        r##"a	bend
"##,
    ),
    (
        r##"printf '%s-%s\n' a b c"##,
        r##"a-b
c-
"##,
    ),
    (
        r##"printf '%05d|%-4s|%.2f|%5s|\n' 42 ab 3.14159 r"##,
        r##"00042|ab  |3.14|    r|
"##,
    ),
    (
        r##"printf '%x %X %o %c %%\n' 255 255 8 hello"##,
        r##"ff FF 10 h %
"##,
    ),
    (
        r##"printf '%d\n' abc 2>/dev/null; echo $?"##,
        r##"0
1
"##,
    ),
    (r##"printf 'no newline'"##, r##"no newline"##),
    (
        r##"x=1; echo a | x=2; echo $x"##,
        r##"1
"##,
    ),
    (
        r##"A=1 echo [$A]"##,
        r##"[]
"##,
    ),
    (
        r##"y=""; printf '[%s]\n' $y a "$y" $(echo)"##,
        r##"[a]
[]
"##,
    ),
    (
        r##"x='a b'; export y=$x; echo "$y""##,
        r##"a b
"##,
    ),
    (
        r##"echo $'a\tb'"##,
        r##"a	b
"##,
    ),
    (
        r##"echo a |& cat"##,
        r##"a
"##,
    ),
];

/// 화면에만 덧붙는 우리말 안내 줄은 빼고 비교한다.
fn plain(text: &str) -> String {
    text.split_inclusive('\n')
        .filter(|l| !l.starts_with("  → "))
        .collect()
}

#[test]
fn shell_syntax_matches_bash() {
    for (line, want) in SHELL {
        assert_eq!(&plain(&session(false).run(line).text), want, "{line}");
    }
}

const GNU: &[(&str, &str)] = &[
    (
        r##"grep '^h' a.txt"##,
        r##"hello
"##,
    ),
    (
        r##"grep 'ld$' a.txt"##,
        r##"world
"##,
    ),
    (
        r##"grep 'h.*o' a.txt"##,
        r##"hello
"##,
    ),
    (
        r##"grep '[Hh]ello' a.txt"##,
        r##"hello
Hello again
"##,
    ),
    (
        r##"grep 'hello\|world' a.txt"##,
        r##"hello
world
"##,
    ),
    (
        r##"grep -E '^(hello|world)$' a.txt"##,
        r##"hello
world
"##,
    ),
    (
        r##"grep -P '^\w{5}$' a.txt"##,
        r##"hello
world
"##,
    ),
    (
        r##"grep -A1 world a.txt"##,
        r##"world
Hello again
"##,
    ),
    (
        r##"grep -B1 world a.txt"##,
        r##"hello
world
"##,
    ),
    (
        r##"grep -n -A1 hello a.txt"##,
        r##"1:hello
2-world
"##,
    ),
    (
        r##"grep -1 world a.txt"##,
        r##"hello
world
Hello again
"##,
    ),
    (
        r##"grep -n -e hello -e again a.txt"##,
        r##"1:hello
3:Hello again
"##,
    ),
    (
        r##"grep -A0 l a.txt b.txt"##,
        r##"a.txt:hello
a.txt:world
a.txt:Hello again
"##,
    ),
    (
        r##"grep -m1 -n l a.txt"##,
        r##"1:hello
"##,
    ),
    (
        r##"grep -q hello a.txt; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"grep zzz a.txt; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"grep -x world a.txt"##,
        r##"world
"##,
    ),
    (
        r##"grep bee a.txt b.txt"##,
        r##"b.txt:bee
"##,
    ),
    (
        r##"grep -L bee a.txt b.txt"##,
        r##"a.txt
"##,
    ),
    (
        r##"grep -s bee nofile; echo $?"##,
        r##"2
"##,
    ),
    (
        r##"grep '[' a.txt; echo $?"##,
        r##"grep: Unmatched [, [^, [:, [., or [=
2
"##,
    ),
    (
        r##"grep -r --include=*.csv 1 ."##,
        r##"./n.csv:a:10:y
./n.csv:c:1:z
"##,
    ),
    (
        r##"head -2 a.txt"##,
        r##"hello
world
"##,
    ),
    (
        r##"head -n -1 a.txt"##,
        r##"hello
world
"##,
    ),
    (
        r##"head --lines=1 a.txt"##,
        r##"hello
"##,
    ),
    (r##"head -c 5 a.txt"##, r##"hello"##),
    (
        r##"tail -n +2 a.txt"##,
        r##"world
Hello again
"##,
    ),
    (
        r##"head -n1 a.txt b.txt"##,
        r##"==> a.txt <==
hello

==> b.txt <==
bee
"##,
    ),
    (
        r##"head -qn1 a.txt b.txt"##,
        r##"hello
bee
"##,
    ),
    (
        r##"wc a.txt b.txt"##,
        r##" 3  4 24 a.txt
 1  1  4 b.txt
 4  5 28 total
"##,
    ),
    (
        r##"cat a.txt | wc"##,
        r##"      3       4      24
"##,
    ),
    (
        r##"wc < a.txt"##,
        r##" 3  4 24
"##,
    ),
    (
        r##"wc -l < a.txt"##,
        r##"3
"##,
    ),
    (
        r##"wc -L a.txt"##,
        r##"11 a.txt
"##,
    ),
    (
        r##"sort -t: -k2,2n n.csv"##,
        r##"c:1:z
b:2:x
a:10:y
"##,
    ),
    (
        r##"sort -t : -k2 -r n.csv"##,
        r##"b:2:x
c:1:z
a:10:y
"##,
    ),
    (
        r##"sort -t: -k2,2nr n.csv"##,
        r##"a:10:y
b:2:x
c:1:z
"##,
    ),
    (
        r##"sort -h s.txt"##,
        r##"512
1K
2M
"##,
    ),
    (
        r##"sort -f u.txt"##,
        r##"a
a
B
b
c
"##,
    ),
    (
        r##"sort -fu u.txt"##,
        r##"a
b
c
"##,
    ),
    (
        r##"sort -o out u.txt; cat out"##,
        r##"B
a
a
b
c
"##,
    ),
    (
        r##"echo -e '1.10\n1.9\n1.2' | sort -V"##,
        r##"1.2
1.9
1.10
"##,
    ),
    (
        r##"echo -e 'x 10\ny 9' | sort -k2 -n"##,
        r##"y 9
x 10
"##,
    ),
    (
        r##"uniq -d u.txt"##,
        r##"a
"##,
    ),
    (
        r##"uniq -u u.txt"##,
        r##"b
B
c
"##,
    ),
    (
        r##"uniq -ic u.txt"##,
        r##"      2 a
      2 b
      1 c
"##,
    ),
    (
        r##"uniq u.txt out; cat out"##,
        r##"a
b
B
c
"##,
    ),
    (
        r##"cut -c1-3 a.txt"##,
        r##"hel
wor
Hel
"##,
    ),
    (
        r##"cut -c2- b.txt"##,
        r##"ee
"##,
    ),
    (
        r##"cut -d: -f1,3 n.csv"##,
        r##"b:x
a:y
c:z
"##,
    ),
    (
        r##"cut -d: -f2 --complement n.csv"##,
        r##"b:x
a:y
c:z
"##,
    ),
    (
        r##"cut -d: -f1,2 --output-delimiter=' ' n.csv"##,
        r##"b 2
a 10
c 1
"##,
    ),
    (
        r##"cat -A t.txt"##,
        r##"a^Ib$
"##,
    ),
    (
        r##"cat -n a.txt b.txt"##,
        r##"     1	hello
     2	world
     3	Hello again
     4	bee
"##,
    ),
    (
        r##"echo z | cat b.txt -"##,
        r##"bee
z
"##,
    ),
    (
        r##"touch t.txt; ls -t a.txt b.txt t.txt"##,
        r##"t.txt
a.txt
b.txt
"##,
    ),
    (
        r##"ls -S b.txt a.txt"##,
        r##"a.txt
b.txt
"##,
    ),
    (
        r##"ls -1r a.txt b.txt"##,
        r##"b.txt
a.txt
"##,
    ),
    (
        r##"mkdir d; touch d/x; chmod +x d/x; ls -F d; ls -dF d"##,
        r##"x*
d/
"##,
    ),
    (
        r##"ls nofile; echo $?"##,
        r##"ls: cannot access 'nofile': No such file or directory
2
"##,
    ),
    (
        r##"head nofile; echo $?"##,
        r##"head: cannot open 'nofile' for reading: No such file or directory
1
"##,
    ),
    (
        r##"cp nofile x; echo $?"##,
        r##"cp: cannot stat 'nofile': No such file or directory
1
"##,
    ),
    (
        r##"rm; echo $?"##,
        r##"rm: missing operand
1
"##,
    ),
    (
        r##"cat a.txt/; echo $?"##,
        r##"cat: a.txt/: Not a directory
1
"##,
    ),
    (
        r##"frobnicate; echo $?"##,
        r##"bash: frobnicate: command not found
127
"##,
    ),
    (
        r##"mkdir -p x/y/z && rmdir -p x/y/z && ls x; echo $?"##,
        r##"ls: cannot access 'x': No such file or directory
2
"##,
    ),
    (
        r##"mkdir -p d e; cp a.txt d; cp -a d/. e; ls e"##,
        r##"a.txt
"##,
    ),
    (
        r##"mkdir -p d/s e/d/s; touch d/s/f; cp -r d e; ls e/d/s"##,
        r##"f
"##,
    ),
    (
        r##"echo hi > /dev/null; echo $?; cat /dev/null | wc -l"##,
        r##"0
0
"##,
    ),
    (
        r##"/bin/cat b.txt"##,
        r##"bee
"##,
    ),
    (
        r##"id -un; id -u"##,
        r##"rookie
1000
"##,
    ),
];

#[test]
fn command_options_match_gnu() {
    for (line, want) in GNU {
        assert_eq!(&plain(&session(true).run(line).text), want, "{line}");
    }
}

#[test]
fn history_expansion() {
    let mut s = session(true);
    let mut run = |line: &str| s.run(line).text;
    run("echo one");
    assert_eq!(run("!!"), "echo one\none\n");
    run("cat b.txt");
    assert_eq!(run("echo !$"), "echo b.txt\nb.txt\n");
    assert_eq!(run("!cat"), "cat b.txt\nbee\n");
    assert_eq!(run("!1"), "echo one\none\n");
    assert_eq!(run("echo \"hi!\" 'x!!' a!"), "hi! x!! a!\n");
    assert_eq!(run("echo a!;echo b # !!"), "a!\nb\n");
    assert!(run("!nothing").contains("event not found"));
    assert!(run("history").contains("echo b.txt\n"));
    run("history -c");
    assert_eq!(run("history"), "    1  history\n");
}

/// 새 문법으로 읽지 않고 목표를 채우거나, 읽었는데 안 채워지면 안 된다.
#[test]
fn ran_goals_follow_what_really_ran() {
    let graded = |line: &str| {
        let mut def = crate::tests::lab();
        def.goals = vec![GoalDef {
            id: "read".into(),
            text: "read".into(),
            check: Check::Ran {
                command: Some("cat".into()),
                arg: Some("a.txt".into()),
            },
        }];
        let mut s = Session::new(&def, Limits::default()).unwrap();
        s.run(line);
        s.is_complete()
    };
    for line in [
        "cat a.txt",
        "cat < a.txt",
        "cat a.tx?",
        "f=a.txt; cat $f",
        "echo $(cat a.txt)",
    ] {
        assert!(graded(line), "{line}");
    }
    for line in [
        "cat --help a.txt",
        "cat nofile # a.txt",
        "false || echo cat a.txt",
        "cat nofile && cat a.txt",
        "cat docs/n.txt || cat a.txt; cat no && cat a.txt",
        "echo '$(cat a.txt)'",
    ] {
        assert!(!graded(line), "{line}");
    }
}

#[test]
fn expansion_and_nesting_are_capped() {
    let started = std::time::Instant::now();
    let mut s = session(true);
    let max = Limits::default().max_output + 200;
    for _ in 0..40 {
        assert!(s.run("x=x$x$x").text.len() < max);
    }
    s.run(&format!("echo {} > big", "y".repeat(900)));
    let many = |part: &str, times: usize| format!("echo {}", part.repeat(times));
    for (line, want) in [
        ("echo {1..999999999}".to_string(), "너무 많아요"),
        (many("{a,b}", 30), "너무 많아요"),
        (many("$x ", 300), "Argument list too long"),
        (many("$(cat big) ", 40), "너무 많아요"),
        (many("$(", 12) + &")".repeat(12), "너무 깊게"),
        (many("*/../", 40) + "*", ""),
        ("grep -E '(a{1000}){1000}' big".to_string(), "Invalid"),
    ] {
        let out = s.run(&line).text;
        assert!(
            out.len() < max && out.contains(want),
            "{line}: {}",
            out.len()
        );
    }
    assert!(started.elapsed().as_secs() < 20);
}
