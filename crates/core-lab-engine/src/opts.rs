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
        "echo" => false,
        "printf" => args.first().is_some_and(|a| a == "--help"),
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
        "whoami" => "Usage: whoami\n지금 사용자 이름을 보여 줘요.\n",
        "id" => "Usage: id [-ugGn] [사용자]\n사용자와 그룹 번호를 보여 줘요.\n",
        "clear" => "Usage: clear\n화면을 지워요.\n",
        "help" => "help: help [명령]\n쓸 수 있는 명령을 보여 줘요.\n",
        "history" => {
            "history: history [-c] [N]\n친 명령을 보여 줘요. -c는 지우기.\n!! 직전 명령, !$ 직전 명령의 마지막 낱말, !3 3번 명령. 위쪽 화살표로도 불러와요.\n"
        }
        "curl" => {
            "Usage: curl [options...] <url>\n  -i 응답 헤더까지  -I 헤더만  -v 보낸 요청까지  -s 조용히\n  -H '이름: 값'  -b '이름=값'  -A 에이전트  -X 메서드\n  -d '이름=값'  --data-urlencode '이름=값'  -G (값을 주소 뒤에)\n  -L 옮겨 간 주소 따라가기  -o 파일  -f 4xx·5xx면 실패  -k\n  -w '%{http_code}' 상태 코드 출력\n"
        }
        "sqlite3" => {
            "Usage: sqlite3 파일 [.tables | .schema | \"SELECT …\"]\n  -header  열 이름 (이 실습은 늘 첫 줄에 보여 줘요)\n"
        }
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
