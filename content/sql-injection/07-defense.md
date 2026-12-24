---
id: sql-defense
title: 막는 법 (매개변수화 쿼리)
order: 7
minutes: 5
---
지금까지의 공격은 전부 같은 한 줄에서 시작했습니다.

```python
sql = "SELECT name, price FROM menu WHERE name = '" + q + "'"
rows = db.execute(sql)
```

고치는 법도 한 줄입니다. 문장에는 `?` 자리만 두고, 값은 **따로** 넘깁니다.

```python
sql = "SELECT name, price FROM menu WHERE name = ?"
rows = db.execute(sql, [q])
```

DB는 문장의 모양을 먼저 정하고 값을 나중에 받습니다. 값 안에 `'`, `OR`, `--`, `UNION`이 있어도 그냥 글자입니다. 이것이 **매개변수화 쿼리**(파라미터 바인딩)입니다.

## 눈으로 보기

```bash
$ curl -i -G --data-urlencode "q=' OR name = 'mocha" hood.lab/v1/search
HTTP/1.1 200 OK
X-Debug-Query: SELECT name, price FROM menu WHERE name = '' OR name = 'mocha'

mocha | 5500
$ curl -i -G --data-urlencode "q=' OR name = 'mocha" hood.lab/v2/search
HTTP/1.1 200 OK
X-Debug-Query: SELECT name, price FROM menu WHERE name = ?
X-Debug-Values: ' OR name = 'mocha

검색 결과가 없습니다.
```

v2에서는 입력 전체가 "메뉴 이름"이 됐습니다. 그런 이름의 메뉴는 없으니 결과도 없습니다.

## 기억할 것

- 따옴표를 지우거나 `OR`를 막는 식의 걸러 내기는 뚫리고, `devil's latte` 같은 정상 입력을 망칩니다.
- 오류를 숨겨도 블라인드로 읽힙니다.
- 입력이 들어가는 **모든** 문장에 `?`를 씁니다. 로그인, 검색창, 주소의 숫자, 쿠키까지.
