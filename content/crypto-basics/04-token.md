---
id: crypto-token
title: 손님이 고치는 토큰
order: 4
minutes: 7
---
서버가 로그인한 손님에게 "출입증"을 주면, 그 출입증은 **손님 손에** 있습니다.

```bash
$ curl -i -d 'id=rookie&pw=hood1234' hood.lab/login
HTTP/1.1 200 OK
Set-Cookie: token=eyJ1c2VyIjoicm9va2llIiwicm9sZSI6Im1lbWJlciJ9

로그인했습니다. 내 화면은 /me 입니다.
$ echo eyJ1c2VyIjoicm9va2llIiwicm9sZSI6Im1lbWJlciJ9 | base64 -d; echo
{"user":"rookie","role":"member"}
```

출입증 안에 `role`이 적혀 있고 base64일 뿐이라면, 손님은 값을 바꿔 다시 만들 수 있습니다.

## 막는 두 가지 길

- **서버에 세션 두기**: 손님에게는 뜻 없는 번호만 주고, 권한은 서버가 기억합니다.
- **서명 검증**: 내용 뒤에 서버만 만들 수 있는 서명(HMAC 등)을 붙이고 **요청마다 확인**합니다.

## 탐지

서버가 발급한 적 없는 등급, 서명 검증 실패가 늘어나는 것을 기록합니다.

허락 없이 실제 서비스의 토큰을 고치는 것은 불법입니다. 이 서버는 앱 안에 만든 가짜입니다.
