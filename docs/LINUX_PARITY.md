# 실습 터미널과 실제 리눅스의 차이

기준은 bash와 GNU 명령이다(macOS 기본 명령은 BSD라 기준으로 쓰지 않는다).
1단계(2026-12)는 셸 문법과 이미 있는 명령을 맞췄고, 2단계(2026-12)는 빠진 명령 우선 1·2를 넣었다.

## 근거

`parity_tests.rs`의 세 표는 공식 `ubuntu:24.04` 이미지(bash 5.2, coreutils 9.4, grep 3.11, sed 4.9, findutils 4.9, mawk 1.3.4)에서
같은 파일·같은 사용자로 한 줄씩 실행한 출력(표준 출력과 오류)과 전부 같다.

- `SHELL`: 1단계 셸 문법.
- `GNU`: 1단계 명령 옵션. 처음에는 문서 기준이었고, 2단계에서 실제로 돌려 확인했다(`grep '['` 문구, `Try '… --help'` 줄을 고침).
- `TOOLS`: 2단계 명령. 기대값 자체를 ubuntu 출력에서 뽑았다.

표에 없는 쓰임과 curl·sqlite3는 문서 기준이다.

화면에는 영어 오류 줄 아래에 `  → 우리말 안내`가 붙는다. 오류를 파일이나 파이프로 보내면 안내 줄은 빠진다.

## 셸 문법

| 입력 | 실제 리눅스 | 이전 Hood | 조치 | 근거 |
|---|---|---|---|---|
| `echo $HOME $USER $PWD`, `${x}`, `${#x}` | 값 | "변수는 지원 안 함" | 지원 | bash |
| `$?` | 직전 종료 코드 | 지원 안 함 | 지원 | bash |
| `x=1`, `x+=2`, `export x=1`, `export -p` | 변수·환경 변수 | 지원 안 함 | 지원 (`export` 추가) | bash |
| `cmd < f`, `<<< 글` | 파일·글을 입력으로 | 지원 안 함 | 지원 | bash |
| `2> f`, `2>/dev/null` | 오류만 파일로 | `2`를 파일 이름으로 읽음 | 지원 | bash |
| `2>&1`, `&> f`, `>&2`, `\|&` | 오류 합치기·바꾸기 | 지원 안 함 | 지원 | bash |
| `> /dev/null`, `cat /dev/null` | 버림, 빈 파일 | "No such file" | 지원 | bash |
| `> f` (명령 없음) | 파일 비우기 | "명령이 비어 있음" | 지원 | bash |
| `sort f > f` | 먼저 비워서 빈 파일 | 정렬됨 | **실제처럼 비운다** | bash |
| `cat a > /root/x` | 못 열면 명령 실행 안 함 | 실행한 뒤 실패 | 실제처럼 | bash |
| `a \|\| b` | 실패하면 b | 지원 안 함 | 지원 | bash |
| `$(cmd)`, `` `cmd` `` | 결과 끼워 넣기 | 지원 안 함 | 지원 | bash |
| `{a,b}`, `{1..5}`, `{01..10..2}` | 펼침 | 글자 그대로 | 지원 (1,000개까지) | bash |
| `[abc]`, `[a-z]`, `[!a]` | 글롭 | `*`, `?`만 | 지원 | bash |
| 맞는 파일이 없는 `*.md` | 글자 그대로 넘어감 | zsh식 "no matches found" | 실제처럼 | bash |
| `\x`, 따옴표 안팎의 확장 | bash 규칙 | 일부 | 지원, `$'\t'` 포함 | bash |
| `# 주석` | 무시 | 글자 그대로 | 지원 | bash |
| `!!`, `!$`, `!3`, `!ca` | 기록 불러오기 | 글자 그대로 | 지원 | 문서 |
| 위쪽 화살표 | 기록 | 지원 | 그대로 | - |
| `for`, `if`, `while`, `$(( ))`, `<<`, `( )`, `&` | 동작 | 뜻 모를 오류 | 안 된다는 것과 대신 쓸 방법 안내 | - |
| `./a.sh`, `/bin/ls` | 실행, 경로 실행 | command not found | `/bin/ls`는 실행, 스크립트는 bash와 같은 오류 | 문서 |

## 명령

근거는 `GNU` 표, curl·sqlite3는 문서다.

| 입력 | 실제 리눅스 | 이전 Hood | 조치 |
|---|---|---|---|
| `명령 --help`, `help 명령` | 도움말 | 지원 안 함 | 우리말 도움말 |
| `-la`처럼 묶기, `--`, `--긴-이름`, `--이름=값` | 동작 | 일부 | 모든 명령에서 지원 |
| `grep '^a' 'a$' 'a.*b' '[0-9]' 'a\|b'` | 기본 정규식 | 글자 그대로 찾아 0건 | 지원 |
| `grep -E -F -P -e -x -q -s -L -H -m` | 동작 | 지원 안 함(`-F` 빼고) | 지원 |
| `grep -A -B -C -3`, `--include`, `--exclude` | 문맥, 파일 고르기 | 지원 안 함 | 지원 |
| `grep '['` | `Unmatched [...`, 코드 2 | 글자 그대로 | 실제 문구 |
| `ls -t -S -F -A`, `--color` | 시각·크기순, 표시 | 지원 안 함 | 지원 (`-t`는 이번에 바꾼 순서) |
| `ls -l 폴더` | 첫 줄 `total N` | 없음 | 추가 (레슨 04·05 예시도 갱신) |
| `head -n -1`, `-q`, `-v`, `--lines=` | 동작 | 지원 안 함 | 지원 |
| `tail -f` | 계속 보기 | 지원 안 함 | 안 되는 이유와 `tail -n` 안내 |
| `wc` 여러 파일·파이프 | GNU 칸 너비 | 너비 다름 | 실제처럼, `-L` 추가 |
| `sort -k -t -h -V -f -b -s -o` | 동작 | `-r -n -u`만 | 지원 |
| `uniq -d -u -i -f -s -w`, `uniq in out` | 동작, 둘째 인자에 저장 | `-c`만, 거절 | 지원 |
| `cut -c -b -s --complement --output-delimiter` | 동작 | `-d -f`만 | 지원 |
| `cat -A -b -E -T -v -s`, `-` | 동작 | `-n`만 | 지원 |
| `echo -e` `\c \x \0` | 동작 | `\n \t \\`만 | 지원 |
| `printf` | bash 내장 | 없음 | 추가 (`-v`, `*` 정밀도 제외) |
| `id -u -g -G -n`, `id root` | 동작 | 지원 안 함 | 지원 |
| `cp -a -p`, `cp -r a/. b`, 있는 폴더에 합치기 | 동작 | 거절·다른 결과 | 지원 |
| `mkdir -m`, `rmdir -p`, `history 5`, `history -c` | 동작 | 지원 안 함 | 지원 |
| `chmod -c -f`, `a+X`, `chmod 7` | 동작 | 지원 안 함 | 지원 |
| `touch 남의파일` | Permission denied | 조용히 성공 | 실제처럼 |
| `cat 파일/` | Not a directory | 읽힘 | 실제처럼 |
| `rm .`, 인자 없는 `rm cp mv mkdir` | 정해진 문구 | 우리말만 | 실제 영어 문구 + 안내 |
| `curl -L -o -f -k -G --data-urlencode -w '%{http_code}'` | 동작 | 지원 안 함 | 지원 (`-w`는 `%{http_code}`만) |
| `sqlite3 db .schema`, `-noheader`, 결과 0건 | 동작, 출력 없음 | 없음, 우리말이 파이프에 섞임 | 지원, 안내는 화면에만 |

## 2단계에서 넣은 명령

| 명령 | 되는 것 | 안 되는 것(안내가 나온다) |
|---|---|---|
| `find` | `-name -iname -type f/d -size -perm -user -empty -maxdepth -mindepth`, `! -not -a -o \( \)`, `-print -delete`, `-exec … {} \;`, `-exec … {} +` | `-mtime -path -regex -printf -ls -prune -print0 -execdir -ok` 등 |
| `less`, `more` | 파일·파이프 내용을 전부 보여 주고 바로 끝난다. `less -N` | 화면 넘기기, 안에서 검색, `q` |
| `man` | `man 명령`: `help 명령`, `명령 --help`와 같은 우리말 설명 | 실제 man 페이지 |
| `true`, `false`, `test`, `[` | `-e -f -d -s -r -w -x -z -n`, `= != < >`, `-eq -ne -lt -le -gt -ge -nt -ot`, `! -a -o \( \)` | `[[ ]]` |
| `sed` | `s///`(`g`, `i`, 숫자, `p`, `&`, `\1`), `p d q`, 줄 번호·`$`·`/정규식/` 주소, 범위, `!`, `-n -E -i -i.bak -e`, `;` | `a i c y r w N`, hold space, `{ }`, `\U` |
| `awk` | `$1 $0 $NF`, `-F -v`, 조건·`/정규식/`·범위, `BEGIN END`, `NR FNR NF FS OFS ORS FILENAME`, 변수·산술·배열, `if`, `for`, `next exit`, `print printf`, `length substr index split toupper tolower int sprintf` | `system()`, `print \| "명령"`, `print > 파일`, `getline`, `while`, `sub gsub match`, 사용자 함수 |
| `tr` | 바꾸기, `-d -s -c`, `a-z`, `[:upper:]` 꼴, `\n \t` | `[x*3]` |
| `tee` | `-a`, 파일 여러 개 | - |
| `xargs` | `-n N`, `-I {}`, `-r`, 따옴표 풀기 | `-0 -P -p -t` |

`find -exec`와 `xargs`는 이 터미널의 명령만 세션 안에서 부른다. `sh`, `cd` 같은 것은 부를 수 없고 실제 프로세스는 뜨지 않는다.

## 일부러 남긴 차이

- `ls`는 한 줄에 하나씩 보여 준다(실제 터미널은 여러 칸).
- `ls -l`의 날짜는 `Dec  9 09:00`으로 고정이다.
- `sort`는 C 로캘(대문자가 먼저)이다. `en_US.UTF-8` 리눅스와 순서가 다를 수 있다.
- `cut -c`는 글자 단위다(GNU는 바이트라 한글이 깨진다).
- 한 명령의 오류는 출력보다 먼저 보인다(`cat a 없는파일 b`, `2>&1` 포함).
- `cp -i`, `rm -i`는 되물을 수 없어 하지 않는다. 지금 있는 폴더는 지우거나 옮길 수 없다.
- 입력 없는 `cat > f`는 파일을 비우지 않고 방법을 알려 준다.
- `sqlite3`는 늘 첫 줄에 열 이름을 보여 준다.
- `이름=값 명령`의 값은 버린다(환경 변수를 읽는 명령이 없다).
- `grep -o`에서 `a|ab`처럼 겹치는 대안은 가장 긴 것이 아니라 앞의 것을 고른다.
- `!!`를 친 뒤 위쪽 화살표는 펼친 명령이 아니라 `!!`를 불러온다(`history`에는 펼친 명령이 남는다).
- setuid·sticky 같은 특수 권한은 없다.
- `find`는 이름순으로 훑는다(실제는 디스크 순서). `awk`의 `for (k in a)`는 처음 나온 순서다(실제는 정해져 있지 않다).
- `awk`, `tr`은 글자 단위다. 정규식은 `grep`과 같은 변환을 써서 `sed`에서도 패턴 안의 `\1`은 안 된다.
- `sed`, `awk`의 오류 문구는 주요한 것만 GNU와 같다(`awk`의 기준 구현 mawk와는 문구가 다르다).
- 미션 채점의 파일 내용 비교는 줄 안의 빈칸 폭을 따지지 않는다(`uniq -c`와 awk로 센 결과를 둘 다 받는다).

## 상한

줄 1,024바이트, 출력 64KB, 중괄호 1,000개, 인자 4,096개, `$( )`는 한 줄에 32개·8겹,
변수는 16KB·128개, 정규식 컴파일 1MB.
`find -exec`·`xargs`가 부르는 명령은 한 줄에 500번(그중 `curl`·`sqlite3`는 20번)·4겹,
`awk`는 문장 200만 개·값 64KB·배열 원소 1만 개·프로그램 1,024바이트.

## 남은 명령

우선 1·2(`find`, `less`/`more`, `man`, `true`/`false`, `test`/`[`, `sed`, `awk`, `tr`, `tee`, `xargs`)는 2단계에서 끝났다.
아래는 아직 `command not found`와 대신 쓸 방법을 보여 준다.

| 우선 | 명령 | 이유 |
|---|---|---|
| 3 | `env`/`printenv`, `unset`, `which`/`type`, `seq`, `nl`, `tac`, `rev`, `basename`/`dirname`, `file`, `stat`, `tree`, `diff` | 자주 확인용으로 친다 |
| 4 | `base64`, `xxd`, `strings`, `md5sum`/`sha256sum`, `date`, `du`/`df`, `ps`, `alias` | 보안 실습 주제가 생기면 |
| 검토 | `sudo`/`su`/`chown`, `ln`, `tar` | 권한·링크 모델이 필요하다 |

문법 후보: `for`/`if`/`while`, `$(( ))`, `<<`, `( )`, `${x:-기본값}`, `grep`의 `\1`.
