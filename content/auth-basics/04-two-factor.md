---
id: auth-two-factor
title: 2단계 인증을 건너뛰기
order: 4
minutes: 6
---
2단계 인증은 화면 순서가 아니라 **서버의 확인**입니다.

```bash
$ curl -i -d 'id=mina&pw=mina-pass-7' hood.lab/login
HTTP/1.1 302 Found
Location: /otp
Set-Cookie: session=t9v4qe

$ curl -b 'session=t9v4qe' hood.lab/home
mina 님의 받은 편지함
- 급여 계좌 변경 확인 요청
- 서버 접속 비밀번호 공유 (읽지 않음)
```

서버는 비밀번호만 보고 쿠키를 주었고, `/home`은 번호를 넣었는지 묻지 않았습니다. 안내 화면을 건너뛰면 그대로 열립니다.

## 탐지

번호 확인 요청 없이 곧바로 내부 화면을 부르는 세션을 찾습니다.

## 방어

- 2단계를 끝냈다는 표시를 **서버 세션**에 두고, 내부 화면마다 확인합니다.
- 비밀번호만 통과한 세션은 `/otp` 말고는 아무것도 못 하게 합니다.
