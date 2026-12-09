---
id: select-where
title: SELECT와 WHERE로 찾기
order: 2
minutes: 8
---
데이터를 꺼내는 기본 문장은 `SELECT`입니다. 아래 예제는 앞 레슨의 가상 `users` 테이블을 씁니다.

## 전부 꺼내기

```sql
SELECT * FROM users;
```

`*`는 모든 열, `FROM users`는 `users` 테이블에서라는 뜻입니다. 끝의 `;`는 문장의 끝 표시입니다.

## 조건으로 좁히기: WHERE

```sql
SELECT * FROM users WHERE username = 'alice';
```

`WHERE` 뒤의 조건이 **참인 행만** 나옵니다. 글자 값은 **작은따옴표**(`'`)로 감쌉니다. 결과는 alice 행 1개입니다.

## AND와 OR

`AND`는 두 조건이 **모두** 참이어야 합니다.

```sql
SELECT * FROM users WHERE username = 'alice' AND role = 'member';
```

`OR`는 **하나라도** 참이면 됩니다.

```sql
SELECT * FROM users WHERE username = 'alice' OR username = 'bob';
```

결과는 alice와 bob, 2행입니다.

## 항상 참인 조건

`1 = 1`은 언제나 참입니다. 그래서 아래 쿼리는 행을 거르지 못하고 3행 모두 돌려줍니다.

```sql
SELECT * FROM users WHERE 1 = 1;
```

`OR`로 이런 조건이 붙으면 다른 조건이 무엇이든 결과는 참입니다. 기억해 두세요. 뒤에서 다시 나옵니다.

## 주석

SQL에서 `--` 뒤의 글은 **주석**입니다. DB는 그 줄의 나머지를 없는 셈 칩니다.

```sql
SELECT * FROM users WHERE username = 'alice'; -- 여기부터는 무시됨
```
