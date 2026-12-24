---
id: sql-where
title: 골라 묻기 (WHERE)
order: 2
minutes: 5
---
`FROM 표` 뒤에 `WHERE 조건`을 붙이면 **조건이 참인 줄만** 옵니다.

```bash
$ sqlite3 club.db "SELECT nick FROM members WHERE city = 'daegu'"
doha
```

글자 값은 `'daegu'`처럼 **작은따옴표** 안에 적습니다. 따옴표가 없으면 DB는 그것을 열 이름으로 읽습니다.

```bash
$ sqlite3 club.db "SELECT nick FROM members WHERE city = daegu"
Error: in prepare, no such column: daegu
  → `daegu` 열이 없어요.
```

## 크기로 견주기

숫자는 따옴표 없이 적습니다. 크다 `>`, 작다 `<`, 이상 `>=`, 이하 `<=`, 다르다 `!=`.

```bash
$ sqlite3 club.db "SELECT nick, point FROM members WHERE point < 500"
bomi|450
taeo|120
```

## AND, OR

`AND`는 둘 다 참, `OR`는 둘 중 하나만 참이면 됩니다.

```bash
$ sqlite3 club.db "SELECT nick FROM members WHERE city = 'seoul' AND point < 500"
taeo
$ sqlite3 club.db "SELECT nick FROM members WHERE city = 'daegu' OR point < 200"
doha
taeo
```

`1=1`은 언제나 참입니다. 그래서 `OR 1=1`이 붙은 조건은 **모든 줄**을 돌려줍니다. 기억해 두세요.
