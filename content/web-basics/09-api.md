---
id: web-api
title: API와 옛 버전
order: 9
minutes: 6
---
**API**는 화면 없이 프로그램끼리 데이터를 주고받는 창구입니다. 대답은 보통 **JSON**(`{ "이름": 값 }` 꼴의 글)입니다.

```bash
$ curl hood.lab/api/v2/menu
{ "menu": ["latte", "mocha"] }
```

## 문서와 버전

API는 주소에 `v1`, `v2`처럼 버전을 적곤 합니다. 새 버전을 내고 옛 버전을 끄지 않으면, **고친 문제가 옛 창구에는 그대로** 남습니다. 문서의 `deprecated`(쓰지 말 것) 목록은 점검할 때 꼭 봅니다.

## GET과 POST

같은 주소라도 방식에 따라 대답이 다릅니다. `-d`를 붙이면 POST입니다.

```bash
$ curl -i hood.lab/api/v1/users
HTTP/1.1 405 Method Not Allowed

{ "error": "use POST" }
```

## 탐지와 방어

- **탐지**: 옛 버전 경로의 요청, 번호를 차례로 바꾸는 요청
- **방어**: 창구 목록을 관리하고 안 쓰는 것은 실제로 내리기, 모든 버전에 같은 인증·권한 검사

허락받지 않은 서비스의 API를 훑는 것은 불법입니다.
