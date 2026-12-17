---
id: web-status-codes
title: 상태 코드
order: 2
minutes: 5
---
서버는 응답의 첫 줄에 **세 자리 숫자**로 결과를 먼저 말합니다. 이것이 상태 코드입니다. `curl`은 평소 본문만 보여 주고, `-i`를 붙이면 첫 줄과 헤더까지 보여 줍니다.

```bash
$ curl -i hood.lab/staff
HTTP/1.1 403 Forbidden

페이지를 보여 드릴 수 없습니다.
$ curl -i hood.lab/event
HTTP/1.1 404 Not Found

페이지를 보여 드릴 수 없습니다.
```

본문은 똑같지만 뜻은 다릅니다. 앞은 **있는데 안 주는 것**이고, 뒤는 **없는 것**입니다.

## 자주 보는 코드

| 코드 | 뜻 |
|---|---|
| `200` | 됨 |
| `301` `302` | 다른 주소로 가라 (새 주소는 `Location` 헤더) |
| `400` | 요청을 못 알아들음 |
| `401` | 누구인지 모르겠음, 로그인 필요 |
| `403` | 알아들었지만 너에게는 안 줌 |
| `404` | 그런 페이지 없음 |
| `500` | 서버 안에서 오류 |

## 이사 간 페이지

```bash
$ curl -i hood.lab/coupon
HTTP/1.1 301 Moved Permanently
Location: http://hood.lab/winter/coupon

```

브라우저는 `Location`을 보고 알아서 다시 요청합니다. `curl`은 따라가지 않으므로 그 주소를 직접 요청하면 됩니다.
