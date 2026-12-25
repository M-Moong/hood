---
id: auth-spraying
title: 비밀번호 뿌리기
order: 2
minutes: 6
---
한 계정에 여러 비밀번호를 넣으면 잠깁니다. 그래서 공격자는 **흔한 비밀번호 하나를 여러 계정에** 한 번씩 씁니다.

```bash
$ curl -d 'id=hana&pw=Welcome2026' hood.lab/login
아이디 또는 비밀번호가 맞지 않습니다.
$ curl -i -d 'id=sora&pw=Welcome2026' hood.lab/login
HTTP/1.1 302 Found
Location: /me
Set-Cookie: session=p7rk2d

```

**이 서버에서는** `302`와 `Set-Cookie`가 나오면 통한 것입니다. 실패에도 `302`와 쿠키를 주는 사이트가 많으니, 실제로는 `Location`이 어디인지와 그 쿠키로 내부 화면이 열리는지 확인합니다. Log 챕터에서 본 흔적을 이번에는 공격 쪽에서 만든 것입니다.

## 탐지

한 출발지의 실패를 **계정 수**로 셉니다. 계정마다 한두 번이라 횟수만 보면 놓칩니다.

## 방어

- 흔하거나 이미 유출된 비밀번호는 정할 때 거절합니다(NIST 800-63B).
- 모두에게 같은 첫 비밀번호를 주지 않습니다. 계정마다 다른 임시 비밀번호를 주고 첫 로그인 때 바꾸게 합니다.
- MFA를 씁니다.
