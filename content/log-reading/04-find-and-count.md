---
id: log-find-count
title: grep과 파이프로 찾고 세기
order: 4
minutes: 10
---
수천 줄 중에서 필요한 줄만 뽑고, 몇 줄인지 세는 법을 배웁니다.

## 성공과 실패 구별

로그인 결과는 메시지 첫머리로 구별합니다.

| 메시지 | 뜻 |
| --- | --- |
| `Accepted password` | 로그인 **성공** |
| `Failed password` | 비밀번호가 틀려 **실패** |
| `Invalid user` | 존재하지 않는 계정으로 시도 |

실패는 한 번쯤 실수일 수 있습니다. 하지만 **짧은 시간에 반복**되면 의심해야 합니다.

## grep: 글자가 든 줄 찾기

`grep 글자 파일`은 그 글자가 들어 있는 **줄만** 보여 줍니다.

```bash
$ grep "Failed password for student" /var/log/auth.log
Dec  9 12:40:03 hood-server sshd[1388]: Failed password for student from 198.51.100.23 port 44012 ssh2
Dec  9 12:40:09 hood-server sshd[1417]: Failed password for student from 198.51.100.23 port 44014 ssh2
Dec  9 12:40:15 hood-server sshd[1424]: Failed password for student from 198.51.100.23 port 44018 ssh2
```

- 대소문자를 구별합니다. 구별하지 않으려면 `-i`를 붙입니다: `grep -i failed 파일`
- 공백이 든 글자는 따옴표로 묶습니다: `grep "Failed password" 파일`
- 찾은 줄 앞에 줄 번호를 붙이려면 `-n`을 씁니다.

## wc -l: 줄 세기

`wc -l`은 줄 수를 셉니다. 파일 이름을 주면 그 파일의 줄 수가 나옵니다.

```bash
$ wc -l /var/log/auth.log
78 /var/log/auth.log
```

## 파이프 `|`: 결과를 다음 명령에 넘기기

`|`는 앞 명령의 **출력을 뒤 명령의 입력**으로 넘깁니다. 명령을 레고처럼 이을 수 있습니다.

```bash
$ grep Failed /var/log/auth.log | wc -l
39
```

"실패 줄만 뽑아서, 그 줄 수를 센다"는 뜻입니다. 몇 개든 이어 붙일 수 있습니다.

```bash
$ grep Failed /var/log/auth.log | grep 198.51.100.23 | wc -l
3
```

첫 `grep`이 실패 줄을 거르고, 두 번째 `grep`이 그중 특정 IP가 든 줄만 남기고, `wc -l`이 센다는 뜻입니다. 이렇게 조건을 하나씩 더해 범위를 좁히는 것이 로그 분석의 기본기입니다.

## 요령

- 먼저 `head`로 모양을 보고, `grep`으로 줄이고, `wc -l`로 센다.
- 한 번에 맞히려 하지 말고 결과를 보며 조건을 바꾼다.
- 결과를 파일에 남기려면 `>`를 쓴다: `echo 값 > 파일이름`

## 정리

- `grep 글자 파일`: 줄 찾기, `wc -l`: 줄 세기
- `|`로 이으면 "찾고 → 거르고 → 세기"가 한 줄에 된다
- `Accepted`는 성공, `Failed`는 실패
