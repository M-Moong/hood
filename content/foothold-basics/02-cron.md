---
id: foothold-cron
title: 예약 작업의 허점
order: 2
minutes: 7
---
**cron**은 정해진 때에 명령을 돌립니다. `/etc/cron.d/`의 줄은 다음 순서입니다.

`분 시 일 월 요일 계정 명령`

```bash
$ cat /etc/cron.d/cleanup
# 분 시 일 월 요일 계정 명령
*/5 * * * * root /opt/jobs/cleanup.sh
```

`*/5`는 "5분마다"입니다. 여섯째 칸이 `root`면 그 스크립트의 내용이 곧 root의 명령입니다.

이 실습은 `/etc/cron.d/`를 봅니다. 실제 점검에서는 `/etc/crontab`, `/etc/cron.daily/` 같은 폴더, 계정별 `crontab -l`, `systemctl list-timers`도 모두 봅니다. 공격자는 계정의 crontab에도 작업을 심습니다.

## 파일 권한

```bash
$ ls -l /opt/jobs/cleanup.sh
-rwxrwxrwx 1 root root 31 Dec  9 09:00 /opt/jobs/cleanup.sh
```

마지막 세 글자가 `rwx`면 누구나 내용을 고칠 수 있습니다.

## 폴더 권한

파일이 잠겨 있어도 **폴더**에 쓸 수 있으면 파일을 지우고 같은 이름으로 새로 만들 수 있습니다. 폴더 자체는 `ls -ld`로 봅니다. 단, 권한 끝이 `t`(sticky)인 폴더(`/tmp`)에서는 남의 파일을 지우거나 이름을 바꿀 수 없습니다.

```bash
$ ls -ld /srv/tools
drwxrwxrwx 2 root root 4096 Dec  9 09:00 /srv/tools
```

## 탐지

cron 설정과 그 스크립트가 바뀌는지 감시합니다.

## 방어

root가 돌리는 스크립트와 그 윗 폴더는 모두 root만 쓸 수 있게 합니다. 남의 서버에서는 찾아도 고쳐 보지 않고 알립니다.
