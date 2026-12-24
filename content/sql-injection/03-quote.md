---
id: sql-quote
title: 따옴표 하나
order: 3
minutes: 5
---
서버는 검색어를 받아 SQL 문장을 만듭니다. 많은 사고는 그 방법이 **글자 이어 붙이기**여서 납니다.

```python
sql = "SELECT name, price FROM menu WHERE name = '" + q + "'"
```

연습 서버는 완성된 문장을 `X-Debug-Query` 헤더로 흘려 줍니다.

```bash
$ curl -i "hood.lab/search?q=mocha"
HTTP/1.1 200 OK
X-Debug-Query: SELECT name, price FROM menu WHERE name = 'mocha'

mocha | 5500
```

## 입력에 따옴표가 들어 있으면

검색어로 `it's`를 보내면 그 `'`가 값을 일찍 닫습니다. 남는 따옴표의 짝이 안 맞아 문장이 깨집니다.

```bash
$ curl -i "hood.lab/search?q=it's"
HTTP/1.1 500 Internal Server Error
X-Debug-Query: SELECT name, price FROM menu WHERE name = 'it's'

SQL error: near "s": syntax error
  → 문법 오류: 문자열의 따옴표(')가 닫히지 않았어요.
```

## 짝을 맞춰 주면

일부러 값을 닫고, 조건을 붙이고, 서버가 뒤에 붙일 `'`와 짝이 맞게 끝내면 문장이 멀쩡하게 돕니다.

```bash
$ curl -i "hood.lab/search?q=latte' OR name = 'mocha"
HTTP/1.1 200 OK
X-Debug-Query: SELECT name, price FROM menu WHERE name = 'latte' OR name = 'mocha'

latte | 5000
mocha | 5500
```

검색어였던 글자가 `OR`라는 **명령**이 됐습니다. 이것이 **SQL 인젝션**입니다.

## 참고

- 작은따옴표를 보내려면 주소를 **큰따옴표**로 감쌉니다.
- 실습의 `curl`은 주소의 빈칸과 `'`를 그대로 보냅니다. 진짜 요청에서는 `%20`, `%27`처럼 바꿔 적는데, 서버에 도착하면 같은 글자입니다.
- 허락 없이 실제 서비스에 시도하면 불법입니다. 이 서버는 앱 안에 만든 가짜입니다.
