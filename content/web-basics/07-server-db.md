---
id: web-server-db
title: 서버 뒤의 DB
order: 7
minutes: 6
---
메뉴, 회원, 주문 같은 정보는 서버가 **데이터베이스(DB)** 에 표로 담아 둡니다. 요청이 오면 서버는 DB에 물어서 응답을 만듭니다.

```text
브라우저 --요청--> 서버 --질문--> DB
브라우저 <--응답-- 서버 <--대답-- DB
```

DB에 묻는 말이 **SQL**입니다. 연습 서버는 개발자의 실수로 그 질문을 `X-Debug-Query` 헤더에 흘립니다.

```bash
$ curl -i 'hood.lab/search?q=latte'
HTTP/1.1 200 OK
X-Debug-Query: SELECT name, price FROM menu WHERE name = 'latte'

latte 5000
```

## 질문 읽기

- `SELECT name, price`: 이름과 가격을 달라
- `FROM menu`: `menu`라는 표에서
- `WHERE name = 'latte'`: 이름이 latte인 줄만

## 내 입력이 가는 곳

주소의 `?` 뒤는 **쿼리 문자열**, 곧 주소에 실어 보내는 `이름=값`입니다. 그 값이 질문의 `WHERE` 뒤에 끼워집니다.

```bash
$ curl -i 'hood.lab/member?id=2'
HTTP/1.1 200 OK
X-Debug-Query: SELECT nick FROM members WHERE id = 2

별명: rookie
```

`id=2`를 `id=3`으로 바꾸면 질문도 `id = 3`이 되고 다른 사람의 줄이 나옵니다. 값을 고르는 쪽은 손님이기 때문입니다.

글자는 `'latte'`처럼 작은따옴표 안에, 숫자는 `2`처럼 그냥 들어갔습니다. 이 차이를 기억해 두세요. SQL 챕터는 여기서 시작합니다.
