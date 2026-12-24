---
id: auth-reset-token
title: 추측되는 재설정 링크
order: 3
minutes: 6
---
비밀번호 재설정 링크의 `token`은 **그 링크를 받은 사람만** 아는 값이어야 합니다.

```bash
$ curl -d 'id=rookie' hood.lab/reset
연습용 메일함: http://hood.lab/reset?token=cm9va2llOjIwMjYxMjA5
$ echo cm9va2llOjIwMjYxMjA5 | base64 -d; echo
rookie:20261209
```

아이디와 날짜를 적은 것이라면 남의 아이디로도 만들 수 있습니다.

## 탐지

재설정 요청과 token 실패가 갑자기 늘어나는 것을 봅니다.

## 방어

- 추측할 수 없는 **긴 난수**를 씁니다.
- 짧은 만료, **한 번만** 쓰기, 비밀번호가 바뀌면 본인에게 알립니다.

점검에서는 화면이 열리는 것으로 증명이 됩니다. 남의 비밀번호를 실제로 바꾸면 안 됩니다.
