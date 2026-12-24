---
id: sql-select
title: 표에 묻기 (SELECT)
order: 1
minutes: 5
---
**데이터베이스(DB)** 는 정보를 표로 담아 두는 곳입니다. 가로 한 줄이 한 건, 세로 한 칸(열)이 한 항목입니다. DB에 묻는 말이 **SQL**입니다.

이 실습에서는 `sqlite3`로 묻습니다. 파일 이름 뒤에 물을 말을 적습니다.

```bash
$ sqlite3 shop.db .tables
menu   staff
```

## SELECT 무엇을 FROM 어디서

`*`는 모든 열입니다. SQL 문장은 통째로 **큰따옴표** 안에 넣습니다.

```bash
$ sqlite3 shop.db "SELECT * FROM staff"
hoodman|owner
minji|barista
```

칸은 `|`로 나뉩니다. 열 이름은 기본으로 나오지 않고 `-header`를 붙이면 첫 줄에 보입니다.

```bash
$ sqlite3 -header shop.db "SELECT * FROM staff"
name|job
hoodman|owner
minji|barista
```

## 열 고르기

`*` 자리에 열 이름을 적으면 그 열만 옵니다. 둘 이상은 쉼표로 잇습니다.

```bash
$ sqlite3 shop.db "SELECT name FROM staff"
hoodman
minji
```

SQL 낱말은 소문자로 써도 됩니다. 이 실습의 `sqlite3`는 읽기(`SELECT`)만 할 수 있습니다.
