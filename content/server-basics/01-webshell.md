---
id: server-webshell
title: 웹셸 찾아내기
order: 1
minutes: 6
---
**웹셸**은 주소로 부르면 서버가 대신 명령을 돌려 주는 파일입니다. 업로드 검사가 허술하면 사진 대신 이런 파일이 올라갑니다.

## 기록에서 찾기

올린 다음에는 불러야 합니다. `POST` 뒤에 같은 IP가 낯선 파일을 부르는지 봅니다.

```bash
$ grep cmd= access.log
203.0.113.50 - - [09/Dec/2026:02:41:19 +0900] "GET /uploads/avatar.php?cmd=id HTTP/1.1" 200 64
203.0.113.50 - - [09/Dec/2026:02:42:02 +0900] "GET /uploads/avatar.php?cmd=ls+/var/www HTTP/1.1" 200 312
```

## 내용으로 찾기

아직 안 불린 파일은 기록에 없습니다. 웹 폴더 전체에서 명령을 돌리는 말을 찾습니다.

```bash
$ grep -rl 'system(' /var/www/shop
/var/www/shop/assets/.thumb.php
/var/www/shop/uploads/avatar.php
```

`-l`은 맞은 줄 대신 **파일 이름만** 보여 줍니다. 이름이 점(.)으로 시작하는 숨김 파일도 함께 나옵니다. 실제 점검에서는 `eval(`, `shell_exec(` 같은 말도 함께 찾습니다.

## 탐지

웹 폴더에 새 파일이 생기는지 감시하고, 접속 기록에서 낯선 `.php`를 부르는 요청을 봅니다.

## 방어

- 올릴 수 있는 확장자를 **허용 목록**으로 정합니다.
- 올린 파일이 놓이는 폴더에서는 실행하지 않게 설정합니다.
- 찾은 파일은 바로 지우지 말고 웹 폴더 밖으로 옮겨 증거로 남깁니다.
