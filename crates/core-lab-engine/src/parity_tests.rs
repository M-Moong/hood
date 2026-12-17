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
        r##"grep: Invalid regular expression
2
"##,
    ),
    (
        r##"grep '[a' a.txt; echo $?"##,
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
Try 'rm --help' for more information.
1
"##,
    ),
    (
        r##"cp a.txt; echo $?"##,
        r##"cp: missing destination file operand after 'a.txt'
Try 'cp --help' for more information.
1
"##,
    ),
    (
        r##"chmod 7; echo $?"##,
        r##"chmod: missing operand after ‘7’
Try 'chmod --help' for more information.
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
        r##"sort a.txt > a.txt; wc -c a.txt"##,
        r##"0 a.txt
"##,
    ),
    (
        r##"tr a-z A-Z < a.txt > a.txt; wc -c a.txt"##,
        r##"0 a.txt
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

/// 2단계 명령. 기대 출력은 ubuntu 24.04(bash 5.2, GNU coreutils 9.4·sed 4.9·findutils 4.9, mawk 1.3.4)에서 뽑았다.
const TOOLS: &[(&str, &str)] = &[
    (
        r##"find . | sort"##,
        r##".
./a.txt
./b.txt
./n.csv
./s.txt
./t.txt
./u.txt
"##,
    ),
    (
        r##"find . -name '*.txt' | sort"##,
        r##"./a.txt
./b.txt
./s.txt
./t.txt
./u.txt
"##,
    ),
    (
        r##"find . -iname 'A.TXT'"##,
        r##"./a.txt
"##,
    ),
    (
        r##"mkdir d; touch d/x.log; find . -type d | sort"##,
        r##".
./d
"##,
    ),
    (
        r##"find . -type f -name '*.csv'"##,
        r##"./n.csv
"##,
    ),
    (
        r##"find . -type f -size +10c | sort"##,
        r##"./a.txt
./n.csv
"##,
    ),
    (
        r##"find . -type f -size -10c | sort"##,
        r##"./b.txt
./t.txt
"##,
    ),
    (
        r##"find . -type f -size 1k | sort"##,
        r##"./a.txt
./b.txt
./n.csv
./s.txt
./t.txt
./u.txt
"##,
    ),
    (
        r##"chmod 666 b.txt; find . -type f -perm -o+w"##,
        r##"./b.txt
"##,
    ),
    (
        r##"chmod 600 b.txt; find . -perm 600"##,
        r##"./b.txt
"##,
    ),
    (
        r##"chmod 700 b.txt; find . -type f -perm /111"##,
        r##"./b.txt
"##,
    ),
    (
        r##"find . -type f -user rookie -name 'a*'"##,
        r##"./a.txt
"##,
    ),
    (
        r##"find /home/rookie -maxdepth 1 -name 'b*'"##,
        r##"/home/rookie/b.txt
"##,
    ),
    (
        r##"mkdir -p d/e; touch d/e/deep; find . -maxdepth 2 -name 'de*' | sort"##,
        r##""##,
    ),
    (
        r##"find . -type f -not -name '*.txt' | sort"##,
        r##"./n.csv
"##,
    ),
    (
        r##"find . -type f ! -name '*.txt' | sort"##,
        r##"./n.csv
"##,
    ),
    (
        r##"find . -name a.txt -o -name b.txt | sort"##,
        r##"./a.txt
./b.txt
"##,
    ),
    (
        r##"find . \( -name 'a.*' -o -name 'b.*' \) -type f | sort"##,
        r##"./a.txt
./b.txt
"##,
    ),
    (
        r##"find . -name b.txt -exec cat {} \;"##,
        r##"bee
"##,
    ),
    (
        r##"find . -name '[ab].txt' -exec echo got {} \; | sort"##,
        r##"got ./a.txt
got ./b.txt
"##,
    ),
    (
        r##"find . -name b.txt -exec echo all {} +"##,
        r##"all ./b.txt
"##,
    ),
    (
        r##"find . -name b.txt -exec grep -q bee {} \; -print"##,
        r##"./b.txt
"##,
    ),
    (
        r##"find . -name b.txt -exec grep -q zzz {} \; -print; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"find . -name b.txt -delete; ls b.txt; echo $?"##,
        r##"ls: cannot access 'b.txt': No such file or directory
2
"##,
    ),
    (
        r##"mkdir -p d/e; touch d/e/f; find d -delete; ls d; echo $?"##,
        r##"ls: cannot access 'd': No such file or directory
2
"##,
    ),
    (
        r##"mkdir d; touch d/f; find d -name d -delete; echo $?"##,
        r##"find: cannot delete ‘d’: Directory not empty
1
"##,
    ),
    (
        r##"touch empty; find . -type f -empty"##,
        r##"./empty
"##,
    ),
    (
        r##"find nofile; echo $?"##,
        r##"find: ‘nofile’: No such file or directory
1
"##,
    ),
    (
        r##"find a.txt b.txt"##,
        r##"a.txt
b.txt
"##,
    ),
    (
        r##"mkdir d; touch d/x; find d/ -name x"##,
        r##"d/x
"##,
    ),
    (
        r##"find . -name; echo $?"##,
        r##"find: missing argument to `-name'
1
"##,
    ),
    (
        r##"find . -bogus; echo $?"##,
        r##"find: unknown predicate `-bogus'
1
"##,
    ),
    (
        r##"echo hello | tr a-z A-Z"##,
        r##"HELLO
"##,
    ),
    (
        r##"tr '[:upper:]' '[:lower:]' < a.txt"##,
        r##"hello
world
hello again
"##,
    ),
    (
        r##"echo a1b2 | tr -d 0-9"##,
        r##"ab
"##,
    ),
    (
        r##"echo 'a    b  c' | tr -s ' '"##,
        r##"a b c
"##,
    ),
    (
        r##"echo abc123 | tr -cd '0-9\n'"##,
        r##"123
"##,
    ),
    (
        r##"echo 'a,b c' | tr -c 'a-z\n' _"##,
        r##"a_b_c
"##,
    ),
    (
        r##"echo aabbcc | tr -s a-z A-Z"##,
        r##"ABC
"##,
    ),
    (
        r##"echo a:b:c | tr : '\n'"##,
        r##"a
b
c
"##,
    ),
    (
        r##"echo abcd | tr abcd x"##,
        r##"xxxx
"##,
    ),
    (
        r##"echo xx--yy | tr -ds x -"##,
        r##"-yy
"##,
    ),
    (r##"tr -d '\n' < a.txt"##, r##"helloworldHello again"##),
    (
        r##"echo hi | tr; echo $?"##,
        r##"tr: missing operand
Try 'tr --help' for more information.
1
"##,
    ),
    (
        r##"echo hi | tr a; echo $?"##,
        r##"tr: missing operand after ‘a’
Two strings must be given when translating.
Try 'tr --help' for more information.
1
"##,
    ),
    (
        r##"echo hi | tee out; cat out"##,
        r##"hi
hi
"##,
    ),
    (
        r##"echo one | tee o; echo two | tee -a o; cat o"##,
        r##"one
two
one
two
"##,
    ),
    (
        r##"echo x | tee o1 o2; cat o1 o2"##,
        r##"x
x
x
"##,
    ),
    (
        r##"echo x | tee /srv/nope; echo $?"##,
        r##"tee: /srv/nope: Permission denied
x
1
"##,
    ),
    (
        r##"echo a b c | xargs"##,
        r##"a b c
"##,
    ),
    (
        r##"echo a b c | xargs -n 1"##,
        r##"a
b
c
"##,
    ),
    (
        r##"echo a b c | xargs -n2 echo pair"##,
        r##"pair a b
pair c
"##,
    ),
    (
        r##"printf 'a.txt\nb.txt\n' | xargs cat"##,
        r##"hello
world
Hello again
bee
"##,
    ),
    (
        r##"printf 'a.txt\nb.txt\n' | xargs -I {} echo file: {}"##,
        r##"file: a.txt
file: b.txt
"##,
    ),
    (
        r##"printf 'a b\nc\n' | xargs -I% echo '<%>'"##,
        r##"<a b>
<c>
"##,
    ),
    (
        r##"echo | xargs echo empty"##,
        r##"empty
"##,
    ),
    (
        r##"echo -n '' | xargs -r echo none; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"echo nofile | xargs cat; echo $?"##,
        r##"cat: nofile: No such file or directory
123
"##,
    ),
    (
        r##"echo x | xargs nosuchcmd; echo $?"##,
        r##"xargs: nosuchcmd: No such file or directory
127
"##,
    ),
    (
        r##"find . -name b.txt | xargs grep bee"##,
        r##"bee
"##,
    ),
    (
        r##"echo "it's" | xargs; echo $?"##,
        r##"xargs: unmatched single quote; by default quotes are special to xargs unless you use the -0 option
1
"##,
    ),
    (
        r##"true; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"false; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"false || true; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"rm nofile 2>/dev/null || true; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"[ -f a.txt ] && echo yes"##,
        r##"yes
"##,
    ),
    (
        r##"[ -d a.txt ] || echo no"##,
        r##"no
"##,
    ),
    (
        r##"test -e nofile; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"[ -s a.txt ]; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"touch e; [ -s e ]; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"[ -r a.txt ] && [ -w a.txt ] && [ ! -x a.txt ] && echo rw"##,
        r##"rw
"##,
    ),
    (
        r##"x=5; [ $x -gt 3 ] && echo big"##,
        r##"big
"##,
    ),
    (
        r##"[ abc = abc ]; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"[ abc != abc ]; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"[ -z "" ]; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"[ -n "$nope" ]; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"[ 3 -eq three ]; echo $?"##,
        r##"bash: [: three: integer expression expected
2
"##,
    ),
    (
        r##"[ -f a.txt; echo $?"##,
        r##"bash: [: missing `]'
2
"##,
    ),
    (
        r##"test; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"test hello; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"[ -f a.txt -a -f b.txt ]; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"[ -f zz -o -f b.txt ]; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"[ a b ]; echo $?"##,
        r##"bash: [: a: unary operator expected
2
"##,
    ),
    (
        r##"[ a b c ]; echo $?"##,
        r##"bash: [: b: binary operator expected
2
"##,
    ),
    (
        r##"[ ! ]; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"[ -f ]; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"[ \( 1 -lt 2 \) ]; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"sed 's/l/L/' a.txt"##,
        r##"heLlo
worLd
HeLlo again
"##,
    ),
    (
        r##"sed 's/l/L/g' a.txt"##,
        r##"heLLo
worLd
HeLLo again
"##,
    ),
    (
        r##"sed 's/l/L/2' a.txt"##,
        r##"helLo
world
HelLo again
"##,
    ),
    (
        r##"sed 's/hello/bye/i' a.txt"##,
        r##"bye
world
bye again
"##,
    ),
    (
        r##"sed -n '2p' a.txt"##,
        r##"world
"##,
    ),
    (
        r##"sed -n '2,3p' a.txt"##,
        r##"world
Hello again
"##,
    ),
    (
        r##"sed -n '$p' a.txt"##,
        r##"Hello again
"##,
    ),
    (
        r##"sed '2d' a.txt"##,
        r##"hello
Hello again
"##,
    ),
    (
        r##"sed '1,2d' a.txt"##,
        r##"Hello again
"##,
    ),
    (
        r##"sed '/world/d' a.txt"##,
        r##"hello
Hello again
"##,
    ),
    (
        r##"sed -n '/ell/p' a.txt"##,
        r##"hello
Hello again
"##,
    ),
    (
        r##"sed -n '/world/,$p' a.txt"##,
        r##"world
Hello again
"##,
    ),
    (
        r##"sed -E 's/(hel)(lo)/\2\1/' a.txt"##,
        r##"lohel
world
Hello again
"##,
    ),
    (
        r##"sed 's/\(hel\)lo/\1p/' a.txt"##,
        r##"help
world
Hello again
"##,
    ),
    (
        r##"sed 's/o/[&]/g' a.txt"##,
        r##"hell[o]
w[o]rld
Hell[o] again
"##,
    ),
    (
        r##"sed 's|hello|a/b|' a.txt"##,
        r##"a/b
world
Hello again
"##,
    ),
    (
        r##"sed -e 's/hello/A/' -e 's/world/B/' a.txt"##,
        r##"A
B
Hello again
"##,
    ),
    (
        r##"sed 's/hello/A/; s/world/B/' a.txt"##,
        r##"A
B
Hello again
"##,
    ),
    (
        r##"cp a.txt c; sed -i 's/world/earth/' c; cat c"##,
        r##"hello
earth
Hello again
"##,
    ),
    (
        r##"cp a.txt c; sed -i.bak 's/world/earth/' c; cat c c.bak"##,
        r##"hello
earth
Hello again
hello
world
Hello again
"##,
    ),
    (
        r##"sed '2q' a.txt"##,
        r##"hello
world
"##,
    ),
    (
        r##"sed '2!d' a.txt"##,
        r##"world
"##,
    ),
    (
        r##"sed -n '/Hello/!p' a.txt"##,
        r##"hello
world
"##,
    ),
    (
        r##"cat a.txt | sed 's/ /_/g'"##,
        r##"hello
world
Hello_again
"##,
    ),
    (
        r##"sed -n '1p' a.txt b.txt"##,
        r##"hello
"##,
    ),
    (
        r##"sed -n '$p' a.txt b.txt"##,
        r##"bee
"##,
    ),
    (
        r##"sed 's/x' a.txt; echo $?"##,
        r##"sed: -e expression #1, char 3: unterminated `s' command
1
"##,
    ),
    (
        r##"sed 'k' a.txt; echo $?"##,
        r##"sed: -e expression #1, char 1: unknown command: `k'
1
"##,
    ),
    (
        r##"sed -n p nofile; echo $?"##,
        r##"sed: can't read nofile: No such file or directory
2
"##,
    ),
    (
        r##"sed -E 's/[0-9]+/N/g' s.txt"##,
        r##"NK
NM
N
"##,
    ),
    (
        r##"sed 's/$/!/' b.txt"##,
        r##"bee!
"##,
    ),
    (
        r##"sed 's/^/> /' b.txt"##,
        r##"> bee
"##,
    ),
    (
        r##"echo 'a b' | sed 's/ /\n/'"##,
        r##"a
b
"##,
    ),
    (
        r##"sed -n '3,1p' a.txt"##,
        r##"Hello again
"##,
    ),
    (r##"printf x | sed 's/x/y/'"##, r##"y"##),
    (
        r##"echo abc | sed 's/x*/-/g'"##,
        r##"-a-b-c-
"##,
    ),
    (
        r##"sed -ne '/o/p' b.txt a.txt"##,
        r##"hello
world
Hello again
"##,
    ),
    (
        r##"awk '{print $1}' a.txt"##,
        r##"hello
world
Hello
"##,
    ),
    (
        r##"awk '{print $2}' a.txt"##,
        r##"

again
"##,
    ),
    (
        r##"awk -F: '{print $2}' n.csv"##,
        r##"2
10
1
"##,
    ),
    (
        r##"awk -F: '{print $3, $1}' n.csv"##,
        r##"x b
y a
z c
"##,
    ),
    (
        r##"awk -F : '$2 > 1' n.csv"##,
        r##"b:2:x
a:10:y
"##,
    ),
    (
        r##"awk -F: '$2 > 5 {print $1}' n.csv"##,
        r##"a
"##,
    ),
    (
        r##"awk '/ell/' a.txt"##,
        r##"hello
Hello again
"##,
    ),
    (
        r##"awk '/ell/ {print NR}' a.txt"##,
        r##"1
3
"##,
    ),
    (
        r##"awk '$1 == "world"' a.txt"##,
        r##"world
"##,
    ),
    (
        r##"awk '$1 ~ /^H/' a.txt"##,
        r##"Hello again
"##,
    ),
    (
        r##"awk '$1 !~ /^H/' a.txt"##,
        r##"hello
world
"##,
    ),
    (
        r##"awk 'NR == 2' a.txt"##,
        r##"world
"##,
    ),
    (
        r##"awk 'NR >= 2 {print NR, $0}' a.txt"##,
        r##"2 world
3 Hello again
"##,
    ),
    (
        r##"awk '{print NF}' a.txt"##,
        r##"1
1
2
"##,
    ),
    (
        r##"awk '{print $NF}' a.txt"##,
        r##"hello
world
again
"##,
    ),
    (
        r##"awk 'END {print NR}' a.txt"##,
        r##"3
"##,
    ),
    (
        r##"awk 'BEGIN {print "start"} {print} END {print "end"}' b.txt"##,
        r##"start
bee
end
"##,
    ),
    (
        r##"awk -F: '{s += $2} END {print s}' n.csv"##,
        r##"13
"##,
    ),
    (
        r##"awk -F: '{s += $2} END {print s / NR}' n.csv"##,
        r##"4.33333
"##,
    ),
    (
        r##"awk '{n[$1]++} END {for (k in n) print k, n[k]}' u.txt | sort"##,
        r##"B 1
a 2
b 1
c 1
"##,
    ),
    (
        r##"awk -F: '{printf "%-3s|%5d\n", $1, $2}' n.csv"##,
        r##"b  |    2
a  |   10
c  |    1
"##,
    ),
    (
        r##"awk 'BEGIN {printf "%.2f %s\n", 3.14159, "pi"}'"##,
        r##"3.14 pi
"##,
    ),
    (
        r##"awk 'BEGIN {print 7/2, 2^10, 10 % 3}'"##,
        r##"3.5 1024 1
"##,
    ),
    (
        r##"awk -v who=rookie 'BEGIN {print "hi " who}'"##,
        r##"hi rookie
"##,
    ),
    (
        r##"awk -F: 'BEGIN {OFS="-"} {print $1, $2}' n.csv"##,
        r##"b-2
a-10
c-1
"##,
    ),
    (
        r##"awk '{$1 = "X"; print}' a.txt"##,
        r##"X
X
X again
"##,
    ),
    (
        r##"awk '{print toupper($1)}' a.txt"##,
        r##"HELLO
WORLD
HELLO
"##,
    ),
    (
        r##"awk 'length($0) > 5' a.txt"##,
        r##"Hello again
"##,
    ),
    (
        r##"awk '{print substr($1, 2, 3), index($0, "l")}' a.txt"##,
        r##"ell 3
orl 4
ell 3
"##,
    ),
    (
        r##"awk 'BEGIN {n = split("a,b,c", p, ","); print n, p[2]}'"##,
        r##"3 b
"##,
    ),
    (
        r##"awk 'BEGIN {for (i = 1; i <= 3; i++) printf "%d ", i; print ""}'"##,
        r##"1 2 3 
"##,
    ),
    (
        r##"awk '{if (NF > 1) print "many"; else print "one"}' a.txt"##,
        r##"one
one
many
"##,
    ),
    (
        r##"echo '10 9' | awk '{print ($1 > $2) ? "big" : "small"}'"##,
        r##"big
"##,
    ),
    (
        r##"awk 'NR==1 {next} {print}' a.txt"##,
        r##"world
Hello again
"##,
    ),
    (
        r##"awk 'NR==2 {exit} {print}' a.txt"##,
        r##"hello
"##,
    ),
    (
        r##"awk 'BEGIN {exit 3}'; echo $?"##,
        r##"3
"##,
    ),
    (
        r##"awk '/world/,/again/' a.txt"##,
        r##"world
Hello again
"##,
    ),
    (
        r##"awk '!seen[$0]++' u.txt"##,
        r##"a
b
B
c
"##,
    ),
    (
        r##"awk 'BEGIN {print int(3.9), length("abc")}'"##,
        r##"3 3
"##,
    ),
    (
        r##"echo 'a  b' | awk -F' ' '{print $2}'"##,
        r##"b
"##,
    ),
    (
        r##"printf 'a\tb\n' | awk -F'\t' '{print $2}'"##,
        r##"b
"##,
    ),
    (
        r##"echo a1b22c | awk -F'[0-9]+' '{print $2}'"##,
        r##"b
"##,
    ),
    (
        r##"awk 'BEGIN {print 1 + "2x", "10" + 0, 0.1 + 0.2}'"##,
        r##"3 10 0.3
"##,
    ),
    (
        r##"awk '{ count++ }; END { print count " lines" }' a.txt"##,
        r##"3 lines
"##,
    ),
    (
        r##"cat a.txt | more"##,
        r##"hello
world
Hello again
"##,
    ),
];

/// 범위 밖은 조용히 틀리지 않고 안내하고, 반복·출력에는 상한이 있다.
#[test]
fn stage_two_refuses_and_stops() {
    let started = std::time::Instant::now();
    let deep = format!(
        "awk 'BEGIN {{print {}1{}}}'",
        "(".repeat(400),
        ")".repeat(400)
    );
    for (line, want) in [
        ("awk 'BEGIN {system(\"ls\")}'", "system()은 지원하지 않아요"),
        ("awk '{print | \"sh\"}' a.txt", "아직 지원하지 않아요"),
        ("awk '{print > \"x\"}' a.txt", "아직 지원하지 않아요"),
        ("awk '{\"ls\" | getline x}' a.txt", "syntax error"),
        ("awk '{gsub(/l/, \"L\")}' a.txt", "gsub"),
        ("awk 'BEGIN {while (1) {}}'", "while"),
        ("awk 'BEGIN {for (;;) {}}'", "너무 오래"),
        (
            "awk 'BEGIN {s = \"x\"; for (i = 0; i < 40; i++) s = s s}'",
            "너무 길어",
        ),
        (
            "awk 'BEGIN {for (i = 0; i < 999999; i++) a[i] = i}'",
            "배열이 너무",
        ),
        ("awk 'BEGIN {$999999999 = 1}'", "attempt to access field"),
        (deep.as_str(), "너무 깊게"),
        ("sed 'y/a/b/' a.txt", "아직 지원하지 않아요"),
        ("sed -z p a.txt", "아직 지원하지 않는 옵션"),
        ("tr '[x*3]' y <<< x", "아직 없어요"),
        ("find . -mtime -1", "아직 지원하지 않는 조건"),
        ("find . -name b.txt -exec sh -c ls \\;", "부를 수 없는 명령"),
        ("echo docs | xargs cd", "부를 수 없는 명령"),
        ("echo x | xargs bash", "부를 수 없는 명령"),
        (
            "echo x | xargs xargs xargs xargs xargs xargs echo",
            "너무 많이",
        ),
        ("echo {1..900} | xargs -n1 echo", "너무 많이"),
        ("less", "볼 파일을 적어"),
        ("man nope", "No manual entry for nope"),
        ("man sed", "Hood 실습 설명서"),
        ("less b.txt", "bee"),
        ("more b.txt", "bee"),
        ("tee out", "파이프로 넘겨"),
    ] {
        let out = session(true).run(line).text;
        assert!(out.contains(want), "{line}\n{out}");
    }
    let max = Limits::default().max_output + 200;
    for line in [
        "awk 'BEGIN {for (i = 0; i < 100000; i++) print \"yyyyyyyyyy\"}'",
        "awk 'BEGIN {printf \"%999999999d\", 1}'",
    ] {
        assert!(session(true).run(line).text.len() < max, "{line}");
    }
    assert!(started.elapsed().as_secs() < 30);
}

#[test]
fn stage_two_commands_match_ubuntu() {
    let wrong: Vec<String> = TOOLS
        .iter()
        .filter_map(|(line, want)| {
            let got = plain(&session(true).run(line).text);
            (got != *want).then(|| format!("{line}\n  want {want:?}\n  got  {got:?}"))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{}개 다름\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
