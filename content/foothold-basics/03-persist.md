---
id: foothold-persist
title: 다시 들어올 문
order: 3
minutes: 7
---
들어온 사람은 비밀번호가 바뀌어도 돌아올 수 있게 문을 남깁니다. 자주 쓰는 곳은 셋입니다.

## uid 0 계정

리눅스는 이름이 아니라 번호로 판단합니다. uid가 0이면 root입니다.

```bash
$ awk -F: '$3 == 0' /etc/passwd
root:x:0:0:root:/root:/bin/bash
sysbak:x:0:0::/var/tmp:/bin/bash
```

## SSH 키

`authorized_keys`에 공개 키가 있으면 비밀번호 없이 들어옵니다. 아는 키 목록과 견줍니다.

```bash
$ diff known-keys.txt /home/deploy/.ssh/authorized_keys
1a2
> ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIZk9 x@203.0.113.50
```

`>`로 시작하는 줄이 목록에 없는 키입니다. 끝의 꼬리표는 누구나 마음대로 적을 수 있으니 키 값으로 판단합니다.

## 서비스 파일

```bash
$ grep ExecStart /etc/systemd/system/*
/etc/systemd/system/backup.service:ExecStart=/usr/local/bin/backup.sh
/etc/systemd/system/nginx.service:ExecStart=/usr/sbin/nginx -g 'daemon off;'
/etc/systemd/system/sys-update.service:ExecStart=/var/tmp/.cache/agent
```

`/tmp`나 `/var/tmp`의 숨김 파일을 돌리는 서비스는 의심합니다.

서비스 파일이 있다고 부팅 때 켜지는 것은 아닙니다. `enable`해 두었거나(`*.wants/` 폴더에 링크가 생깁니다) 다른 유닛·타이머가 불러야 켜집니다. 켜 둔 목록은 `systemctl list-unit-files --state=enabled`로 봅니다. 이 실습 터미널에는 `systemctl`이 없습니다.

## 탐지와 방어

계정·키·서비스 파일의 변경을 감시합니다. root 원격 로그인을 막고, 키 목록을 정기적으로 점검합니다. 하나만 닫으면 남은 문으로 다시 들어옵니다.
