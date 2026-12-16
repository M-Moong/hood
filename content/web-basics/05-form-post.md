---
id: web-form-post
title: 폼과 POST
order: 5
minutes: 6
---
주문서나 로그인 창 같은 입력 칸 묶음이 **폼**입니다. 폼 페이지를 받아 보면 무엇을 어디로 보낼지 적혀 있습니다.

```bash
$ curl hood.lab/order
<form action="/order" method="POST">
  메뉴  <input name="menu" value="americano">
  잔 수 <input name="count" value="2">
  <input type="hidden" name="price" value="4500">
  <button>주문</button>
</form>
```

- `action`: 받는 경로
- `method`: 요청 방식. `GET`은 달라는 요청, `POST`는 값을 보내 처리시키는 요청
- `name`과 `value`: 보낼 값의 이름과 내용
- `type="hidden"`: 화면에 안 그리는 칸. 값은 똑같이 전송됩니다

## 직접 보내기

버튼이 하는 일은 `이름=값`을 `&`로 이어 본문에 싣는 것입니다. `curl -d`가 같은 일을 합니다. `&`가 있으니 따옴표로 감쌉니다.

```bash
$ curl -d 'menu=americano&count=2&price=4500' hood.lab/order
주문 완료: americano 2잔, 합계 9000원
```

## 바꿔 보내기

서버는 이 값이 버튼에서 왔는지 `curl`에서 왔는지 모릅니다.

```bash
$ curl -d 'menu=americano&count=2&price=1' hood.lab/order
주문 완료: americano 2잔, 합계 2원
영수증 코드: TRUST-NO-ONE
```

손님 쪽에서 오는 값은 `hidden`까지 전부 바뀔 수 있습니다. 가격은 서버가 자기 기록에서 가져와야 합니다.
