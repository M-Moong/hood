---
id: log-auth-line
title: auth.log 한 줄 읽기
order: 3
minutes: 8
---
로그는 처음엔 암호처럼 보입니다. 하지만 한 줄은 **정해진 순서**로 쓰여 있어서, 규칙만 알면 읽힙니다.

```text
Dec  9 08:15:42 hood-server sshd[2210]: Accepted password for alice from 192.0.2.99 port 50122 ssh2
```

## 앞부분: 헤더

| 조각 | 뜻 |
| --- | --- |
| `Dec  9 08:15:42` | **시간**: 12월 9일 08시 15분 42초 |
| `hood-server` | **호스트**: 기록을 남긴 컴퓨터 이름 |
| `sshd[2210]` | **서비스**: 기록을 남긴 프로그램과 그 프로세스 번호 |

`sshd`는 SSH(원격 접속)를 받아 주는 프로그램입니다. 다른 컴퓨터에서 글자 창으로 로그인하는 길이 SSH입니다. `CRON`은 정해진 시간에 작업을 돌리는 프로그램으로, 로그인 기록에 자주 섞여 나오는 잡음입니다.

## 뒷부분: 메시지

`:` 뒤부터가 실제 사건입니다.

```text
Accepted password for alice from 192.0.2.99 port 50122 ssh2
```

- `Accepted password`: 비밀번호로 **로그인 성공**
- `for alice`: 계정(사용자) 이름
- `from 192.0.2.99`: 접속한 **IP 주소**. 접속을 시도한 컴퓨터의 번호입니다.
- `port 50122`: 상대 쪽 연결 번호. 시도마다 바뀌므로 보통 신경 쓰지 않아도 됩니다.

## 한 줄씩 직접 보기

`head`는 앞부분, `tail`은 끝부분을 보여 줍니다. `-n`으로 줄 수를 고릅니다.

```bash
$ head -n 3 /var/log/auth.log
Dec  9 00:17:01 hood-server CRON[1123]: pam_unix(cron:session): session opened for user root(uid=0) by (uid=0)
Dec  9 00:17:01 hood-server CRON[1135]: pam_unix(cron:session): session closed for user root
Dec  9 01:17:01 hood-server CRON[1163]: pam_unix(cron:session): session opened for user root(uid=0) by (uid=0)
$ tail -n 3 /var/log/auth.log
Dec  9 14:05:46 hood-server sshd[1488]: Failed password for invalid user guest from 192.0.2.14 port 38811 ssh2
Dec  9 14:06:02 hood-server sshd[1518]: Failed password for invalid user guest from 192.0.2.14 port 38815 ssh2
Dec  9 18:30:00 hood-server sshd[1524]: Received disconnect from 192.0.2.50 port 51022:11: disconnected by user
```

처음 보는 로그는 이렇게 몇 줄만 열어 **한 줄의 모양**부터 익히세요. 모양을 알아야 어떤 글자로 찾을지 정할 수 있습니다.

## 연습

아래 줄에서 시간, 호스트, 서비스, 계정, IP를 각각 찾아 보세요.

```text
Dec  9 09:01:10 hood-server sshd[2301]: Failed password for bob from 198.51.100.200 port 40001 ssh2
```

답: 시간 `Dec  9 09:01:10`, 호스트 `hood-server`, 서비스 `sshd`, 계정 `bob`, IP `198.51.100.200`. 첫 단어가 `Failed`이니 로그인에 **실패**한 줄입니다.

## 정리

- 한 줄 = 시간 + 호스트 + 서비스 + 메시지
- `from` 뒤가 접속한 IP, `for` 뒤가 계정
- 먼저 `head`/`tail`로 몇 줄만 보고 모양을 익힌다
