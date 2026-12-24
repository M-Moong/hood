//! 실제 리눅스와 결과가 같은지(docs/LINUX_PARITY.md).
//! 기대 출력은 ubuntu:24.04의 bash·GNU 명령·sqlite3·curl에서 뽑았다. 표마다의 근거는 그 문서에 있다.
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
                with: vec![],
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
        let out = crate::tests::shown(session(true).run(line));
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
            let got = plain(&crate::tests::shown(session(true).run(line)));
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

// ---- 3단계 ----
/// 3단계 명령과 문법. 기대 출력은 ubuntu 24.04(bash 5.2, coreutils 9.4, diffutils 3.10, file 5.45, tree 2.1.1)에서 뽑았다.
/// 여러 줄짜리는 한 줄씩 이어 친다.
const THIRD: &[(&str, &str)] = &[
    (
        r##"for i in 1 2 3; do echo $i; done"##,
        r##"1
2
3
"##,
    ),
    (
        r##"for f in *.txt; do echo "<$f>"; done"##,
        r##"<a.txt>
<b.txt>
<s.txt>
<t.txt>
<u.txt>
"##,
    ),
    (
        r##"for i in {1..3}; do echo -n $i; done; echo"##,
        r##"123
"##,
    ),
    (
        r##"for x in $(cat u.txt); do echo [$x]; done"##,
        r##"[a]
[a]
[b]
[B]
[c]
"##,
    ),
    (
        r##"for ((i=0; i<3; i++)); do echo $i; done"##,
        r##"0
1
2
"##,
    ),
    (
        r##"i=0; while [ $i -lt 3 ]; do echo $i; i=$((i+1)); done"##,
        r##"0
1
2
"##,
    ),
    (
        r##"i=0; until [ $i -ge 2 ]; do echo $i; ((i++)); done"##,
        r##"0
1
"##,
    ),
    (
        r##"while read l; do echo "- $l"; done < a.txt"##,
        r##"- hello
- world
- Hello again
"##,
    ),
    (
        r##"cat a.txt | while read l; do echo "got $l"; done"##,
        r##"got hello
got world
got Hello again
"##,
    ),
    (
        r##"while read a b; do echo "$b/$a"; done <<< 'one two three'"##,
        r##"two three/one
"##,
    ),
    (
        r##"for i in 1 2 3 4; do [ $i = 2 ] && continue; [ $i = 4 ] && break; echo $i; done"##,
        r##"1
3
"##,
    ),
    (
        r##"for i in 1 2; do for j in a b; do [ $j = b ] && break 2; echo $i$j; done; done"##,
        r##"1a
"##,
    ),
    (
        r##"for i in 1 2; do echo $i; done > o; cat o"##,
        r##"1
2
"##,
    ),
    (
        r##"for i in b a c; do echo $i; done | sort"##,
        r##"a
b
c
"##,
    ),
    (
        r##"for i in 1 2; do cat nope; echo $?; done 2>/dev/null"##,
        r##"1
1
"##,
    ),
    (
        r##"for f in *.zzz; do echo $f; done"##,
        r##"*.zzz
"##,
    ),
    (
        r##"for i in; do echo $i; done; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"i=5; while false; do echo x; done; echo $? $i"##,
        r##"0 5
"##,
    ),
    (
        r##"break"##,
        r##"bash: break: only meaningful in a `for', `while', or `until' loop
"##,
    ),
    (
        r##"if [ -f a.txt ]; then echo yes; else echo no; fi"##,
        r##"yes
"##,
    ),
    (
        r##"if [ -f nope ]; then echo yes; else echo no; fi"##,
        r##"no
"##,
    ),
    (
        r##"x=2; if [ $x = 1 ]; then echo one; elif [ $x = 2 ]; then echo two; else echo other; fi"##,
        r##"two
"##,
    ),
    (
        r##"if grep -q world a.txt; then echo found; fi"##,
        r##"found
"##,
    ),
    (
        r##"if grep -q zzz a.txt; then echo found; fi; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"if ! grep -q zzz a.txt; then echo absent; fi"##,
        r##"absent
"##,
    ),
    (
        r##"! true; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"! false && echo neg"##,
        r##"neg
"##,
    ),
    (
        r##"if true; then if false; then echo a; else echo b; fi; fi"##,
        r##"b
"##,
    ),
    (
        r##"if true; then echo a; fi | tr a-z A-Z"##,
        r##"A
"##,
    ),
    (
        r##"if true
then
echo multi
fi"##,
        r##"multi
"##,
    ),
    (
        r##"if true; then fi"##,
        r##"bash: syntax error near unexpected token `fi'
"##,
    ),
    (
        r##"fi"##,
        r##"bash: syntax error near unexpected token `fi'
"##,
    ),
    (
        r##"case b.txt in *.txt) echo text;; *) echo other;; esac"##,
        r##"text
"##,
    ),
    (
        r##"case hello in h*|x) echo H;; *) echo no;; esac"##,
        r##"H
"##,
    ),
    (
        r##"x=3; case $x in 1) echo one;; [2-4]) echo mid;; esac"##,
        r##"mid
"##,
    ),
    (
        r##"case zz in a) echo a;; esac; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"case a in (a) echo paren;; esac"##,
        r##"paren
"##,
    ),
    (
        r##"case '*' in "*") echo star;; *) echo any;; esac"##,
        r##"star
"##,
    ),
    (
        r##"for f in a.txt n.csv; do case $f in *.csv) echo "$f csv";; *) echo "$f ?";; esac; done"##,
        r##"a.txt ?
n.csv csv
"##,
    ),
    (
        r##"echo $((1+2*3)) $(( (1+2)*3 )) $((7/2)) $((7%3)) $((2**10))"##,
        r##"7 9 3 1 1024
"##,
    ),
    (
        r##"x=5; echo $((x+1)) $(($x*2)) $((x>3)) $((x==4))"##,
        r##"6 10 1 0
"##,
    ),
    (
        r##"x=1; echo $((x++)) $x $((++x)) $((x+=10)) $x"##,
        r##"1 2 3 13 13
"##,
    ),
    (
        r##"echo $((1/0))"##,
        r##"bash: 1/0: division by 0 (error token is "0")
"##,
    ),
    (
        r##"echo $((10-20)) $((-3)) $((!0)) $((1&&0)) $((1||0)) $((5>2 ? 7 : 9))"##,
        r##"-10 -3 1 0 1 7
"##,
    ),
    (
        r##"((3>2)) && echo yes; ((3<2)) || echo no"##,
        r##"yes
no
"##,
    ),
    (
        r##"echo $((0x10)) $((010)) $((1<<4)) $((6&3)) $((6|3)) $((6^3))"##,
        r##"16 8 16 2 7 5
"##,
    ),
    (
        r##"n=$(wc -l < a.txt); echo $((n*2))"##,
        r##"6
"##,
    ),
    (
        r##"echo "sum=$((2+3))""##,
        r##"sum=5
"##,
    ),
    (
        r##"echo $(( undefined_var + 1 ))"##,
        r##"1
"##,
    ),
    (
        r##"cat <<EOF
hello $USERX world
  indented
EOF"##,
        r##"hello  world
  indented
"##,
    ),
    (
        r##"x=hood; cat <<EOF
name: $x ${x}2 $((1+1)) $(echo sub) \$x
EOF"##,
        r##"name: hood hood2 2 sub $x
"##,
    ),
    (
        r##"x=hood; cat <<'EOF'
raw $x $(echo no)
EOF"##,
        r##"raw $x $(echo no)
"##,
    ),
    (
        r##"cat <<-EOF
	tabbed
	EOF"##,
        r##"tabbed
"##,
    ),
    (
        r##"cat <<EOF > o
saved
EOF
cat o"##,
        r##"saved
"##,
    ),
    (
        r##"cat <<EOF | wc -l
a
b
EOF"##,
        r##"2
"##,
    ),
    (
        r##"grep b <<END
abc
xyz
END"##,
        r##"abc
"##,
    ),
    (
        r##"cat <<EOF
EOF"##,
        r##""##,
    ),
    (
        r##"(echo a; echo b)"##,
        r##"a
b
"##,
    ),
    (
        r##"x=1; (x=2; echo in $x); echo out $x"##,
        r##"in 2
out 1
"##,
    ),
    (
        r##"mkdir d; (cd d; basename $PWD); basename $PWD"##,
        r##"d
rookie
"##,
    ),
    (
        r##"(echo b; echo a) | sort"##,
        r##"a
b
"##,
    ),
    (
        r##"(echo saved) > o; cat o"##,
        r##"saved
"##,
    ),
    (
        r##"(false); echo $?"##,
        r##"1
"##,
    ),
    (
        r##"(cat nope) 2>/dev/null; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"x=1; { x=2; echo in; }; echo $x"##,
        r##"in
2
"##,
    ),
    (
        r##"{ echo a; echo b; } > o; cat o"##,
        r##"a
b
"##,
    ),
    (
        r##"{ echo a; cat nope; } 2>/dev/null"##,
        r##"a
"##,
    ),
    (
        r##"{ echo z; echo a; } | sort"##,
        r##"a
z
"##,
    ),
    (
        r##"( (echo nested) )"##,
        r##"nested
"##,
    ),
    (
        r##"echo ${nope:-default} ${nope-dash}"##,
        r##"default dash
"##,
    ),
    (
        r##"e=; echo [${e:-colon}] [${e-plain}]"##,
        r##"[colon] []
"##,
    ),
    (
        r##"echo ${z:=set} $z"##,
        r##"set set
"##,
    ),
    (
        r##"x=v; echo [${x:+yes}] [${nope:+yes}]"##,
        r##"[yes] []
"##,
    ),
    (
        r##"x=hello; echo ${#x}"##,
        r##"5
"##,
    ),
    (
        r##"f=report.tar.gz; echo ${f%.gz} ${f%%.*} ${f#*.} ${f##*.}"##,
        r##"report.tar report tar.gz gz
"##,
    ),
    (
        r##"p=/var/log/auth.log; echo ${p##*/} ${p%/*}"##,
        r##"auth.log /var/log
"##,
    ),
    (
        r##"x=abc; echo ${x%z} ${x#z} "${x%?}""##,
        r##"abc abc ab
"##,
    ),
    (
        r##"x=aXbXc; echo ${x%X*} ${x%%X*} ${x#*X} ${x##*X}"##,
        r##"aXb a bXc c
"##,
    ),
    (
        r##"d=fb; echo ${nope:-$d.txt}"##,
        r##"fb.txt
"##,
    ),
    (
        r##"x='a b'; printf '[%s]\n' "${x:-q}" ${x}"##,
        r##"[a b]
[a]
[b]
"##,
    ),
    (
        r##"x='*.txt'; echo "${x#\*}""##,
        r##".txt
"##,
    ),
    (
        r##"hi() { echo hello $1; }; hi hood"##,
        r##"hello hood
"##,
    ),
    (
        r##"function hi { echo "args: $#"; }; hi a b c"##,
        r##"args: 3
"##,
    ),
    (
        r##"f() { for a in "$@"; do echo "<$a>"; done; }; f 'x y' z"##,
        r##"<x y>
<z>
"##,
    ),
    (
        r##"f() { return 3; echo never; }; f; echo $?"##,
        r##"3
"##,
    ),
    (
        r##"f() { local x=in; echo $x; }; x=out; f; echo $x"##,
        r##"in
out
"##,
    ),
    (
        r##"f() { x=changed; }; x=out; f; echo $x"##,
        r##"changed
"##,
    ),
    (
        r##"f() { echo one; }; f() { echo two; }; f"##,
        r##"two
"##,
    ),
    (
        r##"up() { tr a-z A-Z; }; echo abc | up"##,
        r##"ABC
"##,
    ),
    (
        r##"f() { echo saved; }; f > o; cat o"##,
        r##"saved
"##,
    ),
    (
        r##"f() ( x=sub; echo $x ); x=top; f; echo $x"##,
        r##"sub
top
"##,
    ),
    (
        r##"f() { echo $2 $1; }; f a b"##,
        r##"b a
"##,
    ),
    (
        r##"f() { echo gone; }; unset -f f; type -t f; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"f() { shift; echo $1 $#; }; f a b c"##,
        r##"b 2
"##,
    ),
    (
        r##"return"##,
        r##"bash: return: can only `return' from a function or sourced script
"##,
    ),
    (
        r##"local x=1"##,
        r##"bash: local: can only be used in a function
"##,
    ),
    (
        r##"f() {
  echo line1
  echo line2
}
f"##,
        r##"line1
line2
"##,
    ),
    (
        r##"alias ll='ls -1'
ll"##,
        r##"a.txt
b.txt
n.csv
s.txt
t.txt
u.txt
"##,
    ),
    (
        r##"alias g='grep world'
g a.txt"##,
        r##"world
"##,
    ),
    (
        r##"alias ll='ls -l'; alias ll"##,
        r##"alias ll='ls -l'
"##,
    ),
    (
        r##"alias b='echo b' a='echo a'; alias"##,
        r##"alias a='echo a'
alias b='echo b'
"##,
    ),
    (
        r##"alias nope"##,
        r##"bash: alias: nope: not found
"##,
    ),
    (
        r##"alias x='echo'; unalias x; alias x"##,
        r##"bash: alias: x: not found
"##,
    ),
    (
        r##"unalias nope"##,
        r##"bash: unalias: nope: not found
"##,
    ),
    (
        r##"alias ls='ls -1'
ls"##,
        r##"a.txt
b.txt
n.csv
s.txt
t.txt
u.txt
"##,
    ),
    (
        r##"alias two='echo 1; echo 2'
two | wc -l"##,
        r##"1
1
"##,
    ),
    (
        r##"printf 'abba\nabcd\nnoon\n' | grep '\(.\)\1'"##,
        r##"abba
noon
"##,
    ),
    (
        r##"printf 'abba\nabcd\nnoon\n' | grep -E '^(.)(.)\2\1$'"##,
        r##"abba
noon
"##,
    ),
    (
        r##"printf 'the the cat\na cat\n' | grep -E '\b([a-z]+) \1\b'"##,
        r##"the the cat
"##,
    ),
    (
        r##"printf 'xyxy\nxyzz\n' | grep -c '\(xy\)\1'"##,
        r##"1
"##,
    ),
    (
        r##"printf 'aa bb cd\n' | grep -o -E '(.)\1'"##,
        r##"aa
bb
"##,
    ),
    (
        r##"printf 'AbBa\n' | grep -i '\(b\)\1'"##,
        r##"AbBa
"##,
    ),
    (
        r##"printf 'aa\nab\n' | grep -v '\(.\)\1'"##,
        r##"ab
"##,
    ),
    (
        r##"printf 'aa bb cd\n' | sed 's/\(.\)\1/X/g'"##,
        r##"X X cd
"##,
    ),
    (
        r##"printf 'hello book\n' | sed -E 's/(.)\1/[&]/g'"##,
        r##"he[ll]o b[oo]k
"##,
    ),
    (
        r##"printf 'aa\nab\n' | sed -n '/\(.\)\1/p'"##,
        r##"aa
"##,
    ),
    (
        r##"printf 'foo=foo\nfoo=bar\n' | sed -E '/^(.*)=\1$/d'"##,
        r##"foo=bar
"##,
    ),
    (
        r##"export HOODVAR=1; env | grep HOODVAR"##,
        r##"HOODVAR=1
"##,
    ),
    (
        r##"export HOODVAR=1; printenv HOODVAR"##,
        r##"1
"##,
    ),
    (
        r##"printenv NOPE_X; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"v=local; env | grep -c '^v='"##,
        r##"0
"##,
    ),
    (
        r##"printenv USER"##,
        r##"rookie
"##,
    ),
    (
        r##"x=1; unset x; echo [$x]"##,
        r##"[]
"##,
    ),
    (
        r##"unset nope; echo $?"##,
        r##"0
"##,
    ),
    (r##"unset 1bad"##, r##""##),
    (
        r##"which ls"##,
        r##"/usr/bin/ls
"##,
    ),
    (
        r##"which cd; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"which nopecmd; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"which cat grep"##,
        r##"/usr/bin/cat
/usr/bin/grep
"##,
    ),
    (
        r##"type cd"##,
        r##"cd is a shell builtin
"##,
    ),
    (
        r##"type ls"##,
        r##"ls is /usr/bin/ls
"##,
    ),
    (
        r##"type if"##,
        r##"if is a shell keyword
"##,
    ),
    (
        r##"type nopecmd"##,
        r##"bash: type: nopecmd: not found
"##,
    ),
    (
        r##"type -t echo"##,
        r##"builtin
"##,
    ),
    (
        r##"type -t for"##,
        r##"keyword
"##,
    ),
    (
        r##"type -t cat"##,
        r##"file
"##,
    ),
    (
        r##"f(){ :; }; type -t f"##,
        r##"function
"##,
    ),
    (
        r##"alias q='ls'; type q"##,
        r##"q is aliased to `ls'
"##,
    ),
    (
        r##"seq 5"##,
        r##"1
2
3
4
5
"##,
    ),
    (
        r##"seq 2 4"##,
        r##"2
3
4
"##,
    ),
    (
        r##"seq 1 2 7"##,
        r##"1
3
5
7
"##,
    ),
    (
        r##"seq 5 -2 1"##,
        r##"5
3
1
"##,
    ),
    (
        r##"seq -w 8 11"##,
        r##"08
09
10
11
"##,
    ),
    (
        r##"seq -s, 1 4"##,
        r##"1,2,3,4
"##,
    ),
    (
        r##"seq -s ' ' 3"##,
        r##"1 2 3
"##,
    ),
    (
        r##"seq 3 1; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"seq"##,
        r##"seq: missing operand
Try 'seq --help' for more information.
"##,
    ),
    (
        r##"seq abc"##,
        r##"seq: invalid floating point argument: ‘abc’
Try 'seq --help' for more information.
"##,
    ),
    (
        r##"seq 1 0 3"##,
        r##"seq: invalid Zero increment value: ‘0’
Try 'seq --help' for more information.
"##,
    ),
    (
        r##"seq -2 1"##,
        r##"-2
-1
0
1
"##,
    ),
    (
        r##"nl a.txt"##,
        r##"     1	hello
     2	world
     3	Hello again
"##,
    ),
    (
        r##"printf 'a\n\nb\n' | nl"##,
        r##"     1	a
       
     2	b
"##,
    ),
    (
        r##"printf 'a\n\nb\n' | nl -ba"##,
        r##"     1	a
     2	
     3	b
"##,
    ),
    (
        r##"nl nope"##,
        r##"nl: nope: No such file or directory
"##,
    ),
    (
        r##"nl a.txt b.txt"##,
        r##"     1	hello
     2	world
     3	Hello again
     4	bee
"##,
    ),
    (
        r##"tac a.txt"##,
        r##"Hello again
world
hello
"##,
    ),
    (
        r##"printf '1\n2\n3\n' | tac"##,
        r##"3
2
1
"##,
    ),
    (
        r##"tac a.txt b.txt"##,
        r##"Hello again
world
hello
bee
"##,
    ),
    (
        r##"tac nope"##,
        r##"tac: failed to open 'nope' for reading: No such file or directory
"##,
    ),
    (
        r##"rev a.txt"##,
        r##"olleh
dlrow
niaga olleH
"##,
    ),
    (
        r##"echo hood | rev"##,
        r##"dooh
"##,
    ),
    (
        r##"printf 'ab\ncd' | rev"##,
        r##"ba
dc"##,
    ),
    (
        r##"rev nope"##,
        r##"rev: cannot open nope: No such file or directory
"##,
    ),
    (
        r##"basename /var/log/auth.log"##,
        r##"auth.log
"##,
    ),
    (
        r##"basename /var/log/auth.log .log"##,
        r##"auth
"##,
    ),
    (
        r##"basename a/b/"##,
        r##"b
"##,
    ),
    (
        r##"basename /"##,
        r##"/
"##,
    ),
    (
        r##"basename -a x/1 y/2"##,
        r##"1
2
"##,
    ),
    (
        r##"basename -s .txt a.txt b.txt"##,
        r##"a
b
"##,
    ),
    (
        r##"basename"##,
        r##"basename: missing operand
Try 'basename --help' for more information.
"##,
    ),
    (
        r##"basename a b c"##,
        r##"basename: extra operand ‘c’
Try 'basename --help' for more information.
"##,
    ),
    (
        r##"basename .txt .txt"##,
        r##".txt
"##,
    ),
    (
        r##"dirname /var/log/auth.log"##,
        r##"/var/log
"##,
    ),
    (
        r##"dirname a.txt"##,
        r##".
"##,
    ),
    (
        r##"dirname /etc"##,
        r##"/
"##,
    ),
    (
        r##"dirname a/b/c/"##,
        r##"a/b
"##,
    ),
    (
        r##"dirname /"##,
        r##"/
"##,
    ),
    (
        r##"dirname x/y z"##,
        r##"x
.
"##,
    ),
    (
        r##"dirname"##,
        r##"dirname: missing operand
Try 'dirname --help' for more information.
"##,
    ),
    (
        r##"file a.txt"##,
        r##"a.txt: ASCII text
"##,
    ),
    (
        r##"mkdir d; file d"##,
        r##"d: directory
"##,
    ),
    (
        r##"touch e; file e"##,
        r##"e: empty
"##,
    ),
    (
        r##"file nope"##,
        r##"nope: cannot open `nope' (No such file or directory)
"##,
    ),
    (
        r##"ln -s a.txt l; file l"##,
        r##"l: symbolic link to a.txt
"##,
    ),
    (
        r##"printf '#!/bin/bash\necho hi\n' > s.sh; file s.sh"##,
        r##"s.sh: Bourne-Again shell script, ASCII text executable
"##,
    ),
    (
        r##"printf '#!/bin/bash\necho hi\n' > s.sh; chmod 755 s.sh; file s.sh"##,
        r##"s.sh: Bourne-Again shell script, ASCII text executable
"##,
    ),
    (
        r##"printf 'no newline' > nn; file nn"##,
        r##"nn: ASCII text, with no line terminators
"##,
    ),
    (
        r##"echo '한글' > k; file k"##,
        r##"k: Unicode text, UTF-8 text
"##,
    ),
    (
        r##"file -b a.txt"##,
        r##"ASCII text
"##,
    ),
    (
        r##"printf x > one; file one"##,
        r##"one: very short file (no magic)
"##,
    ),
    (
        r##"file a.txt b.txt"##,
        r##"a.txt: ASCII text
b.txt: ASCII text
"##,
    ),
    (
        r##"stat -c '%n %s %a %A %U %G %F' a.txt"##,
        r##"a.txt 24 644 -rw-r--r-- rookie rookie regular file
"##,
    ),
    (
        r##"mkdir d; stat -c '%F %a %s %h' d"##,
        r##"directory 755 4096 2
"##,
    ),
    (
        r##"touch e; stat -c '%F' e"##,
        r##"regular empty file
"##,
    ),
    (
        r##"ln -s a.txt l; stat -c '%F %N' l"##,
        r##"symbolic link 'l' -> 'a.txt'
"##,
    ),
    (
        r##"ln -s a.txt l; stat -L -c '%F %s' l"##,
        r##"regular file 24
"##,
    ),
    (
        r##"stat nope"##,
        r##"stat: cannot statx 'nope': No such file or directory
"##,
    ),
    (
        r##"stat -c '%u:%g %N' b.txt"##,
        r##"1000:1000 'b.txt'
"##,
    ),
    (
        r##"stat"##,
        r##"stat: missing operand
Try 'stat --help' for more information.
"##,
    ),
    (
        r##"chmod 600 b.txt; stat -c %a b.txt"##,
        r##"600
"##,
    ),
    (
        r##"mkdir -p p/sub p/z; touch p/1 p/sub/2; tree p"##,
        r##"p
├── 1
├── sub
│   └── 2
└── z

3 directories, 2 files
"##,
    ),
    (
        r##"mkdir -p p/sub; touch p/.h p/sub/2; tree -a p"##,
        r##"p
├── .h
└── sub
    └── 2

2 directories, 2 files
"##,
    ),
    (
        r##"mkdir -p p/sub/deep; touch p/1 p/sub/deep/3; tree -L 1 p"##,
        r##"p
├── 1
└── sub

2 directories, 1 file
"##,
    ),
    (
        r##"mkdir -p p/a p/b; touch p/f; tree -d p"##,
        r##"p
├── a
└── b

3 directories
"##,
    ),
    (
        r##"mkdir p; tree p"##,
        r##"p

0 directories, 0 files
"##,
    ),
    (
        r##"mkdir p; touch p/x; ln -s x p/y; tree p"##,
        r##"p
├── x
└── y -> x

1 directory, 2 files
"##,
    ),
    (
        r##"mkdir -p p/q; touch p/q/r; cd p; tree"##,
        r##".
└── q
    └── r

2 directories, 1 file
"##,
    ),
    (
        r##"tree nope"##,
        r##"nope  [error opening dir]

0 directories, 0 files
"##,
    ),
    (
        r##"diff a.txt a.txt; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"diff a.txt b.txt"##,
        r##"1,3c1
< hello
< world
< Hello again
---
> bee
"##,
    ),
    (
        r##"diff a.txt b.txt > /dev/null; echo $?"##,
        r##"1
"##,
    ),
    (
        r##"printf '1\n2\n3\n' > x; printf '1\nX\n3\n' > y; diff x y"##,
        r##"2c2
< 2
---
> X
"##,
    ),
    (
        r##"printf '1\n2\n3\n' > x; printf '1\n3\n' > y; diff x y"##,
        r##"2d1
< 2
"##,
    ),
    (
        r##"printf '1\n3\n' > x; printf '1\n2\n2b\n3\n4\n' > y; diff x y"##,
        r##"1a2,3
> 2
> 2b
2a5
> 4
"##,
    ),
    (
        r##"diff -q a.txt b.txt"##,
        r##"Files a.txt and b.txt differ
"##,
    ),
    (
        r##"diff a.txt nope"##,
        r##"diff: nope: No such file or directory
"##,
    ),
    (
        r##"diff a.txt"##,
        r##"diff: missing operand after 'a.txt'
diff: Try 'diff --help' for more information.
"##,
    ),
    (
        r##"printf 'a\nb' > x; printf 'a\nb\n' > y; diff x y"##,
        r##"2c2
< b
\ No newline at end of file
---
> b
"##,
    ),
    (
        r##"echo new | diff b.txt -"##,
        r##"1c1
< bee
---
> new
"##,
    ),
    (
        r##"printf '1\n2\n3\n' > x; printf '1\nX\n3\n' > y; diff -u x y"##,
        r##"--- x	2026-12-09 09:00:00.000000000 +0900
+++ y	2026-12-09 09:00:00.000000000 +0900
@@ -1,3 +1,3 @@
 1
-2
+X
 3
"##,
    ),
    (
        r##"seq 1 20 > x; seq 1 20 | sed -e 's/^5$/five/' -e 's/^15$/fifteen/' > y; diff -u x y"##,
        r##"--- x	2026-12-09 09:00:00.000000000 +0900
+++ y	2026-12-09 09:00:00.000000000 +0900
@@ -2,7 +2,7 @@
 2
 3
 4
-5
+five
 6
 7
 8
@@ -12,7 +12,7 @@
 12
 13
 14
-15
+fifteen
 16
 17
 18
"##,
    ),
    (
        r##"seq 1 10 > x; seq 1 10 | sed -e '/^2$/d' -e 's/^7$/7b/' > y; diff -u x y"##,
        r##"--- x	2026-12-09 09:00:00.000000000 +0900
+++ y	2026-12-09 09:00:00.000000000 +0900
@@ -1,10 +1,9 @@
 1
-2
 3
 4
 5
 6
-7
+7b
 8
 9
 10
"##,
    ),
    (
        r##"touch x; echo a > y; diff -u x y"##,
        r##"--- x	2026-12-09 09:00:00.000000000 +0900
+++ y	2026-12-09 09:00:00.000000000 +0900
@@ -0,0 +1 @@
+a
"##,
    ),
    (
        r##"echo a > x; touch y; diff -u x y"##,
        r##"--- x	2026-12-09 09:00:00.000000000 +0900
+++ y	2026-12-09 09:00:00.000000000 +0900
@@ -1 +0,0 @@
-a
"##,
    ),
    (
        r##"printf 'a' > x; printf 'b\n' > y; diff -u x y"##,
        r##"--- x	2026-12-09 09:00:00.000000000 +0900
+++ y	2026-12-09 09:00:00.000000000 +0900
@@ -1 +1 @@
-a
\ No newline at end of file
+b
"##,
    ),
    (
        r##"echo hood | base64"##,
        r##"aG9vZAo=
"##,
    ),
    (
        r##"printf 'ab' | base64"##,
        r##"YWI=
"##,
    ),
    (
        r##"printf 'abc' | base64"##,
        r##"YWJj
"##,
    ),
    (
        r##"echo aG9vZAo= | base64 -d"##,
        r##"hood
"##,
    ),
    (
        r##"base64 a.txt"##,
        r##"aGVsbG8Kd29ybGQKSGVsbG8gYWdhaW4K
"##,
    ),
    (
        r##"echo '!!!' | base64 -d"##,
        r##"base64: invalid input
"##,
    ),
    (
        r##"seq 40 | base64"##,
        r##"MQoyCjMKNAo1CjYKNwo4CjkKMTAKMTEKMTIKMTMKMTQKMTUKMTYKMTcKMTgKMTkKMjAKMjEKMjIK
MjMKMjQKMjUKMjYKMjcKMjgKMjkKMzAKMzEKMzIKMzMKMzQKMzUKMzYKMzcKMzgKMzkKNDAK
"##,
    ),
    (
        r##"seq 12 | base64 -w 0"##,
        r##"MQoyCjMKNAo1CjYKNwo4CjkKMTAKMTEKMTIK"##,
    ),
    (
        r##"base64 nope"##,
        r##"base64: nope: No such file or directory
"##,
    ),
    (
        r##"echo 7ZWc6riACg== | base64 --decode"##,
        r##"한글
"##,
    ),
    (r##"printf '' | base64"##, r##""##),
    (
        r##"echo hood | xxd"##,
        r##"00000000: 686f 6f64 0a                             hood.
"##,
    ),
    (
        r##"xxd a.txt"##,
        r##"00000000: 6865 6c6c 6f0a 776f 726c 640a 4865 6c6c  hello.world.Hell
00000010: 6f20 6167 6169 6e0a                      o again.
"##,
    ),
    (
        r##"printf 'abc' | xxd"##,
        r##"00000000: 6162 63                                  abc
"##,
    ),
    (
        r##"echo hood | xxd -p"##,
        r##"686f6f640a
"##,
    ),
    (
        r##"echo 686f6f640a | xxd -r -p"##,
        r##"hood
"##,
    ),
    (
        r##"seq 20 | xxd -p"##,
        r##"310a320a330a340a350a360a370a380a390a31300a31310a31320a31330a
31340a31350a31360a31370a31380a31390a32300a
"##,
    ),
    (
        r##"printf 'ab\nlonger text\nxyz\nfour\n' | strings"##,
        r##"longer text
four
"##,
    ),
    (
        r##"strings a.txt"##,
        r##"hello
world
Hello again
"##,
    ),
    (
        r##"printf 'ab\nabc\n' | strings -n 3"##,
        r##"abc
"##,
    ),
    (
        r##"echo '한글abcd한글ef' | strings"##,
        r##"abcd
"##,
    ),
    (
        r##"md5sum a.txt"##,
        r##"a774742c4bc106f067a72186df29c36d  a.txt
"##,
    ),
    (
        r##"echo -n abc | md5sum"##,
        r##"900150983cd24fb0d6963f7d28e17f72  -
"##,
    ),
    (
        r##"md5sum a.txt b.txt"##,
        r##"a774742c4bc106f067a72186df29c36d  a.txt
4e82da0cca1f18a97843ba4c897cdc72  b.txt
"##,
    ),
    (
        r##"md5sum nope"##,
        r##"md5sum: nope: No such file or directory
"##,
    ),
    (
        r##"sha256sum a.txt"##,
        r##"747c55c982fbba64457f7415e71da5884a3b44b62509a4d2badafcb6f1a932b3  a.txt
"##,
    ),
    (
        r##"printf '' | sha256sum"##,
        r##"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  -
"##,
    ),
    (
        r##"seq 100 | sha256sum"##,
        r##"93d4e5c77838e0aa5cb6647c385c810a7c2782bf769029e6c420052048ab22bb  -
"##,
    ),
    (
        r##"echo hood | md5sum -"##,
        r##"1122cd411b88d2856548497c12df5f5f  -
"##,
    ),
    (
        r##"date"##,
        r##"Wed Dec  9 09:00:00 KST 2026
"##,
    ),
    (
        r##"date +%F"##,
        r##"2026-12-09
"##,
    ),
    (
        r##"date '+%Y-%m-%d %H:%M:%S'"##,
        r##"2026-12-09 09:00:00
"##,
    ),
    (
        r##"date +%T%n%D"##,
        r##"09:00:00
12/09/26
"##,
    ),
    (
        r##"date '+%a %A %b %B %e %j %u'"##,
        r##"Wed Wednesday Dec December  9 343 3
"##,
    ),
    (
        r##"date +%s"##,
        r##"1796774400
"##,
    ),
    (
        r##"date -u"##,
        r##"Wed Dec  9 00:00:00 UTC 2026
"##,
    ),
    (
        r##"date -u '+%H:%M %Z %z'"##,
        r##"00:00 UTC +0000
"##,
    ),
    (
        r##"date '+%R %Z %z %y'"##,
        r##"09:00 KST +0900 26
"##,
    ),
    (
        r##"mkdir p; echo hi > p/a; du -s p"##,
        r##"8	p
"##,
    ),
    (
        r##"mkdir -p p/q; echo hi > p/q/a; du p"##,
        r##"8	p/q
12	p
"##,
    ),
    (
        r##"mkdir -p p/q; echo hi > p/q/a; du -sh p"##,
        r##"12K	p
"##,
    ),
    (
        r##"du a.txt"##,
        r##"4	a.txt
"##,
    ),
    (
        r##"du -h a.txt"##,
        r##"4.0K	a.txt
"##,
    ),
    (
        r##"du nope"##,
        r##"du: cannot access 'nope': No such file or directory
"##,
    ),
    (
        r##"mkdir p; echo hi > p/a; du -a p"##,
        r##"4	p/a
8	p
"##,
    ),
    (
        r##"touch e; du e"##,
        r##"0	e
"##,
    ),
    (
        r##"seq 3000 > big; du big; du -h big"##,
        r##"16	big
16K	big
"##,
    ),
    (
        r##"ln -s a.txt l; cat l"##,
        r##"hello
world
Hello again
"##,
    ),
    (
        r##"ln -s a.txt l; ls -F"##,
        r##"a.txt
b.txt
l@
n.csv
s.txt
t.txt
u.txt
"##,
    ),
    (
        r##"ln -s a.txt l; echo more >> l; tail -n 1 a.txt"##,
        r##"more
"##,
    ),
    (
        r##"ln -s a.txt l; rm l; cat a.txt | wc -l"##,
        r##"3
"##,
    ),
    (
        r##"ln -s a.txt l; rm a.txt; cat l"##,
        r##"cat: l: No such file or directory
"##,
    ),
    (
        r##"ln -s a.txt l; [ -L l ] && echo link; [ -e l ] && echo exists"##,
        r##"link
exists
"##,
    ),
    (
        r##"ln -s gone l; [ -L l ] && echo link; [ -e l ] || echo dangling"##,
        r##"link
dangling
"##,
    ),
    (
        r##"ln -s gone l; echo made > l; cat gone"##,
        r##"made
"##,
    ),
    (
        r##"mkdir d; touch d/inside; ln -s d l; ls l"##,
        r##"inside
"##,
    ),
    (
        r##"mkdir d; ln -s d l; cd l; basename $PWD"##,
        r##"l
"##,
    ),
    (
        r##"mkdir d; ln -s ../a.txt d/l; cat d/l"##,
        r##"hello
world
Hello again
"##,
    ),
    (
        r##"ln -s a b; ln -s b a; cat a"##,
        r##"cat: a: Too many levels of symbolic links
"##,
    ),
    (
        r##"ln -s a.txt l; ln -s b.txt l"##,
        r##"ln: failed to create symbolic link 'l': File exists
"##,
    ),
    (
        r##"ln -s a.txt l; ln -sf b.txt l; cat l"##,
        r##"bee
"##,
    ),
    (
        r##"mkdir d; ln -s ../b.txt d; cat d/b.txt"##,
        r##"bee
"##,
    ),
    (
        r##"ln -sv a.txt l"##,
        r##"'l' -> 'a.txt'
"##,
    ),
    (
        r##"ln"##,
        r##"ln: missing file operand
Try 'ln --help' for more information.
"##,
    ),
    (
        r##"ln -s a.txt l; mv l m; cat m | head -1"##,
        r##"hello
"##,
    ),
    (
        r##"ln -s a.txt l; cp l c; rm a.txt; cat c | head -1"##,
        r##"hello
"##,
    ),
    (
        r##"mkdir d; ln -s ../a.txt d/l; cp -r d e; stat -c %F e/l"##,
        r##"symbolic link
"##,
    ),
    (
        r##"mkdir d; touch d/f; ln -s d l; rm -r l; ls d"##,
        r##"f
"##,
    ),
    (
        r##"mkdir d; touch d/f; ln -s d l; find . -type l"##,
        r##"./l
"##,
    ),
    (
        r##"mkdir d; touch d/f; ln -s d l; find l"##,
        r##"l
"##,
    ),
    (
        r##"mkdir d; echo needle > d/f; ln -s d/f l; grep -r needle . | sort"##,
        r##"./d/f:needle
"##,
    ),
    (
        r##"ln -s b.txt l; chmod 600 l; stat -c %a b.txt"##,
        r##"600
"##,
    ),
    (
        r##"mkdir d; ln -s .. d/up; find d"##,
        r##"d
d/up
"##,
    ),
    (
        r##"ln -s a.txt l; ls -l l | awk '{print $1, $9, $10, $11}'"##,
        r##"lrwxrwxrwx l -> a.txt
"##,
    ),
    (
        r##"chown root a.txt"##,
        r##"chown: changing ownership of 'a.txt': Operation not permitted
"##,
    ),
    (
        r##"chown root nope"##,
        r##"chown: cannot access 'nope': No such file or directory
"##,
    ),
    (
        r##"chgrp root a.txt"##,
        r##"chgrp: changing group of 'a.txt': Operation not permitted
"##,
    ),
    (
        r##"for f in *.txt; do printf '%s %s\n' "$(wc -l < $f)" "$f"; done"##,
        r##"3 a.txt
1 b.txt
3 s.txt
1 t.txt
5 u.txt
"##,
    ),
    (
        r##"count=0; for f in *.txt; do count=$((count+1)); done; echo $count"##,
        r##"5
"##,
    ),
    (
        r##"total() { local s=0 n; for n in "$@"; do s=$((s+n)); done; echo $s; }; total 1 2 3"##,
        r##"6
"##,
    ),
    (
        r##"for f in *.txt; do mv "$f" "${f%.txt}.bak"; done; ls"##,
        r##"a.bak
b.bak
n.csv
s.bak
t.bak
u.bak
"##,
    ),
    (
        r##"if [ $(grep -c l a.txt) -gt 1 ]; then echo many; fi"##,
        r##"many
"##,
    ),
    (
        r##"seq 3 | while read n; do echo "$n:$((n*n))"; done"##,
        r##"1:1
2:4
3:9
"##,
    ),
    (
        r##"x=$(for i in 1 2; do echo $i; done); echo "$x""##,
        r##"1
2
"##,
    ),
    (
        r##"echo $(if true; then echo inside; fi)"##,
        r##"inside
"##,
    ),
    (
        r##": ; echo $?"##,
        r##"0
"##,
    ),
    (
        r##"echo a \
b"##,
        r##"a b
"##,
    ),
];

#[test]
fn stage_three_matches_ubuntu() {
    let wrong: Vec<String> = THIRD
        .iter()
        .filter_map(|(input, want)| {
            let mut s = session(true);
            let got: String = input
                .split('\n')
                .map(|line| plain(&s.run(line).text))
                .collect();
            (got != *want).then(|| format!("{input}\n  want {want:?}\n  got  {got:?}"))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{}개 다름\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// `sqlite3` 3.45와 `curl` 8.5(ubuntu 24.04)에서 뽑은 기대 출력. sqlite3는 `-header`를 붙여 돌렸다(이 실습의 기본).
const THIRD_SQL: &[(&str, &str, &str)] = &[
    (
        r##""##,
        r##"SELECT name, price FROM menu ORDER BY price"##,
        r##"name|price
espresso|3500
lemonade|4500
latte|5000
flat|5200
mocha|5500
"##,
    ),
    (
        r##""##,
        r##"SELECT name, price FROM menu ORDER BY price DESC LIMIT 2"##,
        r##"name|price
mocha|5500
flat|5200
"##,
    ),
    (
        r##""##,
        r##"SELECT name, price FROM menu ORDER BY 2 DESC LIMIT 1 OFFSET 1"##,
        r##"name|price
flat|5200
"##,
    ),
    (
        r##""##,
        r##"SELECT name FROM menu ORDER BY cat, name DESC"##,
        r##"name
lemonade
espresso
mocha
latte
flat
"##,
    ),
    (
        r##""##,
        r##"SELECT name FROM menu LIMIT 2"##,
        r##"name
latte
mocha
"##,
    ),
    (
        r##""##,
        r##"SELECT COUNT(*) FROM menu"##,
        r##"COUNT(*)
5
"##,
    ),
    (
        r##""##,
        r##"SELECT COUNT(*) AS n FROM menu WHERE price > 4000"##,
        r##"n
4
"##,
    ),
    (
        r##""##,
        r##"SELECT COUNT(DISTINCT cat) FROM menu"##,
        r##"COUNT(DISTINCT cat)
3
"##,
    ),
    (
        r##""##,
        r##"SELECT SUM(price), AVG(price), MIN(price), MAX(price) FROM menu"##,
        r##"SUM(price)|AVG(price)|MIN(price)|MAX(price)
23700|4740.0|3500|5500
"##,
    ),
    (
        r##""##,
        r##"SELECT SUM(price) FROM menu WHERE price > 999999"##,
        r##"SUM(price)

"##,
    ),
    (
        r##""##,
        r##"SELECT cat, COUNT(*) FROM menu GROUP BY cat"##,
        r##"cat|COUNT(*)
ade|1
black|1
milk|3
"##,
    ),
    (
        r##""##,
        r##"SELECT cat, SUM(stock) AS total FROM menu GROUP BY cat ORDER BY total DESC"##,
        r##"cat|total
milk|22
black|20
ade|0
"##,
    ),
    (
        r##""##,
        r##"SELECT cat, COUNT(*) FROM menu GROUP BY cat HAVING COUNT(*) > 2"##,
        r##"cat|COUNT(*)
milk|3
"##,
    ),
    (
        r##""##,
        r##"SELECT DISTINCT cat FROM menu ORDER BY cat"##,
        r##"cat
ade
black
milk
"##,
    ),
    (
        r##""##,
        r##"SELECT name FROM menu WHERE price IS NOT NULL ORDER BY name"##,
        r##"name
espresso
flat
latte
lemonade
mocha
"##,
    ),
    (
        r##""##,
        r##"SELECT NULL, name FROM menu LIMIT 1"##,
        r##"NULL|name
|latte
"##,
    ),
    (
        r##""##,
        r##"SELECT name FROM menu WHERE name IN ('latte', 'mocha') ORDER BY name DESC"##,
        r##"name
mocha
latte
"##,
    ),
    (
        r##""##,
        r##"SELECT name FROM menu WHERE name NOT IN ('latte', 'mocha') ORDER BY name"##,
        r##"name
espresso
flat
lemonade
"##,
    ),
    (
        r##""##,
        r##"SELECT name FROM menu WHERE name NOT LIKE 'l%' ORDER BY name"##,
        r##"name
espresso
flat
mocha
"##,
    ),
    (
        r##""##,
        r##"SELECT name FROM menu WHERE NOT price > 4000"##,
        r##"name
espresso
"##,
    ),
    (
        r##""##,
        r##"SELECT name FROM menu UNION ALL SELECT name FROM staff"##,
        r##"name
latte
mocha
espresso
lemonade
flat
hoodman
minji
"##,
    ),
    (
        r##""##,
        r##"SELECT name AS drink, price won FROM menu ORDER BY won LIMIT 2"##,
        r##"drink|won
espresso|3500
lemonade|4500
"##,
    ),
    (
        r##""##,
        r##"SELECT * FROM staff ORDER BY job;"##,
        r##"name|job
minji|barista
hoodman|owner
"##,
    ),
    (
        r##"-column"##,
        r##"SELECT * FROM menu"##,
        r##"name      price  stock  cat  
--------  -----  -----  -----
latte     5000   12     milk 
mocha     5500   3      milk 
espresso  3500   20     black
lemonade  4500   0      ade  
flat      5200   7      milk 
"##,
    ),
    (
        r##"-header -column"##,
        r##"SELECT name, price FROM menu ORDER BY price DESC"##,
        r##"name      price
--------  -----
mocha     5500 
flat      5200 
latte     5000 
lemonade  4500 
espresso  3500 
"##,
    ),
    (
        r##"-column"##,
        r##"SELECT cat, COUNT(*) FROM menu GROUP BY cat"##,
        r##"cat    COUNT(*)
-----  --------
ade    1       
black  1       
milk   3       
"##,
    ),
    (
        r##"-noheader"##,
        r##"SELECT name FROM menu ORDER BY name LIMIT 2"##,
        r##"espresso
flat
"##,
    ),
    (
        r##"-header"##,
        r##"SELECT job FROM staff"##,
        r##"job
owner
barista
"##,
    ),
    (
        r##""##,
        r##".schema"##,
        r##"CREATE TABLE menu(name, price, stock, cat);
CREATE TABLE staff(name, job);
"##,
    ),
    (
        r##""##,
        r##".schema staff"##,
        r##"CREATE TABLE staff(name, job);
"##,
    ),
];

const THIRD_CURL: &[(&str, &str)] = &[
    (
        r##"curl -s http://t.lab/"##,
        r##"home
"##,
    ),
    (
        r##"curl -s -L http://t.lab/old"##,
        r##"about
"##,
    ),
    (
        r##"curl -s http://t.lab/old"##,
        r##"moved
"##,
    ),
    (
        r##"curl -s -o out.txt http://t.lab/; cat out.txt"##,
        r##"home
"##,
    ),
    (
        r##"curl -s -X POST -d 'price=1' http://t.lab/buy"##,
        r##"cheap
"##,
    ),
    (
        r##"curl -s -c jar http://t.lab/login > /dev/null; grep -v '^#' jar"##,
        r##"
t.lab	FALSE	/	FALSE	0	id	7
"##,
    ),
    (
        r##"curl -s -c jar http://t.lab/login; curl -s -b jar http://t.lab/me"##,
        r##"in
me
"##,
    ),
    (
        r##"curl -s -c - http://t.lab/login"##,
        r##"in
# Netscape HTTP Cookie File
# https://curl.se/docs/http-cookies.html
# This file was generated by libcurl! Edit at your own risk.

t.lab	FALSE	/	FALSE	0	id	7
"##,
    ),
    (
        r##"curl -s http://t.lab/me"##,
        r##"who
"##,
    ),
    (
        r##"curl -s -L -c jar http://t.lab/login302"##,
        r##"me
"##,
    ),
    (
        r##"curl -s -L http://t.lab/login302"##,
        r##"who
"##,
    ),
    (
        r##"curl -s http://t.lab/%61bout"##,
        r##"about
"##,
    ),
    (
        r##"curl -s 'http://t.lab/s?q=a%20b'"##,
        r##"spaced
"##,
    ),
    (
        r##"curl -s 'http://t.lab/s?q=a+b'"##,
        r##"spaced
"##,
    ),
    (
        r##"curl -s -G --data-urlencode 'q=a b' http://t.lab/s"##,
        r##"spaced
"##,
    ),
    (
        r##"curl -s --data-urlencode 'msg=a b&c' http://t.lab/msg"##,
        r##"message
"##,
    ),
    (
        r##"curl -s -o /dev/null -w '%{http_code}\n' http://t.lab/nope"##,
        r##"404
"##,
    ),
    (
        r##"curl -s -b 'id=7' http://t.lab/me"##,
        r##"me
"##,
    ),
];

#[test]
fn stage_three_sqlite3_matches_the_real_one() {
    let mut def = crate::tests::lab();
    def.files.push(FileDef {
        path: "/home/rookie/shop.db".into(),
        dir: false,
        content: String::new(),
        mode: None,
        owner: None,
        group: None,
    });
    let table = |name: &str, columns: &str, rows: &[&str]| Table {
        name: name.into(),
        columns: columns.split(' ').map(String::from).collect(),
        rows: rows
            .iter()
            .map(|r| r.split(' ').map(String::from).collect())
            .collect(),
    };
    def.sqlite = Some(SqliteDef {
        file: "/home/rookie/shop.db".into(),
        tables: vec![
            table(
                "menu",
                "name price stock cat",
                &[
                    "latte 5000 12 milk",
                    "mocha 5500 3 milk",
                    "espresso 3500 20 black",
                    "lemonade 4500 0 ade",
                    "flat 5200 7 milk",
                ],
            ),
            table("staff", "name job", &["hoodman owner", "minji barista"]),
        ],
    });
    let mut s = Session::new(&def, Limits::default()).unwrap();
    for (options, query, want) in THIRD_SQL {
        let line = format!("sqlite3 {options} shop.db \"{query}\"");
        assert_eq!(s.run(&line).text, *want, "{line}");
    }
}

#[test]
fn stage_three_curl_matches_the_real_one() {
    let route =
        |on: &str, need: &[&str], form: &[&str], status, headers: &[&str], body: &str| RouteDef {
            on: on.into(),
            need: need.iter().map(|s| s.to_string()).collect(),
            form: form.iter().map(|s| s.to_string()).collect(),
            status,
            headers: headers.iter().map(|s| s.to_string()).collect(),
            body: body.into(),
            sql: None,
        };
    let mut def = crate::tests::lab();
    def.http = vec![
        route("GET t.lab/", &[], &[], 200, &[], "home\n"),
        route("GET t.lab/about", &[], &[], 200, &[], "about\n"),
        route(
            "GET t.lab/old",
            &[],
            &[],
            301,
            &["Location: http://t.lab/about"],
            "moved\n",
        ),
        route("POST t.lab/buy", &[], &["price=1"], 200, &[], "cheap\n"),
        route(
            "GET t.lab/login",
            &[],
            &[],
            200,
            &["Set-Cookie: id=7"],
            "in\n",
        ),
        route(
            "GET t.lab/login302",
            &[],
            &[],
            302,
            &["Set-Cookie: id=7", "Location: /me"],
            "",
        ),
        route("GET t.lab/me", &["Cookie: id=7"], &[], 200, &[], "me\n"),
        route("GET t.lab/me", &[], &[], 401, &[], "who\n"),
        route("GET t.lab/s?q=a%20b", &[], &[], 200, &[], "spaced\n"),
        route(
            "POST t.lab/msg",
            &[],
            &["msg=a+b%26c"],
            200,
            &[],
            "message\n",
        ),
    ];
    for (line, want) in THIRD_CURL {
        let got = plain(
            &Session::new(&def, Limits::default())
                .unwrap()
                .run(line)
                .text,
        );
        assert_eq!(got, *want, "{line}");
    }
}

/// 3단계 문법·명령에도 상한이 있고, 링크·별명·함수로 목표를 흉내 낼 수 없다.
#[test]
fn stage_three_stops_and_cannot_cheat() {
    let started = std::time::Instant::now();
    let max = Limits::default().max_output + 400;
    for (line, want) in [
        ("while true; do :; done", "멈췄어요"),
        ("while true; do echo yyyyyyyyyyyyyyyy; done", "멈췄어요"),
        ("for ((;;)); do x=1; done", "멈췄어요"),
        ("f() { f; }; f", "nesting level exceeded"),
        ("f() { f | f; }; f", "멈췄어요"),
        ("f() { echo $(f); }; f", "멈췄어요"),
        ("alias a=b b=a\na", "command not found"),
        (
            "ln -s a b; ln -s b a; cat a",
            "Too many levels of symbolic links",
        ),
        ("mkdir d; ln -s .. d/up; tree d", "up -> .."),
        ("sudo ls", "not in the sudoers file"),
        ("su", "Authentication failure"),
        ("chown root a.txt", "Operation not permitted"),
        ("tar xf a.tar", "범위 밖"),
        ("date", "Wed Dec  9 09:00:00 KST 2026"),
        ("ps", "bash"),
        ("df -h", "/dev/sda1"),
        ("env | grep -c CARGO", "0"),
        ("printf '%s' x | grep -E '((x|x)*)*y\\1'", ""),
    ] {
        let mut s = session(true);
        let out: String = line.split('\n').map(|l| s.run(l).text).collect();
        assert!(out.contains(want) && out.len() < max, "{line}\n{out}");
    }
    assert!(started.elapsed().as_secs() < 40);

    // lab()의 첫 목표: docs/a.txt가 파일로 있을 것.
    for line in [
        "ln -s ../a.txt docs/a.txt",
        "ln -sfn . docs2; rm -r docs; ln -s . docs",
    ] {
        let mut s = Session::new(&crate::tests::lab(), Limits::default()).unwrap();
        s.run(line);
        assert!(!s.goals()[0], "{line}");
    }
    let mut s = Session::new(&crate::tests::lab(), Limits::default()).unwrap();
    s.run("cp a.txt docs/");
    assert!(s.goals()[0]);

    // 별명·함수 이름은 그 명령을 실행한 것이 아니다. 안에서 진짜로 돌면 실행한 것이다.
    let ran = |lines: &[&str]| {
        let mut s = session(true);
        lines.iter().for_each(|l| {
            s.run(l);
        });
        s.ran().map(String::from).collect::<Vec<_>>()
    };
    assert!(!ran(&["alias whoami=true", "whoami"]).contains(&"whoami".into()));
    assert!(!ran(&["whoami() { true; }; whoami"]).contains(&"whoami".into()));
    assert!(!ran(&["if false; then whoami; fi"]).contains(&"whoami".into()));
    assert!(!ran(&["type whoami; which whoami; man whoami"]).contains(&"whoami".into()));
    assert!(ran(&["f() { whoami; }; f"]).contains(&"whoami".into()));
    assert!(ran(&["tac a.txt"]).contains(&"cat".into()));
}

/// 반복·함수·별명으로도 가짜 서버에는 한 줄에 20번까지만 묻는다(보스 무차별 대입 방지).
#[test]
fn stage_three_cannot_brute_force_the_server() {
    let mut def = crate::tests::lab();
    def.http = vec![RouteDef {
        on: "POST t.lab/open".into(),
        need: Vec::new(),
        form: vec!["code=631".into()],
        status: 200,
        headers: Vec::new(),
        body: "열렸습니다".into(),
        sql: None,
    }];
    let ask = "curl -s -d code=$n t.lab/open";
    let lines = [
        format!("for n in {{600..700}}; do {ask}; done"),
        format!("n=600; while [ $n -lt 700 ]; do n=$((n+1)); {ask}; done"),
        format!("f() {{ n=$1; {ask}; [ $1 -lt 700 ] && f $(($1+1)); }}; f 600"),
        format!("for n in {{600..700}}; do echo $({ask}); done"),
    ];
    for line in &lines {
        let out = Session::new(&def, Limits::default())
            .unwrap()
            .run(line)
            .text;
        assert!(!out.contains("열렸습니다"), "{line}\n{out}");
    }
    let mut s = Session::new(&def, Limits::default()).unwrap();
    s.run(&format!(
        "alias t='n=$((n+1)); {ask}; n=$((n+1)); {ask}; n=$((n+1)); {ask}'"
    ));
    let out = s.run(&format!("n=600; {}", "t;".repeat(15))).text;
    assert!(
        out.contains("20번까지만") && !out.contains("열렸습니다"),
        "{out}"
    );
}

/// 이어 치기: 끝나지 않은 줄은 `> `로 기다리고, Ctrl+C로 버린다.
#[test]
fn stage_three_continuation_prompt() {
    let mut s = session(true);
    assert!(s.run("if true; then").text.contains("이어서 치세요"));
    assert_eq!(s.prompt(), "> ");
    assert_eq!(s.run("echo inside").text, "");
    assert_eq!(s.run("fi").text, "inside\n");
    assert!(s.prompt().ends_with("$ "));
    s.run("cat <<EOF");
    s.run("버릴 줄");
    s.run("\x03");
    assert!(s.prompt().ends_with("$ "));
    assert_eq!(s.run("echo back").text, "back\n");
}

/// 웹 미션의 인젝션 SQL은 sqlite3에 새로 생긴 문법을 여전히 받지 않는다(보스 난이도 유지).
#[test]
fn stage_three_keeps_injection_sql_narrow() {
    for sql in [
        "SELECT a FROM t ORDER BY a",
        "SELECT a FROM t LIMIT 1",
        "SELECT COUNT(*) FROM t",
        "SELECT a FROM t GROUP BY a",
        "SELECT a FROM t WHERE a IS NULL",
        "SELECT a FROM t WHERE a IN ('x')",
    ] {
        assert!(Select::parse(sql).is_err(), "{sql}");
    }
}
