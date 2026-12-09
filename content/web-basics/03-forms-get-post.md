---
id: web-forms
title: 폼 전송 — GET과 POST
order: 3
minutes: 8
---
검색창이나 로그인 칸에 글을 적고 버튼을 누르면 브라우저가 입력값을 서버에 **폼(form)**으로 보냅니다. 보내는 방법이 두 가지입니다.

## GET: 주소에 실어 보내기

```http
GET /search?q=hood HTTP/1.1
Host: example.com
```

입력값이 URL 쿼리에 붙습니다. 주소창에 보이고, 기록과 서버 로그에 남고, 링크로 공유됩니다. 조회에 알맞습니다.

## POST: 본문에 실어 보내기

가짜 사이트 `hood.lab`의 로그인 폼을 예로 봅니다.

```http
POST /login HTTP/1.1
Host: hood.lab
Content-Type: application/x-www-form-urlencoded

username=hoodman&password=1234
```

입력값이 주소가 아니라 **본문**에 들어갑니다. 주소창에 안 보이므로 로그인 같은 값 전달에 씁니다. 다만 POST도 암호화되는 것은 아닙니다. 암호화는 `https`가 맡습니다.

## 서버는 입력을 받아서 합니다

서버는 `username`과 `password`를 꺼내 확인하고, 결과에 따라 응답합니다.

```http
HTTP/1.1 401 Unauthorized

로그인 실패: 아이디 또는 비밀번호가 올바르지 않습니다
```

여기서 중요한 사실 하나. **서버는 입력값을 브라우저가 보낸 대로 받습니다.** 브라우저 화면의 입력 칸 제한(글자 수 등)은 요청 자체를 막지 못합니다. 서버는 받은 글을 믿지 말고 다뤄야 하고, 그 이유는 5번 레슨에서 이어집니다.

## 연습

비밀번호를 GET 방식 폼으로 보내면 무엇이 곤란할까요? 위 내용에서 두 가지를 찾아보세요.
