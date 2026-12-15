---
id: log-join-records
title: 두 기록 잇기
order: 7
minutes: 5
---
로그인 기록은 **들어온 시각**을, 웹 기록은 **무엇을 가져갔는지**를 알려 줍니다. 두 파일에 함께 나오는 IP가 둘을 잇는 고리입니다.

연습은 `student` 계정으로 들어온 `198.51.100.23`으로 합니다.

## 같은 IP를 두 파일에서 찾기

```bash
$ grep Accepted /var/log/auth.log | grep 198.51.100.23
Dec  9 12:40:31 hood-server sshd[1442]: Accepted password for student from 198.51.100.23 port 44020 ssh2
$ grep 198.51.100.23 /var/log/access.log
198.51.100.23 [09/Dec 11:47:09] "GET /index.html" 200
198.51.100.23 [09/Dec 12:40:40] "GET /menu.html" 200
198.51.100.23 [09/Dec 12:41:02] "GET /contact.html" 200
198.51.100.23 [09/Dec 12:41:45] "GET /map.html" 200
```

`11:47:09` 요청은 로그인 전이고, `12:40:40`부터가 로그인 뒤의 행동입니다.

## 파일 하나로 잇기

`>`로 먼저 담고 `>>`로 뒤에 붙입니다.

```bash
$ grep Accepted /var/log/auth.log | grep 198.51.100.23 > practice.txt
$ grep 198.51.100.23 /var/log/access.log >> practice.txt
$ wc -l practice.txt
5 practice.txt
```
