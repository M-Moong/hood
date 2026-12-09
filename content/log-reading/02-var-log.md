---
id: log-var-log
title: /var/log 둘러보기
order: 2
minutes: 6
---
Linux는 로그를 한곳에 모아 둡니다. 보통 `/var/log` 폴더입니다.

```bash
$ ls /var/log
README.txt  auth.log
```

실제 서버에는 파일이 훨씬 많습니다. 자주 보는 것들입니다.

| 파일 | 담긴 내용 |
| --- | --- |
| `auth.log` | 로그인·인증 기록 (누가 들어오려 했는가) |
| `syslog` | 시스템 전반의 일반 기록 |
| `kern.log` | 커널(운영체제 핵심) 메시지 |

이 과정은 보안과 가장 관련이 깊은 `auth.log`를 읽습니다.

## 권한을 먼저 확인하기

`ls -l`로 누가 읽을 수 있는지 봅니다. 권한은 앞 과정에서 배운 대로 읽으면 됩니다.

```bash
$ ls -l /var/log/auth.log
-rw-r----- 1 root adm 5321 Dec  9 18:30 /var/log/auth.log
```

- 주인은 `root`, 그룹은 `adm`
- 그룹(`adm`)은 읽기 가능, 그 밖의 사람은 접근 불가

로그인 기록은 민감한 정보라 아무나 못 보게 막아 둡니다. `Permission denied`가 나오면 내가 `adm` 그룹인지부터 확인하세요.

## 파일 크기 가늠하기

열기 전에 줄 수를 알면 부담이 줄어듭니다. 줄 수는 `wc -l`로 셉니다(4번째 레슨에서 자세히 배웁니다).

```bash
$ wc -l /var/log/auth.log
79 /var/log/auth.log
```

## 정리

- 로그는 `/var/log`에 모여 있다
- 로그인 기록은 `auth.log`
- `ls -l`로 권한을, `wc -l`로 크기를 먼저 가늠한다
