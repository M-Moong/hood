# CHAPTER 03 Web · 04 SQL 풀이 점검 (2026-12-17)

방법: 엔진에 초보자가 칠 법한 변형을 넣어 막히는 곳을 찾고, 고친 뒤 실제 앱 창(WebDriver 자동 입력)에서 16개를 힌트 3단계 정답대로 풀어 모두 CLEAR를 확인했다. 보스는 점검용 풀이를 썼다.
"느낌"은 점검자의 판단이며 실제 초보자를 관찰해 잰 값이 아니다.

## 여러 스테이지에 걸친 문제 (고침)

| 문제 | 고친 내용 |
| --- | --- |
| `curl -i ... > 파일`로 저장하면 헤더가 섞여 목표가 안 켜짐 | 파일이 `HTTP/1.1`로 시작하면 본문만 채점 |
| `%27`, `+` 인코딩이 안 풀림 | 빈칸 없는 값은 DB에 넣기 전에 푼다. 직접 친 `LIKE '%72'`는 그대로 |
| `--header` `--data` `--cookie` `--head` `--include`, `-A`가 거절됨 | 받아 준다 |
| 주소 끝 `/`가 404 | 같은 페이지로 처리 |
| `&`를 따옴표 없이 치면 뜻 모를 안내, `-I -d`는 404 | 무엇을 고쳐야 하는지 안내 |
| `"seoul"`, `substr()`, `count()`, `sqlite3 -header`의 안내가 엉뚱함 | 각각 맞는 안내. 오류를 숨기는 서버도 "실습 범위 밖" 안내는 보여 줌 |
| `sqlite_master`의 `type` 열이 없음 | `WHERE type='table'`이 됨 (`*` 결과는 그대로 2열) |

## Web

| 스테이지 | 풀린 명령 | 느낌 | 발견한 문제와 고친 내용 | 못 고친 것 |
| --- | --- | --- | --- | --- |
| 01 서버에 말 걸기 | `curl hood.lab`, `curl hood.lab/menu > ~/menu.txt`, `echo DEVIL-CHOCO > ~/special.txt` | 쉬움 | **풀 수 없었음**: 정답이 `echo 악마초코`인데 터미널은 한글 입력을 막는다. 특선 이름을 `DEVIL-CHOCO`로 바꾸고, 정답 힌트는 ASCII여야 한다는 테스트 추가 | |
| 02 세 자리 대답 | `curl -i hood.lab/staff`, `curl -i hood.lab/coupon`, `curl hood.lab/winter/coupon` | 적당 | 레슨의 403 설명 "누구든 간에 안 줌"이 부정확 → "알아들었지만 너에게는 안 줌" | `-L`은 미지원(안내 있음) |
| 03 봉투에 적힌 것들 | `curl -v hood.lab`, `curl -I hood.lab`, `curl -H 'User-Agent: HoodPhone' hood.lab/stamp` | 적당 | `-H`가 브리핑에 없어 추가. 값 대신 `User-Agent:`, `Server:`까지 적으면 한마디 | |
| 04 링크 없는 방 | `curl hood.lab/test-kitchen`, `curl hood.lab/robots.txt > ~/robots.txt`, `curl hood.lab/backstage/schedule` | 쉬움 | 없음 | |
| 05 가격은 누가 정하나 | `curl hood.lab/order`, `curl -d 'menu=americano&count=2&price=1' hood.lab/order` | 적당 | 따옴표 없는 `&` 안내 개선 | |
| 06 번호표 | `curl -i -d 'id=rookie&pw=hood1234' hood.lab/login`, `curl -b 'session=r7k2x9; grade=vip' hood.lab/lounge` | 적당 | 쿠키 두 개를 잇는 `;` 꼴이 힌트에만 있어 브리핑에 추가. 따옴표 없이 치면 한마디 | `-c` 쿠키 파일 미지원(안내 있음) |
| 07 입력이 닿는 곳 | `curl -i 'hood.lab/search?q=latte'`, `... \| grep X-Debug-Query > ~/query.txt`, `curl -i 'hood.lab/member?id=1'` | 쉬움 | 없음 | 표 이름을 `MENU`로 적으면 불인정 |
| 보스 WEBHOOD | robots.txt → `/attic` 301 → 잡힌 User-Agent → 숨은 `gate` 칸 로그인 → `role=keeper` → `order?id=1337` | 적당~어려움 | `-A`, 끝 `/` 허용 | |

## SQL

| 스테이지 | 풀린 명령 | 느낌 | 발견한 문제와 고친 내용 | 못 고친 것 |
| --- | --- | --- | --- | --- |
| 01 표에 묻기 | `sqlite3 shop.db .tables`, `sqlite3 shop.db "SELECT name, price FROM menu" > ~/price.txt` | 쉬움 | 진짜 `sqlite3`는 기본으로 열 이름을 안 찍는다는 설명을 레슨에 추가 | |
| 02 골라 묻기 | `sqlite3 club.db "SELECT nick FROM members WHERE city = 'busan' AND point > 1000" > ~/target.txt` | 쉬움 | `AND`를 브리핑에 추가, `"seoul"`로 치면 작은따옴표 안내 | |
| 03 따옴표 하나 | `curl "hood.lab/search?q='"`, `curl "hood.lab/search?q=' OR 'a'='a" > ~/all.txt` | 적당 | "네 글자를 … 끼운다"(네 개로 읽힘) → "네가 친 글자를". 걸릴 수 없던 실수 대사 수정 | |
| 04 열려라, 로그인 | `curl -d "id=admin' --&pw=x" hood.lab/login > ~/admin.txt`, `curl -d "id=' OR role = 'staff' --&pw=x" ...` | 적당 | 브리핑대로 `-i`를 붙여 저장하면 불인정(위에서 고침). 대표 공격 `' OR 1=1 --`가 세 명을 모두 출력해 admin 목표 실패 → 진짜 로그인처럼 첫 줄만 | |
| 05 옆 표까지 | `curl "hood.lab/search?q=' UNION SELECT name, sql FROM sqlite_master --" > ~/tables.txt`, `... owner, door_key FROM backroom --` | 어려움 | `sqlite_master`가 힌트에만 있어 브리핑에 추가 | `UNION ALL`, `NULL`, `ORDER BY` 미지원(안내 있음) |
| 06 예, 아니오 | `curl "hood.lab/exists?id=admin' AND pin LIKE '4%" > ~/yes.txt`, `... pin = '472` | 적당 | `LIKE`를 브리핑에 추가. 질문 없이 `?id=admin`, `?id=nobody`만 저장해도 달성 → 그 줄에서 pin을 물어야 인정 | |
| 07 값은 값으로 | `curl "hood.lab/v1/search?q=' OR 1=1 --" > ~/v1.txt`, `.../v2/...`, `curl "hood.lab/v2/search?q=devil's latte" > ~/devil.txt` | 쉬움 | 아무 검색어로 v2를 쳐도 달성 → `OR`가 든 검색어여야 인정 | |
| 보스 SQHOOD | `item?id=13 --` → `UNION ... payouts_old` → `id=') OR role = 'cashier' AND active = '1' --` → `code LIKE '6%` → `-d code=631` | 어려움 | **풀 수 없었음**: 매물 제목(한글)을 적어야 했다 → 응답 본문 저장으로 변경. **로그인에 실패해도 `Set-Cookie`를 줌** → 실패·오류 응답에서는 쿠키 제거 | 금고의 열 이름 `code`는 로그의 `form: code=`에서 짐작해야 함(보스라 둠) |

## 남는 한계

- 터미널은 한글을 받지 않는다(기존 설계). 새 미션의 정답에 한글을 넣으면 테스트가 실패한다.
- 흉내 SQL은 `SELECT`, `WHERE`, `AND`/`OR`, `LIKE`, `UNION`만 해석한다.
