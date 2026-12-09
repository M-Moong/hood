---
id: server-builds-query
title: 서버가 쿼리를 만드는 방식
order: 3
minutes: 7
---
로그인 서버는 입력된 아이디와 비밀번호로 쿼리를 **그때그때 만들어야** 합니다. 입력값은 사람마다 다르기 때문입니다.

## 글자를 이어 붙이는 방식

가장 단순한 방법은 쿼리 문자열에 입력값을 **이어 붙이는** 것입니다. 가상의 서버 코드입니다.

```python
query = "SELECT * FROM users WHERE username = '" + username + "'" \
        " AND password = '" + password + "'"
rows = db.execute(query)
if rows:
    print("로그인 성공")
```

사용자가 아이디 `alice`, 비밀번호 `alice-pw-4821`을 넣으면 쿼리는 이렇게 됩니다.

```sql
SELECT * FROM users WHERE username = 'alice' AND password = 'alice-pw-4821'
```

두 조건이 모두 맞는 행이 있으면 로그인 성공입니다. 정상 입력에서는 문제없이 동작합니다.

## 틀린 입력은?

비밀번호가 틀리면 조건을 만족하는 행이 0개라서 로그인이 실패합니다.

```sql
SELECT * FROM users WHERE username = 'alice' AND password = 'wrong'
```

## 숨은 가정

이 코드는 **입력이 아이디나 비밀번호일 거라고 믿고** 있습니다. 하지만 입력 칸에는 무엇이든 쓸 수 있고, 서버는 그 글을 쿼리 문자열의 한 조각으로 그대로 이어 붙입니다.

DB는 "이 부분은 사용자가 넣은 값"이라는 것을 모릅니다. 완성된 글 전체를 SQL로 읽을 뿐입니다. 다음 레슨에서 이것이 왜 위험한지 봅니다.
