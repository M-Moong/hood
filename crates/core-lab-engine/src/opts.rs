//! 옵션 읽기(GNU처럼: 묶어 쓰기, 긴 이름, `--`, 값)와 명령별 `--help`.

/// 지원하지 않는 옵션 안내.
pub(crate) fn unsupported_opt(cmd: &str, opt: &str, allowed: &str) -> String {
    let list: String = allowed
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| format!(" -{c}"))
        .collect();
    let list = if list.is_empty() {
        String::new()
    } else {
        format!(" 지금 되는 옵션:{list}")
    };
    format!(
        "{cmd}: 이 실습에서는 아직 지원하지 않는 옵션이에요: {opt}\n  → 네 실수가 아니라 실습 터미널이 아직 못 하는 거예요.{list}\n"
    )
}

pub(crate) struct Opts {
    /// 나온 순서대로 (옵션, 값).
    pub flags: Vec<(char, String)>,
    pub rest: Vec<String>,
}

impl Opts {
    pub fn has(&self, c: char) -> bool {
        self.flags.iter().any(|f| f.0 == c)
    }

    /// `-i`와 `-f`처럼 서로 덮는 옵션 중 마지막에 적은 것.
    pub fn last(&self, among: &str) -> Option<char> {
        self.flags
            .iter()
            .rev()
            .map(|f| f.0)
            .find(|c| among.contains(*c))
    }

    pub fn value(&self, c: char) -> Option<&str> {
        self.flags
            .iter()
            .rev()
            .find(|f| f.0 == c)
            .map(|f| f.1.as_str())
    }

    pub fn values(&self, c: char) -> impl Iterator<Item = &str> {
        self.flags
            .iter()
            .filter(move |f| f.0 == c)
            .map(|f| f.1.as_str())
    }
}

/// `flags`는 값 없는 옵션, `valued`는 값을 받는 옵션. 긴 이름은 `long`에서 글자로 바꾼다.
/// 긴 이름만 있는 옵션은 입력할 수 없는 제어 문자를 글자로 쓴다.
pub(crate) fn getopt(
    cmd: &str,
    args: &[String],
    flags: &str,
    valued: &str,
    long: &[(&str, char)],
) -> Result<Opts, String> {
    let allowed = format!("{flags}{valued}");
    let missing = |en: String| {
        format!("{cmd}: {en}\n  → 옵션 뒤에 값을 적어 주세요. {cmd} --help 에 설명이 있어요.\n")
    };
    let mut found = Opts {
        flags: Vec::new(),
        rest: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--" {
            found.rest.extend(it.cloned());
            break;
        }
        if let Some(name) = a.strip_prefix("--") {
            let (name, value) = match name.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (name, None),
            };
            let Some(&(_, c)) = long.iter().find(|l| l.0 == name) else {
                return Err(unsupported_opt(cmd, a, &allowed));
            };
            let value = match value {
                Some(v) => v,
                None if valued.contains(c) => it
                    .next()
                    .cloned()
                    .ok_or_else(|| missing(format!("option '--{name}' requires an argument")))?,
                None => String::new(),
            };
            found.flags.push((c, value));
        } else if a.len() > 1 && a.starts_with('-') {
            for (i, c) in a.char_indices().skip(1) {
                if valued.contains(c) {
                    let value = match &a[i + c.len_utf8()..] {
                        "" => it.next().cloned().ok_or_else(|| {
                            missing(format!("option requires an argument -- '{c}'"))
                        })?,
                        v => v.to_string(),
                    };
                    found.flags.push((c, value));
                    break;
                }
                if !flags.contains(c) {
                    return Err(unsupported_opt(cmd, &format!("-{c}"), &allowed));
                }
                found.flags.push((c, String::new()));
            }
        } else {
            found.rest.push(a.clone());
        }
    }
    Ok(found)
}

/// `echo`는 `--help`도 글자 그대로 출력한다(bash 내장).
pub(crate) fn wants_help(name: &str, args: &[String]) -> bool {
    match name {
        "echo" | "true" | "false" | "test" | "[" => false,
        // 뒤에 오는 명령의 `--help`는 그 명령 것이다.
        "printf" | "find" | "xargs" => args.first().is_some_and(|a| a == "--help"),
        _ => args
            .iter()
            .take_while(|a| *a != "--")
            .any(|a| a == "--help"),
    }
}

/// `명령 --help`, `help 명령`의 글.
pub(crate) fn help_of(name: &str) -> Option<&'static str> {
    Some(match name {
        "pwd" => "Usage: pwd [-LP]\n지금 있는 폴더의 전체 경로를 보여 줘요.\n",
        "cd" => {
            "Usage: cd [폴더]\n폴더를 옮겨요. cd 또는 cd ~ 는 내 홈, cd .. 는 위 폴더, cd - 는 직전 폴더.\n"
        }
        "ls" => {
            "Usage: ls [OPTION]... [FILE]...\n파일 목록을 보여 줘요.\n  -a, --all           .으로 시작하는 숨김 파일까지\n  -A, --almost-all    . 과 .. 는 빼고 숨김까지\n  -l                  권한·주인·크기까지 자세히\n  -h                  -l의 크기를 K, M으로\n  -R, --recursive     하위 폴더까지\n  -t                  최근에 바뀐 것부터\n  -S                  큰 것부터\n  -r, --reverse       거꾸로\n  -1                  한 줄에 하나\n  -F, --classify      폴더에 /, 실행 파일에 * 표시\n  -d, --directory     폴더 속이 아니라 폴더 자체\n"
        }
        "cat" => {
            "Usage: cat [OPTION]... [FILE]...\n파일 내용을 차례로 보여 줘요. - 는 표준 입력.\n  -n  모든 줄에 번호      -b  빈 줄 빼고 번호\n  -A  탭(^I), 줄 끝($), 안 보이는 글자까지 (-v -E -T)\n  -s  이어진 빈 줄은 하나로\n"
        }
        "echo" => return None,
        "printf" => {
            "printf: printf 형식 [인자...]\n형식대로 출력해요. %s %d %i %f %x %X %o %c %b %%, 너비와 -, 0 표시를 쓸 수 있어요.\n\\n, \\t 를 알아듣고, 인자가 남으면 형식을 되풀이해요. 줄바꿈은 직접 \\n 으로 적어요.\n"
        }
        "export" => {
            "export: export [-n] [이름[=값]...]\n변수를 환경 변수로 표시해요. 인자가 없거나 -p면 목록을 보여 줘요.\n"
        }
        "mkdir" => {
            "Usage: mkdir [OPTION]... DIRECTORY...\n폴더를 만들어요.\n  -p, --parents  중간 폴더까지, 이미 있어도 괜찮음\n  -m 모드        권한을 정해서\n  -v, --verbose  한 일을 보여 줌\n"
        }
        "touch" => {
            "Usage: touch [OPTION]... FILE...\n빈 파일을 만들거나 수정 시각을 지금으로 바꿔요.\n  -c, --no-create  없는 파일은 만들지 않음\n"
        }
        "mv" => {
            "Usage: mv [OPTION]... SOURCE... DEST\n옮기거나 이름을 바꿔요.\n  -i  덮어쓰기 전에 묻기   -n  덮어쓰지 않기   -f  묻지 않기   -v  한 일 보기\n"
        }
        "cp" => {
            "Usage: cp [OPTION]... SOURCE... DEST\n복사해요.\n  -r, -R  폴더째      -a  폴더째, 권한·시각 그대로      -p  권한·시각 그대로\n  -i  덮어쓰기 전에 묻기   -n  덮어쓰지 않기   -f  묻지 않기   -v  한 일 보기\n"
        }
        "rm" => {
            "Usage: rm [OPTION]... FILE...\n지워요. 되돌릴 수 없어요.\n  -r, -R  폴더째   -f  없어도 조용히   -i  지우기 전에 묻기   -d  빈 폴더   -v  한 일 보기\n"
        }
        "rmdir" => {
            "Usage: rmdir [OPTION]... DIRECTORY...\n빈 폴더를 지워요.\n  -p, --parents  비게 된 윗 폴더도   -v  한 일 보기\n"
        }
        "chmod" => {
            "Usage: chmod [OPTION]... MODE FILE...\n권한을 바꿔요. MODE는 755 같은 숫자나 u+x, go-w, a+rX 꼴.\n  -R  하위까지   -v  모두 알림   -c  바뀐 것만 알림   -f  오류 조용히\n"
        }
        "grep" => {
            "Usage: grep [OPTION]... PATTERNS [FILE]...\n패턴(기본 정규식)에 맞는 줄을 찾아요.\n  -E 확장 정규식  -F 글자 그대로  -P Perl식     -e 패턴(여러 번)\n  -i 대소문자 무시  -v 안 맞는 줄  -w 낱말 통째  -x 줄 통째\n  -n 줄 번호  -c 줄 수  -o 맞은 부분만  -l/-L 맞은/안 맞은 파일 이름\n  -h/-H 파일 이름 빼기/붙이기  -q 조용히  -s 오류 조용히  -m N 최대 N줄\n  -A N 뒤  -B N 앞  -C N 앞뒤 줄도\n  -r 폴더 속까지  --include=*.log  --exclude=*.bak\n"
        }
        "head" => {
            "Usage: head [OPTION]... [FILE]...\n앞쪽 10줄을 보여 줘요.\n  -n N, -N  N줄      -n -N  끝의 N줄만 빼고      -c N  N바이트\n  -q  파일 이름 빼기      -v  파일 이름 붙이기\n"
        }
        "tail" => {
            "Usage: tail [OPTION]... [FILE]...\n뒤쪽 10줄을 보여 줘요.\n  -n N, -N  N줄      -n +N  N번째 줄부터      -c N  N바이트\n  -q  파일 이름 빼기      -v  파일 이름 붙이기\n"
        }
        "wc" => {
            "Usage: wc [OPTION]... [FILE]...\n줄·낱말·바이트 수를 세요.\n  -l 줄  -w 낱말  -c 바이트  -m 글자  -L 가장 긴 줄의 너비\n"
        }
        "sort" => {
            "Usage: sort [OPTION]... [FILE]...\n줄을 정렬해요.\n  -n 숫자  -h 1K, 2M 크기  -V 버전·IP  -f 대소문자 무시  -b 앞 빈칸 무시\n  -r 거꾸로  -u 겹치는 것 빼기  -s 같은 값은 원래 순서\n  -k 칸[,칸]  정렬 기준 칸 (예: -k2,2nr)     -t 글자  칸 구분자\n  -o 파일  결과를 파일에\n"
        }
        "uniq" => {
            "Usage: uniq [OPTION]... [INPUT [OUTPUT]]\n이어진 같은 줄을 합쳐요(먼저 sort).\n  -c 몇 번인지  -d 겹친 줄만  -u 안 겹친 줄만  -i 대소문자 무시\n  -f N 앞 N칸 건너뛰기  -s N 앞 N글자 건너뛰기  -w N N글자만 비교\n"
        }
        "cut" => {
            "Usage: cut OPTION... [FILE]...\n줄에서 일부를 골라요.\n  -f 목록  칸 (-d 글자 로 구분자, -s 구분자 없는 줄 빼기)\n  -c 목록  글자      -b 목록  바이트      --complement  고른 것 빼고\n  --output-delimiter=글\n  목록: 1  1,3  2-4  -3  3-\n"
        }
        "find" => {
            "Usage: find [폴더...] [조건...]\n폴더 속까지 훑어 조건에 맞는 파일과 폴더를 찾아요.\n  -name '*.log'  이름 (-iname 대소문자 무시)   -type f 파일, -type d 폴더\n  -size +1k  크기 (c 바이트, k, M)   -perm 644, -perm -o+w  권한   -user root  주인\n  -empty 빈 것   -maxdepth 1  깊이 제한   ! 또는 -not 반대   -o 또는\n  -exec 명령 {} \\;  하나씩 실행   -exec 명령 {} +  한 번에 실행   -delete 지우기\n예: find . -name '*.txt'   find /srv -type f -perm -o+w\n"
        }
        "xargs" => {
            "Usage: xargs [-n N] [-I {}] [-r] [명령 [인자...]]\n파이프로 받은 낱말을 명령의 인자로 붙여 실행해요. 명령을 안 적으면 echo.\n  -n N   N개씩 나눠 실행   -I {}  한 줄씩 {} 자리에 넣어 실행   -r  입력이 없으면 실행 안 함\n예: find . -name '*.log' | xargs grep Failed\n"
        }
        "sed" => {
            "Usage: sed [-n] [-E] [-i] [-e 명령]... 'script' [FILE]...\n줄을 바꾸거나 골라요.\n  s/옛글/새글/   바꾸기 (뒤에 g 전부, i 대소문자 무시, 2 두 번째만)\n  -n '3p'  3번째 줄만      '2,5d'  2~5번째 줄 빼기      '/fail/d'  맞는 줄 빼기\n  -E 확장 정규식   -i 파일을 직접 고치기   -e 명령 여러 개\n"
        }
        "awk" => {
            "Usage: awk [-F 구분자] [-v 이름=값] 'program' [FILE]...\n줄을 칸으로 나눠 다뤄요. $1 첫 칸, $0 줄 전체, NF 칸 수, NR 줄 번호.\n  awk '{print $1}' 파일                 첫 칸\n  awk -F: '{print $2}' 파일             : 로 나눈 둘째 칸\n  awk '/Failed/ && $2 > 3' 파일         조건에 맞는 줄\n  awk '{s += $2} END {print s}' 파일    합계\n  awk '{n[$1]++} END {for (k in n) print k, n[k]}' 파일   세기\nBEGIN·END, if, for, printf, length, substr, split, toupper 등이 돼요. system()은 없어요.\n"
        }
        "tr" => {
            "Usage: tr [-d] [-s] [-c] 글자들 [새 글자들]\n파이프로 받은 글의 글자를 바꿔요. 파일 이름은 받지 않아요(< 파일).\n  tr a-z A-Z  대문자로   tr '[:upper:]' '[:lower:]'  소문자로\n  -d 지우기   -s 이어진 같은 글자를 하나로   -c 적은 글자 말고 나머지\n"
        }
        "tee" => {
            "Usage: tee [-a] [FILE]...\n받은 글을 화면에 보여 주면서 파일에도 저장해요.\n  -a  덮어쓰지 않고 이어 쓰기\n예: grep Failed auth.log | tee fails.txt\n"
        }
        "less" => {
            "Usage: less [-N] [-S] [FILE]...\n파일을 한 화면씩 봐요. q 로 나가요.\n  Space·b 다음·이전 화면   j·k 한 줄   g·G 처음·끝\n  /글  ?글 찾기   n·N 다음·이전 결과   h 도움말\n  -N  줄 번호   -S  긴 줄 자르기\n"
        }
        "more" => {
            "Usage: more [FILE]...\n파일을 봐요. 화면보다 길면 --More-- 에서 멈춰요.\n  Space 다음 화면   Enter 한 줄   q 그만\n"
        }
        "nano" => {
            "Usage: nano [FILE]\n글을 고치는 편집기예요. 아래 두 줄에 단축키가 있어요(^ 는 Ctrl).\n  Ctrl+O 저장   Ctrl+X 나가기   Ctrl+W 찾기\n  Ctrl+K 줄 자르기   Ctrl+U 붙이기   Ctrl+G 도움말\n"
        }
        "man" => {
            "Usage: man 명령\n명령의 우리말 설명을 보여 줘요. help 명령, 명령 --help 와 같은 글이에요.\n"
        }
        "true" => "true: true\n아무것도 하지 않고 성공해요. 예: rm 없는파일 || true\n",
        "false" => "false: false\n아무것도 하지 않고 실패해요($? 는 1).\n",
        "test" | "[" => {
            "test: test 조건   또는   [ 조건 ]\n조건이 맞으면 성공, 아니면 실패해요. && 와 || 로 이어 써요.\n  -e 있다  -f 파일이다  -d 폴더다  -s 비어 있지 않다  -r -w -x 권한이 있다\n  -z 빈 글  -n 안 빈 글  a = b  a != b  -eq -ne -lt -le -gt -ge 숫자 비교  ! 반대\n예: [ -f memo.txt ] && cat memo.txt\n"
        }
        "env" | "printenv" => "Usage: env   또는   printenv [이름...]\n환경 변수(export 한 변수)를 보여 줘요. printenv USER 처럼 하나만 물을 수도 있어요.\n",
        "unset" => "unset: unset [-f] 이름...\n변수를 지워요. -f는 함수를 지워요. 이름 앞에 $는 붙이지 않아요.\n",
        "alias" => "alias: alias [별명='명령']...\n별명을 만들어요. 인자가 없으면 목록. 만든 별명은 다음 줄부터 써요.\n예: alias ll='ls -l'\n",
        "unalias" => "unalias: unalias [-a] 별명...\n별명을 지워요. -a는 전부.\n",
        "which" => "Usage: which 명령...\n그 명령 파일이 어디 있는지 보여 줘요. cd 처럼 셸 안에 든 명령은 안 나와요.\n",
        "type" => "type: type [-t] 이름...\n그 이름이 명령 파일인지, 셸 명령인지, 별명·함수·예약어인지 알려 줘요.\n",
        "seq" => "Usage: seq [-w] [-s 구분자] [처음 [간격]] 끝\n숫자를 차례로 보여 줘요. -w는 자릿수를 0으로 맞춤.\n예: seq 5   seq 2 2 10\n",
        "nl" => "Usage: nl [-ba] [FILE]...\n줄 번호를 붙여 보여 줘요. 빈 줄은 건너뛰고, -ba는 빈 줄에도.\n",
        "tac" => "Usage: tac [FILE]...\n마지막 줄부터 거꾸로 보여 줘요(cat의 반대).\n",
        "rev" => "Usage: rev [FILE]...\n줄마다 글자를 거꾸로 뒤집어요.\n",
        "basename" => "Usage: basename 경로 [끝말]   basename -a 경로...   basename -s 끝말 경로...\n경로에서 마지막 이름만 남겨요. 예: basename /var/log/auth.log .log\n",
        "dirname" => "Usage: dirname 경로...\n경로에서 마지막 이름을 뺀 폴더 부분만 남겨요.\n",
        "file" => "Usage: file [-b] FILE...\n파일의 종류를 알려 줘요(글, 빈 파일, 폴더, 스크립트, 링크). -b는 이름 빼고.\n",
        "stat" => "Usage: stat [-L] [-c 형식] FILE...\n파일의 크기, 권한, 주인, 시각을 보여 줘요. 시각은 hoodlab의 고정 시각이에요.\n  -c 형식  %n 이름 %s 크기 %a 권한 숫자 %A 권한 글자 %U 주인 %G 그룹 %F 종류 %N 링크 대상\n  -L  링크면 가리키는 파일\n",
        "tree" => "Usage: tree [-a] [-d] [-L N] [폴더...]\n폴더 속 모양을 나뭇가지처럼 그려요. -a 숨김까지, -d 폴더만, -L 2 두 단계까지.\n",
        "diff" => "Usage: diff [-u] [-q] 파일1 파일2\n두 파일의 다른 줄을 보여 줘요. 같으면 아무것도 안 나와요.\n  -u  앞뒤 줄과 함께 -/+ 로   -q  다른지만\n",
        "base64" => "Usage: base64 [-d] [-w N] [FILE]\n글을 base64로 바꾸거나(-d) 되돌려요. -w 0은 줄바꿈 없이.\n예: echo aG9vZAo= | base64 -d\n",
        "xxd" => "Usage: xxd [-p] [-r -p] [FILE]\n내용을 16진수로 보여 줘요. -p 16진수만, -r -p 16진수를 글로 되돌리기.\n",
        "strings" => "Usage: strings [-n N] [FILE]...\n읽을 수 있는 영문·숫자·기호가 N글자(기본 4) 이상 이어진 곳만 뽑아요.\n",
        "md5sum" => "Usage: md5sum [FILE]...\n내용의 MD5 해시를 보여 줘요. 한 글자만 달라도 완전히 달라져요.\n",
        "sha256sum" => "Usage: sha256sum [FILE]...\n내용의 SHA-256 해시를 보여 줘요. 파일이 바뀌었는지 견줄 때 써요.\n",
        "date" => "Usage: date [-u] [+형식]\nhoodlab의 시각을 보여 줘요. 진짜 시각이 아니라 2026-12-09 09:00 KST에 멈춰 있어요.\n형식: %Y %m %d %H %M %S %F %T %s %a %b %Z. 예: date +%F\n",
        "du" => "Usage: du [-s] [-h] [-a] [경로...]\n폴더가 차지하는 크기를 보여 줘요(4K 단위). -s 합계만, -h K·M으로, -a 파일까지.\n",
        "df" => "Usage: df [-h]\n디스크의 남은 자리를 보여 줘요. hoodlab의 가짜 디스크예요. -h는 K·M·G로.\n",
        "ps" => "Usage: ps [aux | -ef | -e]\n돌고 있는 프로그램 목록을 보여 줘요. hoodlab의 가짜 목록이에요.\n",
        "ln" => "Usage: ln -s [-f] 원본 [링크이름]\n원본을 가리키는 심볼릭 링크를 만들어요. -f는 있는 링크를 바꿔요. 하드 링크는 없어요.\n예: ln -s /var/log/auth.log auth\n",
        "sudo" => "Usage: sudo [-u 사용자] [-E] [-n] [--] 명령\n명령을 관리자 권한으로 실행해요. 이 실습에서는 권한을 주지 않고 지금 사용자 그대로 실행해요.\n",
        "whoami" => "Usage: whoami\n지금 사용자 이름을 보여 줘요.\n",
        "id" => "Usage: id [-ugGn] [사용자]\n사용자와 그룹 번호를 보여 줘요.\n",
        "clear" => "Usage: clear\n화면을 지워요.\n",
        "help" => "help: help [명령]\n쓸 수 있는 명령을 보여 줘요.\n",
        "history" => {
            "history: history [-c] [N]\n친 명령을 보여 줘요. -c는 지우기.\n!! 직전 명령, !$ 직전 명령의 마지막 낱말, !3 3번 명령. 위쪽 화살표로도 불러와요.\n"
        }
        "curl" => {
            "Usage: curl [options...] <url>\n  -i 응답 헤더까지  -I 헤더만  -v 보낸 요청까지  -s 조용히\n  -H '이름: 값'  -b '이름=값'  -A 에이전트  -X 메서드\n  -d '이름=값'  --data-urlencode '이름=값'  -G (값을 주소 뒤에)\n  -L 옮겨 간 주소 따라가기  -o 파일  -f 4xx·5xx면 실패  -k
  -c 파일  받은 쿠키 저장   -b 파일  저장한 쿠키 보내기\n  -w '%{http_code}' 상태 코드 출력\n"
        }
        "sqlite3" => {
            "Usage: sqlite3 [-header | -noheader] [-column] 파일 [.tables | .schema [표] | \"SELECT …\"]\n  -header  첫 줄에 열 이름 보이기   -noheader  열 이름 빼기(기본)   -column  표처럼 줄 맞춤\nSELECT에는 WHERE, AND, OR, LIKE, IN, IS NULL, ORDER BY, LIMIT, GROUP BY, COUNT SUM AVG MIN MAX, DISTINCT, UNION을 쓸 수 있어요.\n"
        }
        "ip" => "Usage: ip [-br] [-4] addr [show [dev 이름]]   (줄여서 ip a)\n내 컴퓨터의 네트워크 인터페이스와 주소를 보여 줘요. inet 줄의 10.10.0.5/24는 내 주소/대역이에요.\n  -br  한 줄씩 짧게   -4  IPv4만\n주소를 바꾸는 add·del과 route·link는 아직 없어요.\n",
        "ping" => "Usage: ping [-c 횟수] [-W 초] [-i 초] [-q] 호스트\n호스트가 답하는지 확인해요. 이 실습은 기다리지 않고 바로 결과를 보여 줘요.\n  -c 횟수  그만큼만 보내기(기본 4, 최대 100)   -q  요약만\n호스트는 /etc/hosts의 이름이나 숫자 주소예요. 답이 없으면 100% packet loss.\n",
        "getent" => "Usage: getent hosts [이름 또는 주소...]\n/etc/hosts에서 이름과 주소를 찾아요. 이름만 치면 주소가, 주소를 치면 이름이 나와요. 없으면 아무것도 안 나오고 종료 코드 2예요.\n인자 없이 getent hosts 만 치면 전체 목록이에요.\n",
        "nc" => "Usage: nc [-vzn] [-w 초] 호스트 포트\n포트에 접속해서 서버가 보내는 글(배너)을 보여 줘요. 한 줄을 보내려면 파이프로: echo HELLO | nc 호스트 4444\n  -z  접속만 확인하고 끊기(포트 검사)  -v  결과 설명  -n  이름 말고 숫자 주소만  -w 초  기다릴 시간\n포트는 22 처럼 하나, 20-25 처럼 범위(-z와 함께)로 적어요. 닫힌 포트는 Connection refused.\n",
        "ss" => "Usage: ss [-tulnpa46H]\n내 컴퓨터의 연결과 듣고 있는(LISTEN) 포트를 보여 줘요.\n  -t TCP  -u UDP  -l 듣고 있는 것만  -n 이름 말고 숫자  -p 어떤 프로그램인지(pid)  -a 모두  -4 -6 주소 종류  -H 머리말 빼기\n자주 쓰는 조합: ss -tlnp\n",
        "nmap" => "Usage: nmap [-sn] [-sV] [-Pn] [-n] [-p 포트] 대상...\n대상: 호스트 이름, 주소, 10.10.0.0/24 같은 대역, 10.10.0.1-20 같은 범위.\n  -sn  포트는 안 보고 살아 있는 호스트만 찾기\n  -p 22,80  -p 1-1000  -p-  검사할 포트(기본은 흔한 1000개, -p- 는 65535개 전부)\n  -sV  열린 포트의 서비스 이름과 버전 알아내기   -Pn  살아 있는지 묻지 않고 바로 검사\n  -n  이름 찾기 건너뛰기   -F  가장 흔한 100개 포트만   --open  열린 포트만 보여 주기\n  -oN 파일  결과를 일반 형식으로 저장   -oG 파일  grep하기 좋은 한 줄 형식으로 저장 (파일 대신 - 이면 화면)\n이 실습의 가짜 내부망만 검사해요.\n",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundles_values_and_long_names() {
        let args: Vec<String> = "-rn -k2 x --lines=3 -t : -- -z"
            .split(' ')
            .map(String::from)
            .collect();
        let o = getopt("t", &args, "rn", "ktl", &[("lines", 'l')]).unwrap();
        assert_eq!(o.rest, ["x", "-z"]);
        assert!(o.has('r') && o.has('n'));
        assert_eq!(
            (o.value('k'), o.value('t'), o.value('l')),
            (Some("2"), Some(":"), Some("3"))
        );
        assert!(getopt("t", &["-k".into()], "", "k", &[]).is_err());
    }
}
