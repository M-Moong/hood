---
id: foothold-enum
title: 먼저 둘러보기
order: 1
minutes: 6
---
낮은 권한 계정을 얻은 공격자는 먼저 자기가 누구이고 주변에 무엇이 있는지 봅니다. 점검하는 사람도 같은 눈으로 봐야 합니다.

```bash
$ id
uid=1000(rookie) gid=1000(rookie) groups=1000(rookie)
$ cat /etc/passwd
root:x:0:0:root:/root:/bin/bash
daemon:x:1:1:daemon:/usr/sbin:/usr/sbin/nologin
www-data:x:33:33:www-data:/var/www:/usr/sbin/nologin
sshd:x:104:65534::/run/sshd:/usr/sbin/nologin
rookie:x:1000:1000::/home/rookie:/bin/bash
minji:x:1001:1001::/home/minji:/bin/bash
deploy:x:1002:1002::/home/deploy:/bin/sh
```

`/etc/passwd`는 누구나 읽는 계정 목록입니다. `:`로 나뉜 일곱 칸 중 셋째가 uid, 마지막이 로그인 셸입니다. `nologin`이면 로그인하지 않는 계정입니다.

## 열어 둔 파일

```bash
$ find /home -type f -perm -o+r
/home/minji/todo.txt
```

`-perm -o+r`은 "남(others)에게 읽기가 켜진 것"입니다.

## 탐지

한 계정이 짧은 시간에 `id`, `/etc/passwd`, `find`를 몰아 치는 것은 둘러보기의 흔한 모습입니다.

## 방어

- 홈 폴더는 주인만 들어가게 좁힙니다.
- 비밀번호는 파일에 적지 않습니다. 적었다면 `chmod 600`, 그리고 바꿉니다.
