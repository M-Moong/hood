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

## 주소에는 빈칸을 못 넣는다

서버에 보내는 요청의 첫 줄은 `GET /search?q=mocha HTTP/1.1`처럼 **빈칸으로 칸을 나눕니다**. 그래서 주소 안에 빈칸이 있으면 `curl`은 보내지도 않습니다.

```bash
$ curl "hood.lab/search?q=iced latte"
curl: (3) URL rejected: Malformed input to a URL function
  → 주소에는 빈칸을 넣을 수 없어요. 빈칸을 %20으로 바꾸거나 curl -G --data-urlencode '이름=값' 주소 로 보내세요.
```

방법은 둘입니다.

- 빈칸을 `%20`으로 바꿔 적습니다: `"hood.lab/search?q=iced%20latte"`
- `-G --data-urlencode "q=iced latte"`를 쓰면 `curl`이 대신 바꿔 주소 뒤에 붙입니다. 글자를 그대로 칠 수 있어 편합니다.

## 짝을 맞춰 주면

일부러 값을 닫고, 조건을 붙이고, 서버가 뒤에 붙일 `'`와 짝이 맞게 끝내면 문장이 멀쩡하게 돕니다.

```bash
$ curl -i -G --data-urlencode "q=latte' OR name = 'mocha" hood.lab/search
HTTP/1.1 200 OK
X-Debug-Query: SELECT name, price FROM menu WHERE name = 'latte' OR name = 'mocha'

latte | 5000
mocha | 5500
```

검색어였던 글자가 `OR`라는 **명령**이 됐습니다. 이것이 **SQL 인젝션**입니다.

## 참고

- 작은따옴표를 보내려면 주소를 **큰따옴표**로 감쌉니다.
- 주소의 `'`는 그대로 보내도 됩니다. `%27`로 바꿔 적어도 서버에 도착하면 같은 글자입니다.
- 허락 없이 실제 서비스에 시도하면 불법입니다. 이 서버는 앱 안에 만든 가짜입니다.
