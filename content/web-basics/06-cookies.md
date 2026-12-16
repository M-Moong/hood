---
id: web-cookies
title: 쿠키와 세션
order: 6
minutes: 7
---
HTTP는 앞 요청을 기억하지 못합니다. 방금 로그인했어도 다음 요청에서 서버는 "누구세요?" 상태입니다.

```bash
$ curl -i hood.lab/me
HTTP/1.1 401 Unauthorized

누구세요? 로그인부터 해 주세요.
```

## 번호표 받기

로그인에 성공하면 서버가 **세션**(로그인했다는 기록)을 만들고, 그 번호를 `Set-Cookie` 헤더로 줍니다.

```bash
$ curl -i -d 'id=rookie&pw=hood1234' hood.lab/login
HTTP/1.1 302 Found
Location: /me
Set-Cookie: session=r7k2x9

```

## 번호표 내밀기

브라우저는 받은 값을 **쿠키**로 저장했다가 요청마다 `Cookie` 헤더로 붙입니다. `curl`에서는 `-b`입니다.

```bash
$ curl -b 'session=r7k2x9' hood.lab/me
rookie 님, 안녕하세요.
적립금 1200원
```

## 조심할 것

- 세션 번호를 가진 사람이 곧 그 사람입니다. 쿠키 값을 남에게 보여 주면 안 됩니다.
- 쿠키는 손님 쪽에 있는 글이라 **고칠 수 있습니다.** 등급이나 권한을 `grade=member`처럼 쿠키에 적어 두고 그대로 믿는 서버는 `grade=vip`에도 문을 엽니다.
