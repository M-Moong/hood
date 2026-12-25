# CURRICULUM — 커리큘럼 설계

> 2026-12-24 작성. 오너가 71개(9챕터)까지의 구성을 승인했고, 묶음 0·1·2까지 71개(9챕터)를 모두 만들었다. 대상은 그대로 **터미널을 처음 쓰는 성인**, 실습은 그대로 앱 안의 시뮬레이션(실제 프로세스·네트워크 없음)이다.

## 0. 요약

| | 챕터 | 일반 미션 | 보스 | 합계 |
|---|---|---|---|---|
| 지금(1.2.0) | 5 | 35 | 5 | 40 |
| 묶음 0·1 | 5 | 47 | 5 | 52 |
| 묶음 2 (지금 코드) | 9 | 62 | 9 | 71 |
| 제안 | 10 | 71 | 10 | 81 |

- 기존 5개 챕터는 순서와 파일 이름을 그대로 두고 뒤에 덧붙인다(진행도 키 유지).
- 새 챕터 5개: 암호와 비밀번호, 로그인과 권한, 서버 파고들기, 침입 이후, 브라우저를 노리는 공격.
- 공격 미션은 **원리·탐지·방어**를 함께 다룬다(카드 본문과 레슨).
- 새 미션 41개 가운데 31개는 지금 엔진으로 되고, 10개는 엔진에 기능이 더 있어야 한다(§8).

## 1. 읽은 자료

| 자료 | 읽은 범위 |
|---|---|
| [OWASP Top 10:2025][top10] | 소개와 10개 항목 구성, 2021 대비 변화 |
| [OWASP WSTG][wstg] ([목차 원본][wstgtoc]) | 목차(시험 항목 이름과 순서). 절 번호는 GitHub 원본 기준. 개별 시험 문서는 읽지 않음 |
| [PortSwigger Web Security Academy][ps] | 전체 주제 목록과 SQLi·인증·경로 탐색·명령 주입·접근 제어·정보 노출·XSS·CSRF·SSRF·업로드·논리 결함 주제 글. 실습(lab)은 풀지 않음 |
| [MITRE ATT&CK][attack] | 전술 목록, 본문에 링크한 기법 페이지 |
| [NIST SP 800-115][nist] | 구성과 검토 기법(§3), 암호 크래킹·모의해킹 단계(§5). 전 절을 정독하지는 않음 |
| [OverTheWire Bandit][bandit] | 0~34단계의 목표와 필요한 명령. [Natas][natas]는 단계 설명이 원래 없음 |
| [HTB Academy 입문 경로][htb] | 12개 모듈의 이름·순서·소개. 모듈 본문은 유료·로그인이라 읽지 않음 |
| [CyLab Security Academy][cylab] (picoCTF의 새 이름으로 보임) | 학습자 안내 페이지의 분야와 경로 예시 |
| [OWASP Cheat Sheet][cs] | 비밀번호 저장, 인증(뿌리기 구분), 권한, 로깅의 해당 부분 |
| [NIST SP 800-63B][nist63] | 비밀번호 차단 목록·조합 규칙 부분 |
| [RFC 9110 §15.5.4][rfc] | 403과 404 |

**읽지 못한 것**

- TryHackMe 공식 경로 페이지: 자동 접속이 거절됨(429). 제3자 요약은 서로 달라 근거로 쓰지 않았다.
- picoCTF Primer와 picoctf.org: 주소가 풀리지 않거나 연결이 끊김. CyLab 안내 페이지만 읽었다.
- ATT&CK T1070.002(로그 삭제) 페이지: 처음에는 빈 응답이었다. 지금은 [T1685.006][t1685]으로 옮겨졌다.
- Hack The Box Starting Point: 찾아 읽지 않았다.

## 2. 다른 과정은 무엇을 어떤 순서로 가르치나

| 과정 | 순서 | Hood에 주는 점 |
|---|---|---|
| [Bandit][bandit] | 파일 읽기 → 조건으로 찾기 → grep·sort·uniq → 인코딩(base64, ROT13, hexdump) → SSH 키 → 네트워크(nc, TLS, nmap) → setuid → cron → git | 셸 다음에 **찾기·인코딩·예약 작업**이 온다. Hood에는 셋 다 없다 |
| [HTB 입문][htb] | Linux → Windows → 명령줄 → Bash 스크립트 → 네트워크 → 트래픽 분석 → AD → 웹 앱 → 웹 요청 | **반복문**과 **트래픽 분석**이 기초에 들어간다 |
| [PortSwigger][ps] | 서버 쪽(SQLi, 인증, 경로 탐색, 명령 주입, 논리, 정보 노출, 접근 제어, 업로드, SSRF …) → 클라이언트 쪽(XSS, CSRF …) → 고급 | 서버 쪽이 먼저, 브라우저 공격이 뒤 |
| [OWASP Top 10][top10] | 접근 제어 실패 1위, 설정 오류 2위, 공급망 3위, 암호 실패 4위, 주입 5위, 인증 실패 7위, 로깅·경보 실패 9위 | Hood는 주입(5위)만 챕터가 있고 **1위가 없다** |
| [WSTG][wstgtoc] | 정보 수집 → 설정 → 계정 → 인증 → 권한 → 세션 → 주입 → 오류 → 암호 → 논리 → 클라이언트 | 웹 챕터들의 순서 근거 |
| [NIST 800-115][nist] | 검토(문서·로그·설정·도청·무결성) → 대상 파악(발견·포트) → 검증(암호 크래킹·침투). 침투는 계획→발견→공격→보고 | **허락 범위**와 **보고**가 기술의 일부다 |
| [ATT&CK][attack] | 정찰 → 초기 침투 → 실행 → 지속 → 권한 상승 → … → 자격 증명 → 발견 → 유출 | Hood는 정찰에서 초기 침투까지만 있다. **침투 이후**가 통째로 없다 |
| [CyLab/picoCTF][cylab] | 암호, 포렌식, 웹, 바이너리, 리버싱 | 암호·포렌식이 입문 분야다 |

## 3. 1.2.0이 가르치던 것과 빈 곳

| 챕터 | 지금 가르치는 것 | 빈 곳 |
|---|---|---|
| Terminal (7+보스) | 프롬프트, 이동, 파일 만들기·옮기기·지우기, 권한 읽고 바꾸기, grep·파이프·리다이렉션 | 파일 찾기(`find`), 반복 |
| Log (7+보스) | auth.log 읽기, head/tail, grep 옵션, 무차별 대입, sort/uniq/cut, 두 기록 잇기 | 뿌리기처럼 조용한 공격, 웹 공격 흔적, 로그 지우기 |
| Network (7+보스) | 주소, hosts, ping, nmap, 배너, ss | 허락 범위, 평문 통신, 기본 비밀번호 |
| Web (7+보스) | curl, 상태 코드, 헤더, 숨은 경로, 폼, 쿠키, 서버 뒤 DB | 접근 제어, API, 설정 오류 |
| SQL (7+보스) | SELECT, WHERE, 따옴표, 로그인 우회, UNION, 블라인드, 매개변수화 | 빼낸 뒤의 일(비밀번호 해시) |

챕터 밖에서 통째로 빈 것: 해시·인코딩·비밀 관리, 인증 공격, 파일·명령·업로드 취약점, 권한 상승과 지속, 브라우저 공격. **방어를 실습하는 미션은 SQL 1개뿐**이고, 탐지는 Log 챕터에만 있다.

## 4. 전체 흐름과 그 이유

| 순서 | 챕터 (track id) | 배우고 나면 | 여기에 두는 이유 |
|---|---|---|---|
| 1 | Terminal | 셸로 파일을 찾고 다룬다 | 모든 챕터의 도구. [Bandit][bandit]·[HTB][htb]도 셸부터 |
| 2 | Log | 기록에서 공격을 알아본다 | 공격을 배우기 전에 **흔적**을 먼저 본다. 뒤의 "탐지"를 읽을 눈. [NIST §3][nist]의 검토 기법 |
| 3 | Network | 허락받은 망에서 무엇이 열렸는지 안다 | [NIST §4][nist]의 대상 파악, ATT&CK 정찰 |
| 4 | Web | HTTP를 직접 말하고, 서버가 손님 값을 믿으면 안 되는 이유를 안다 | [WSTG][wstgtoc]의 정보 수집·설정. 접근 제어를 여기서 시작 |
| 5 | SQL | 입력이 명령이 되는 것을 만들고 막는다 | [PortSwigger][ps]가 입문 첫 주제로 권함. 끝에서 해시가 나온다 |
| 6 | 암호와 비밀번호 (`crypto`) | 인코딩·해시·암호화를 가르고 비밀이 새는 곳을 찾는다 | 5의 마지막 해시에서 이어지고, 7의 토큰·세션을 읽는 데 필요 |
| 7 | 로그인과 권한 (`auth`) | 인증 흐름의 구멍을 찾는다 | [Top 10 A07][top10]·[WSTG 7~10][wstgtoc]. 2의 뿌리기를 이번엔 공격 쪽에서 |
| 8 | 서버 파고들기 (`server`) | 파일·명령·업로드로 서버에 들어간다 | [PortSwigger][ps] 서버 쪽 주제 |
| 9 | 침입 이후 (`foothold`) | 권한 상승·지속을 찾고 지우고 보고한다 | ATT&CK의 [권한 상승·지속][attack]. 8에서 들어간 다음 일 |
| 10 | 브라우저를 노리는 공격 (`browser`) | XSS·CSRF | [PortSwigger][ps]도 서버 쪽 뒤에 둔다. 엔진 작업이 가장 크다 |

개수는 "새로 배우는 것이 있는가"로 정했다. 각 챕터는 서로 다른 기술 3~7개 + 그것을 엮는 보스 1개다. 같은 기술의 반복 문제는 만들지 않는다.

**뺀 것**: 바이너리 익스플로잇·리버싱(CPU를 흉내 내야 함), Windows·AD(HTB에는 있지만 Hood 터미널은 Linux), 무선, 피싱(터미널에서 연습할 것이 거의 없음), git(터미널에 git이 없음. 비밀이 남는 문제는 `crypto-secrets`가 다룸), 서비스 거부.

## 5. 챕터와 미션

표기: **상태** 기존(1.2.0) / 만듦(묶음 0·1·2) / 새. **난이도** ★ 명령 하나, ★★ 파이프·반복, ★★★ 여러 단계 추론. **엔진** ✅ 지금 됨, E1~E6은 §8.

### 5.1 Terminal — 목표: 원하는 파일을 찾아 읽고, 권한을 판단하고, 반복을 시킨다

| 미션 | 배우는 것 | 상황 | 쓰는 명령 · 푸는 방식 | 난이도 | 근거 | 엔진 | 상태 |
|---|---|---|---|---|---|---|---|
| terminal-first-steps | 셸과 프롬프트 | 처음 만남 | `whoami ls cat` | ★ | [Bandit 0][bandit] | ✅ | 기존 |
| terminal-paths | 경로, 숨김 파일 | 숨긴 쪽지 | `cd ls -a cat` | ★ | [Bandit 3][bandit] | ✅ | 기존 |
| terminal-files | 만들기·옮기기 | 보고서 정리 | `mkdir mv echo >` | ★ | [HTB Linux][htb] | ✅ | 기존 |
| terminal-cleanup | 복사·삭제 | 백업 후 청소 | `cp rm -r` | ★ | [HTB Linux][htb] | ✅ | 기존 |
| terminal-read-perms | 권한 읽기 | 허술한 파일 | `ls -l` | ★★ | [WSTG 6][wstgtoc] | ✅ | 기존 |
| terminal-chmod | 권한 바꾸기 | 잠그기 | `chmod` | ★★ | [WSTG 6][wstgtoc] | ✅ | 기존 |
| terminal-pipes | 파이프 | fail 줄 거르기 | `grep wc >>` | ★★ | [Bandit 7~9][bandit] | ✅ | 기존 |
| terminal-find | 이름·크기·권한으로 찾기 | 큰 서버 폴더에 흘린 키 파일 | `find -name -size -perm`, 경로를 파일에 저장 | ★★ | [Bandit 5~7][bandit], [T1083][t1083] | ✅ | 만듦 |
| terminal-loop | 반복과 `$( )` | 파일 30개에서 진짜 열쇠 찾기 | `for … do … done`, `xargs` | ★★ | [HTB Bash][htb] | ✅ | 만듦 |
| terminal-hoodinal | 보스: 침입 뒤 정리 | | | ★★★ | | ✅ | 기존 |

### 5.2 Log — 목표: 시끄러운 공격과 조용한 공격을 모두 알아보고, 로그가 손댄 흔적을 찾는다

| 미션 | 배우는 것 | 상황 | 쓰는 명령 · 푸는 방식 | 난이도 | 근거 | 엔진 | 상태 |
|---|---|---|---|---|---|---|---|
| log-places | 로그 위치와 권한 | /var/log | `cd cat ls -l` | ★ | [NIST §3.2][nist] | ✅ | 기존 |
| log-head-tail | 앞뒤만 보기 | 긴 로그 | `head tail` | ★ | [NIST §3.2][nist] | ✅ | 기존 |
| log-line | 한 줄의 구조 | 첫 성공 로그인 | `grep` | ★ | [Logging CS][cslog] | ✅ | 기존 |
| log-noise | 거르기 옵션 | CRON 잡음 | `grep -v -i -n` | ★★ | [NIST §3.2][nist] | ✅ | 기존 |
| log-count | 무차별 대입 | 몰린 실패 | `grep \| wc -l` | ★★ | [T1110][t1110] | ✅ | 기존 |
| log-rank | 순위 매기기 | 접속 기록 | `cut sort uniq -c` | ★★ | [Bandit 8][bandit] | ✅ | 기존 |
| log-timeline | 두 기록 잇기 | 들어온 뒤 | `grep >>` | ★★ | [T1078][t1078] | ✅ | 기존 |
| **log-spray** | 비밀번호 뿌리기, 잠금 회피 | 시끄러운 IP는 미끼, 조용한 IP가 뚫음 | `awk '$(NF-3)'`, `sort -u \| uniq -c` | ★★★ | [T1110.003][spray], [인증 CS][csauth] | ✅ | 만듦 |
| log-webattack | 접속 기록 속 공격 서명 | 스캐너·`../`·`' OR`가 남긴 줄, 그중 `200`인 것 | `grep -E`, `%27` 읽기 | ★★★ | [T1190][t1190], [A09][top10] | ✅ | 만듦 |
| log-gap | 지워진 로그 | 서버 기록과 따로 보낸 사본을 견주니 구간이 빔 | `diff`, `awk`로 시각 간격, `history` 파일 | ★★★ | [T1685.006][t1685], [Logging CS][cslog] | ✅ | 만듦 |
| log-hoodlog | 보스: 미끼 가르기 | | | ★★★ | | ✅ | 기존 |

| 공격 | 원리 | 탐지 | 방어 |
|---|---|---|---|
| 무차별 대입 | 한 계정에 여러 비밀번호 | 한 출발지의 연속 실패 | 잠금·속도 제한, MFA ([T1110][t1110]) |
| 뿌리기 | 여러 계정에 흔한 비밀번호 | 출발지별 **계정 수** | MFA, 흔한 비밀번호 거절 ([T1110.003][spray], [63B][nist63]) |
| 로그 삭제 | 흔적 감추기 | 시간 구멍, 원격 보관본과 비교 | 로그를 밖으로 보내고 쓰기 권한 제한 ([T1685.006][t1685]) |

### 5.3 Network — 목표: 허락 범위 안에서 살아 있는 것과 열린 것을 찾고, 평문 통신의 위험을 안다

| 미션 | 배우는 것 | 상황 | 쓰는 명령 · 푸는 방식 | 난이도 | 근거 | 엔진 | 상태 |
|---|---|---|---|---|---|---|---|
| net-scope | 점검 범위(허락서) | 의뢰서의 대역과 제외 목록을 읽고 대상만 고름. **1번 앞에** | `cat grep`, 제외 대상을 파일에 | ★ | [NIST §6, 부록 B][nist] | ✅ | 만듦 |
| net-addr | IP·대역 | 내 주소 | `ip addr` | ★ | [HTB 네트워크][htb] | ✅ | 기존 |
| net-ping | 살아 있음 | 게이트웨이 | `ping -c` | ★ | [NIST §4.1][nist] | ✅ | 기존 |
| net-names | 이름과 주소 | 주소록 | `getent` | ★ | [HTB 네트워크][htb] | ✅ | 기존 |
| net-sweep | 호스트 발견 | 동네 훑기 | `nmap -sn` | ★★ | [T1046][t1046] | ✅ | 기존 |
| net-ports | 포트 상태 | 열린 문 | `nmap -p` | ★★ | [NIST §4.2][nist] | ✅ | 기존 |
| net-banner | 서비스·버전 | 첫마디 | `nc nmap -sV` | ★★ | [Bandit 14~16][bandit] | ✅ | 기존 |
| net-backdoor | 내 컴퓨터 점검 | 낯선 LISTEN | `ss -tlnp` | ★★ | [T1046][t1046] | ✅ | 기존 |
| net-cleartext | 평문 통신 도청 | 점검 중 저장한 패킷 덤프(글 파일)에 FTP 비밀번호와 HTTP Basic 값 | `grep`, `base64 -d` | ★★★ | [T1040][t1040], [NIST §3.5][nist] | ✅ | 만듦 |
| net-default | 바꾸지 않은 기본 비밀번호 | 관리 포트가 설명서의 기본 계정을 받음 | `nc`로 한 줄 보내기 | ★★ | [WSTG 8.1][wstgtoc], [A02][top10] | ✅ | 만듦 |
| net-nethood | 보스: 숨은 서버 | | | ★★★ | | ✅ | 기존 |

| 공격 | 원리 | 탐지 | 방어 |
|---|---|---|---|
| 포트 스캔 | 응답으로 열린 문 확인 | 한 출발지가 많은 포트에 접속 | 안 쓰는 서비스 끄기, 방화벽 ([T1046][t1046]) |
| 도청 | 암호화 안 된 통신은 읽힘 | 평소에 없던 캡처 도구 실행 | TLS·SSH 사용 ([T1040][t1040]) |
| 기본 계정 | 설치 때 비밀번호 그대로 | 관리 계정의 낯선 접속 | 설치 직후 변경, 관리 포트 제한 ([WSTG][wstgtoc]) |

### 5.4 Web — 목표: 요청을 직접 만들어 서버가 확인하지 않는 것을 찾는다

| 미션 | 배우는 것 | 상황 | 쓰는 명령 · 푸는 방식 | 난이도 | 근거 | 엔진 | 상태 |
|---|---|---|---|---|---|---|---|
| web-first-request | 요청·응답 | 카페 페이지 | `curl` | ★ | [HTB 웹 요청][htb] | ✅ | 기존 |
| web-status | 상태 코드 | 세 자리 | `curl -i` | ★ | [RFC 9110][rfc] | ✅ | 기존 |
| web-headers | 헤더 | 휴대폰인 척 | `curl -v -H` | ★★ | [WSTG 5.2][wstgtoc] | ✅ | 기존 |
| web-hidden | 숨은 경로 | 주석·robots | `curl` | ★★ | [WSTG 5.3, 5.5][wstgtoc] | ✅ | 기존 |
| web-form | 손님 값 불신 | 가격 바꾸기 | `curl -d` | ★★ | [논리 결함][pslogic] | ✅ | 기존 |
| web-cookie | 세션 | 번호표 | `curl -b` | ★★ | [WSTG 10][wstgtoc] | ✅ | 기존 |
| web-database | 입력이 닿는 곳 | 흘린 질문 | `curl -i` | ★★ | [SQLi][pssqli] | ✅ | 기존 |
| **web-idor** | 인증과 인가, IDOR, 401/403 | 내 영수증 번호를 바꾸니 사장 것이 열림. 고친 `/v2`와 비교 | `curl -b`, `for`로 번호 훑기, `-i` | ★★ | [접근 제어][psac], [A01][top10], [권한 CS][csaz] | ✅ | 만듦 |
| web-api | 화면 없는 API | 문서 경로에서 안 쓰는 창구를 찾아 JSON 읽기 | `curl`, `-d` | ★★ | [WSTG 16][wstgtoc] | ✅ (GET·POST만) | 만듦 |
| web-misconfig | 설정 오류·정보 노출 | 백업 파일, 켜 둔 디버그 페이지, 목록 보이는 폴더 | `curl`, `grep` | ★★ | [정보 노출][psinfo], [A02][top10] | ✅ | 만듦 |
| web-webhood | 보스: 뒷방 | | | ★★★ | | ✅ | 기존 |

| 공격 | 원리 | 탐지 | 방어 |
|---|---|---|---|
| IDOR | 주인 확인 없이 번호를 믿음 | 번호를 차례로 훑는 요청, 403·404 몰림 | 서버에서 요청마다 확인, 기본 거절 ([접근 제어][psac]) |
| 값 바꾸기 | 손님 쪽 값을 믿음 | 서버 계산과 다른 값 | 서버 기록으로 다시 계산 ([논리 결함][pslogic]) |
| 정보 노출 | 개발용 파일·글이 남음 | 없는 경로를 훑는 요청 | 배포 전 제거, 일반 오류 문구 ([정보 노출][psinfo]) |

### 5.5 SQL — 목표: 주입을 만들고 막고, 새어 나간 비밀번호가 어떻게 뚫리는지 안다

| 미션 | 배우는 것 | 상황 | 쓰는 명령 · 푸는 방식 | 난이도 | 근거 | 엔진 | 상태 |
|---|---|---|---|---|---|---|---|
| sql-select, sql-where | SELECT, WHERE | 가게 DB | `sqlite3` | ★ | [SQLi][pssqli] | ✅ | 기존 |
| sql-quote, sql-login | 따옴표, 로그인 우회 | 검색창·로그인 | `curl` | ★★ | [SQLi][pssqli] | ✅ | 기존 |
| sql-union, sql-blind | 옆 표, 예/아니오 | | `curl` | ★★★ | [SQLi][pssqli] | ✅ | 기존 |
| sql-defense | 매개변수화 쿼리 | v1/v2 비교 | `curl cat` | ★★ | [SQLi][pssqli] | ✅ | 기존 |
| **sql-hash** | 해시, 사전 대입, salt | 빠져나온 회원 표의 해시 맞히기 | `sqlite3`, `for`+`sha256sum`, `grep` | ★★★ | [비밀번호 저장 CS][cspw], [T1110.002][crack], [NIST §5.1][nist] | ✅ | 만듦 |
| sql-sqhood | 보스: 장터 | | | ★★★ | | ✅ | 기존 |

| 공격 | 원리 | 탐지 | 방어 |
|---|---|---|---|
| SQL 인젝션 | 입력이 문장이 됨 | 로그의 `'`, `UNION`, 500 증가 | 매개변수화 쿼리 ([SQLi][pssqli]) |
| 해시 크래킹 | 후보를 해시해 비교(서버 밖) | 서버는 못 본다. 유출 자체를 탐지 | salt + Argon2id·bcrypt, MFA ([저장 CS][cspw]) |

### 5.6 암호와 비밀번호 (`crypto`, 새 챕터) — 목표: 인코딩·해시·암호화를 가르고 남은 비밀을 찾는다

| 미션 | 배우는 것 | 상황 | 쓰는 명령 · 푸는 방식 | 난이도 | 근거 | 엔진 | 상태 |
|---|---|---|---|---|---|---|---|
| crypto-encoding | base64·hex·ROT13은 잠금이 아니다 | "암호화했다"는 설정 파일 | `base64 -d`, `xxd -r -p`, `tr` | ★★ | [Bandit 10~12][bandit], [CWE-261][cwe261] | ✅ | 만듦 |
| crypto-strings | 파일 속 글 찾기 | 확장자가 거짓말하는 파일 | `file strings xxd` | ★★ | [Bandit 9, 13][bandit] | ✅ (글로 흉내 낸 파일) | 만듦 |
| crypto-secrets | 코드·설정에 박힌 비밀 | 배포 폴더의 `.env`, 백업, 기록 파일 | `grep -r`, `find` | ★★ | [T1552.001][t1552], [A04][top10] | ✅ | 만듦 |
| crypto-token | 손님이 읽고 고칠 수 있는 토큰 | base64 쿠키의 역할을 바꿔 다시 만듦. 서명 있는 서버는 거절 | `base64`, `curl -b` | ★★★ | [WSTG 10.1][wstgtoc], [A08][top10] | ✅ (정해 둔 값만 인정) | 만듦 |
| crypto 보스 | 위 넷 + 해시 | 퇴사자가 남긴 노트북 폴더 | | ★★★ | | ✅ | 만듦 |

| 공격 | 원리 | 탐지 | 방어 |
|---|---|---|---|
| 비밀 수집 | 평문·인코딩으로 남긴 비밀 | 자격 증명 파일 접근 감시 | 저장소 밖 비밀 관리, 주기 점검 ([T1552.001][t1552]) |
| 토큰 위조 | 서명 없는 값을 믿음 | 발급한 적 없는 역할 | 서버에 세션 보관 또는 서명 검증 ([WSTG][wstgtoc]) |

### 5.7 로그인과 권한 (`auth`, 새 챕터) — 목표: 로그인 흐름의 구멍을 찾고 고친 모습과 비교한다

| 미션 | 배우는 것 | 상황 | 쓰는 명령 · 푸는 방식 | 난이도 | 근거 | 엔진 | 상태 |
|---|---|---|---|---|---|---|---|
| auth-enum | 계정 알아내기 | "없는 아이디"와 "틀린 비밀번호" 문구가 다름 | `for` + `curl -d` | ★★ | [WSTG 7.4][wstgtoc], [인증][psauth] | ✅ (한 줄 20번까지) | 만듦 |
| auth-spray | 뿌리기를 공격 쪽에서 | 알아낸 계정에 흔한 비밀번호 1개 | `for` + `curl` | ★★★ | [T1110.003][spray] | ✅ | 만듦 |
| auth-reset | 추측되는 재설정 토큰 | 내 토큰 모양으로 남의 것 추측 | `curl`, `base64`/`md5sum` | ★★★ | [WSTG 8.8][wstgtoc], [인증][psauth] | ✅ | 만듦 |
| auth-steps | 건너뛸 수 있는 단계 | 2단계 인증 화면을 안 거쳐도 열림 | `curl -c -b` | ★★ | [접근 제어][psac], [WSTG 8.10][wstgtoc] | ✅ | 만듦 |
| auth-lockout | 잠금과 그 허점 | 5번 틀리면 잠김, 헤더를 바꾸면 풀림 | `curl -H` | ★★★ | [WSTG 8.2][wstgtoc] | **E1** | 새 |
| auth 보스 | | 회원 사이트 점검 | | ★★★ | | ✅ (lockout 빼고) | 만듦 |

| 공격 | 원리 | 탐지 | 방어 |
|---|---|---|---|
| 계정 열거 | 응답 차이 | 한 출발지가 많은 아이디 조회 | 같은 문구·같은 코드 ([인증][psauth]) |
| 토큰 추측 | 규칙 있는 값 | 재설정 요청·실패 급증 | 긴 난수, 짧은 만료, 1회용 |
| 단계 건너뛰기 | 앞 단계를 확인 안 함 | 순서가 어긋난 요청 | 서버가 단계 상태를 확인 ([접근 제어][psac]) |

### 5.8 서버 파고들기 (`server`, 새 챕터) — 목표: 서버가 손님 글을 경로·명령·파일로 쓰는 곳을 찾는다

| 미션 | 배우는 것 | 상황 | 쓰는 명령 · 푸는 방식 | 난이도 | 근거 | 엔진 | 상태 |
|---|---|---|---|---|---|---|---|
| server-traversal | 경로 탐색 | 사진 보기 주소에 `../` | `curl` | ★★ | [경로 탐색][pspath] | **E2** | 새 |
| server-cmdi | 명령 주입 | "핑 테스트" 페이지에 `;` | `curl --data-urlencode` | ★★★ | [명령 주입][pscmd] | **E3** | 새 |
| server-upload | 업로드와 웹셸 | 프로필 사진 대신 스크립트 | `curl -F` | ★★★ | [업로드][psup], [T1505.003][webshell] | **E4** | 새 |
| server-webshell | 웹셸 찾아내기 | 접속 기록과 웹 폴더에서 심어 둔 파일 | `grep find ls -l` | ★★★ | [T1505.003][webshell] | ✅ | 만듦 |
| server-ssrf | 서버에게 대신 시키기 | "주소 미리보기"가 내부 관리 페이지를 가져옴 | `curl` | ★★★ | [SSRF][psssrf], [A01][top10] | ✅ (정해 둔 주소만) | 만듦 |
| server-deps | 낡은 부품(공급망) | 설치 목록을 취약 공지와 대조 | `grep sort`, `nmap -sV` | ★★ | [A03][top10], [NIST §4.3][nist] | ✅ | 만듦 |
| server 보스 | | 흔적·SSRF·부품 점검. E2~E4가 오면 침투까지 넓힘 | | ★★★ | | ✅ | 만듦 |

| 공격 | 원리 | 탐지 | 방어 |
|---|---|---|---|
| 경로 탐색 | 입력이 파일 경로가 됨 | 로그의 `../`, `%2e%2e` | 입력을 경로에 쓰지 않기, 정규화 후 기준 폴더 확인 ([경로 탐색][pspath]) |
| 명령 주입 | 입력이 셸 줄이 됨 | 웹 서버가 셸을 띄움 | OS 명령을 부르지 않기, 허용 목록 ([명령 주입][pscmd]) |
| 웹셸 | 올린 파일이 실행됨 | 웹 폴더의 새 파일 | 확장자 허용 목록, 업로드 폴더 실행 금지 ([업로드][psup]) |
| SSRF | 서버가 대신 요청 | 서버가 낸 내부 주소 요청 | 허용 목록, 내부망 분리 ([SSRF][psssrf]) |

### 5.9 침입 이후 (`foothold`, 새 챕터) — 목표: 들어온 사람이 하는 일을 따라 해 보고, 찾아 지우고, 보고한다

| 미션 | 배우는 것 | 상황 | 쓰는 명령 · 푸는 방식 | 난이도 | 근거 | 엔진 | 상태 |
|---|---|---|---|---|---|---|---|
| foothold-enum | 둘러보기 | 낮은 권한 계정으로 누가 사는지 | `id`, `cat /etc/passwd`, `find -perm` | ★★ | [T1087.001][t1087] | ✅ | 만듦 |
| foothold-cron | 예약 작업 | root가 도는 스크립트를 누구나 고칠 수 있음(찾기까지) | `cat /etc/cron.d/*`, `ls -l` | ★★★ | [T1053.003][cron], [Bandit 22~24][bandit] | ✅ | 만듦 |
| foothold-persist | 다시 들어올 문 | 낯선 SSH 키, uid 0 계정, 서비스 파일 | `awk -F:`, `grep`, `find` | ★★★ | [T1098.004][t1098], [T1136.001][t1136], [T1543.002][t1543] | ✅ | 만듦 |
| foothold-integrity | 바뀐 파일 | 깨끗할 때의 해시 목록과 대조 | `sha256sum`, `diff` | ★★ | [NIST §3.6][nist] | ✅ | 만듦 |
| foothold-sudo | sudo 설정 허점 | `sudo -l`에 편집기 하나 | `sudo` | ★★★ | [T1548.003][t1548] | **E5** | 새 |
| foothold-suid | setuid | 주인 권한으로 도는 낡은 도구 | `find -perm -4000` | ★★★ | [Bandit 19][bandit] | **E5** | 새 |
| foothold 보스 | | 침해 대응 보고서. E5가 오면 권한 상승을 넣음 | | ★★★ | [NIST §8][nist] | ✅ | 만듦 |

| 공격 | 원리 | 탐지 | 방어 |
|---|---|---|---|
| 예약 작업·서비스 심기 | 정해진 때 다시 실행 | 설정 파일 변경 감시 | 쓰기 권한 제한 ([T1053.003][cron]) |
| SSH 키·계정 추가 | 비밀번호를 바꿔도 남는 문 | `authorized_keys`·`passwd` 변경 | 키 목록 점검, root 로그인 제한 ([T1098.004][t1098]) |
| 권한 상승 | 높은 권한 도구의 허점 | sudo 기록 | 최소 권한, 암호 요구 ([T1548.003][t1548]) |

### 5.10 브라우저를 노리는 공격 (`browser`, 새 챕터) — 목표: 다른 사람의 브라우저를 거치는 공격을 만들고 막는다

| 미션 | 배우는 것 | 상황 | 쓰는 명령 · 푸는 방식 | 난이도 | 근거 | 엔진 | 상태 |
|---|---|---|---|---|---|---|---|
| browser-reflected | 반사 XSS | 검색어가 그대로 화면에 | `curl` | ★★ | [XSS][psxss] | **E6** | 새 |
| browser-stored | 저장 XSS | 후기에 남긴 글을 사장이 열람 | `curl -d` | ★★★ | [XSS][psxss] | **E6** | 새 |
| browser-csrf | CSRF | 로그인한 사장이 남의 폼을 제출 | `curl` | ★★★ | [CSRF][pscsrf] | **E6** | 새 |
| browser 보스 | | | | ★★★ | | **E6** | 새 |

| 공격 | 원리 | 탐지 | 방어 |
|---|---|---|---|
| XSS | 입력이 페이지의 코드가 됨 | 저장 값의 태그, CSP 위반 보고 | 출력 인코딩, CSP, `HttpOnly` ([XSS][psxss]) |
| CSRF | 브라우저가 쿠키를 자동으로 붙임 | 낯선 출처의 상태 변경 요청 | CSRF 토큰, `SameSite` ([CSRF][pscsrf]) |

## 6. 기존 미션에서 틀렸거나 약했던 것 (묶음 1에서 고쳤다)

| 어디 | 문제 | 고친 내용 |
|---|---|---|
| web-status, 레슨 web-status-codes | "403은 있는데 안 주는 것, 404는 없는 것"이라 단정한다. 있는 것을 숨기려고 404를 주는 것도 표준이 허용한다([RFC 9110][rfc]) | "숨기려고 일부러 404를 주기도 한다" 한 줄 |
| sql-login 카드, 레슨 sql-login | `--`를 SQL 일반 규칙처럼 말한다. MySQL은 `--` 뒤에 빈칸이 있어야 한다([치트시트][pscheat]) | DB마다 다르다는 한 줄 |
| SQL 오류 문구 (web 응답) | 우리말로 지어낸 문구라 실제 DB 오류를 만나면 못 알아본다 | 영어 원문 한 줄 + 우리말 안내 (셸 오류와 같은 방식) |
| `sqlite3` 출력 | 기본으로 열 이름이 나온다. 실제는 안 나온다([LINUX_PARITY](LINUX_PARITY.md)). `sql-hash`에서 결과를 그대로 저장하면 열 이름 때문에 오답이 된다 | 기본을 실제처럼 바꾸고 기존 SQL 미션 채점을 함께 고치기 |
| net-backdoor 브리핑 | "`0.0.0.0`은 밖에서도 열렸다" — 모든 네트워크 카드에서 듣는다는 뜻이고, 방화벽이 있으면 밖에서 못 닿는다 | 문구 수정 |
| Network 챕터 | "허락 없이 하면 불법" 고지가 sweep·보스에만 있다([CONTENT_REVIEW](CONTENT_REVIEW.md) 규칙 5) | `net-scope` 추가 + ports·banner 카드에 한 줄 |
| log-rank | 1위 IP는 공격자가 아닌데 해설이 짚지 않는다 | "많이 온 것과 수상한 것은 다르다" |
| web-database 셋째 목표 | 남의 회원 번호 보기(IDOR)를 이름 없이 SQL 도입으로만 쓴다 | 해설에 `web-idor`로 이어지는 한 줄 |
| terminal-first-steps, terminal-paths의 "읽기" 목표 | `cat`(과 less·more·tac·nl)만 인정. `head`로 읽어도 안 넘어간다 | `head`·`tail`도 읽은 것으로 인정 |
| Web·SQL 공격 미션 전반 | 탐지·방어가 카드에 없거나 약하다 | 각 카드에 탐지·방어 한 줄씩(견본 3개의 형식) |
| 여러 미션의 "찾아서 `echo`로 적기" | 보지 않고 찍어도 통과할 수 있고 반복된다 | 새 미션은 응답·결과를 파일로 저장하는 목표를 섞는다 |

## 7. 견본 3개

| id | 챕터 | 목표 | 보여 주려는 수준 |
|---|---|---|---|
| log-spray | Log 8 | 실패 1위 IP, 계정을 가장 많이 두드린 IP, 계정 수, 뚫린 계정 | 1위를 차단하면 틀린다. 지표를 바꿔야 보이는 공격 |
| web-idor | Web 8 | 내 영수증, 남의 영수증 속 메모, 쿠키 없는 요청의 코드, 고친 창구의 코드 | 인증과 인가를 401/403으로 구분, 반복문 열거, 고친 서버와 비교 |
| sql-hash | SQL 8 | 같은 해시 찾기, 사전 대입, salt 해시 맞히기 | 실제 `sha256sum`으로 직접 크래킹. `echo -n` 함정, salt의 한계 |

## 8. 엔진에 더 필요한 것

| 코드 | 내용 | 쓰는 미션 | 크기 |
|---|---|---|---|
| E1 | 흉내 서버가 요청 횟수를 기억(잠금·속도 제한) | auth-lockout | 작음 |
| E2 | 입력을 경로로 정규화해 가상 파일을 돌려주는 응답 | server-traversal | 작음 |
| E3 | 서버가 조립한 명령 줄을 가상 셸에서 실행 | server-cmdi | 큼(격리 검토 필요) |
| E4 | `curl -F`, 올린 파일 보관, "실행"되는 흉내 웹셸 | server-upload | 중간 |
| E5 | setuid 비트, `sudo -l`, 사용자 전환 | foothold-sudo·suid | 중간. 지금은 일부러 막아 둠 |
| E6 | HTML 응답과 쿠키를 처리하는 흉내 희생자 브라우저 | browser 전부 | 큼 |

있으면 좋은 것: `Check`에 "이 중 하나"(`any`)와 여러 줄에 걸친 `ran` 채점. 지금 `ran`은 **마지막 한 줄의 명령만** 본다.

E2~E4·E6도 지금 원칙(실제 프로세스·소켓 없음, [ADR 0002](adr/0002-lab-linux-simulation.md)) 안에서 만든다.

### 화면에 필요한 것

새 챕터는 콘텐츠만으로 넣을 수 없다. 보스 이름(`src/i18n/ko.ts`), 챕터 전용 명령 도움말(`Mission.tsx`), 첫 화면의 단계 목록(`Home.tsx`)이 챕터 id를 고정해 둔다. crypto·auth·server·foothold 모두 넣었다. 보스 아이콘은 이름에서 정해지므로(`public/<이름 소문자>.svg`) 바꿀 때는 `ko.ts`의 이름과 그림 두 파일만 고친다. 네 보스의 이름과 그림은 오너가 고르기 전의 추천안이다.

챕터 카드는 스테이지가 늘면 카드 안 목록만 스크롤되고(막대가 보인다) 보스 문은 카드 바닥에 남는다. `e2e/specs/6-layout`이 모든 스테이지에 스크롤로 닿는지, 보스와 겹치지 않는지 확인한다.

## 9. 만드는 순서

| 묶음 | 내용 | 새 미션 | 필요한 것 |
|---|---|---|---|
| 0 | 견본: log-spray, web-idor, sql-hash | 3 | (완료) |
| 1 | 기존 챕터 채우기: terminal-find·loop, log-webattack·gap, net-scope·cleartext·default, web-api·misconfig | 9 | (완료) §6 고치기 포함 |
| 2 | 새 챕터 중 ✅: crypto 4+보스, auth 4+보스, foothold 4+보스, server 3+보스 **(완료)** | 19 | 콘텐츠 + 화면(챕터 추가) |
| 3 | 엔진 E1·E2·E4·E5·E3: auth-lockout, server 3, foothold 2 | 6 | 엔진 |
| 4 | E6: browser | 4 | 엔진 |

묶음 1은 §6의 고치기와 같이 하면 좋다. 묶음 2의 server·foothold 보스는 ✅ 미션만 엮는 판으로 먼저 내고, 묶음 3에서 넓힌다.

## 10. 명령 동작을 확인한 범위

2026-12-24, `ubuntu:24.04`(sqlite3 3.45.1) 컨테이너에 미션의 파일을 그대로 만들고 같은 줄을 실행해 실습 출력과 견줬다. 대상은 terminal-find·loop, log-spray·webattack·gap, net-scope·cleartext, sql-select·where·hash의 로컬 명령이다. 남은 차이는 셋이다.

- `find`는 이름순으로 훑는다(실제는 디스크 순서).
- SQL 오류는 위치 표시(`^--- error here`) 대신 우리말 안내를 붙인다.
- 실습 화면은 끝에 줄바꿈이 없는 출력(`base64 -d`) 뒤에도 줄을 바꾼다.

**대조하지 못한 것**: 흉내 서버에 말 거는 명령(web-idor·api·misconfig의 `curl`, net-default의 `nmap -p-`·`nc`·`getent`, SQL 웹 응답의 `curl`). 옵션 동작은 [LINUX_PARITY](LINUX_PARITY.md)의 기존 대조에 근거한다. 실제 서버는 `Date`·`Content-Type` 같은 헤더를 더 보낸다. net-cleartext의 패킷 덤프는 `tcpdump` 출력을 간단히 줄인 글 파일이다.

**묶음 2 앞 절반 (2026-12-24)**: crypto·auth의 로컬 명령과, 흉내 서버에 말 거는 `curl`(crypto·auth, web-idor·api·misconfig, SQL 웹 응답)을 [LINUX_PARITY](LINUX_PARITY.md)의 `THIRD_CURL` 방식(같은 응답을 주는 로컬 서버에 진짜 curl 8.5)으로 견줬다. 159줄 중 14줄이 달랐다.

- 11줄: 기존 SQL 미션이 주소에 빈칸을 그대로 넣는다(`curl "hood.lab/search?q=' OR 1=1 --"`). 진짜 curl은 `curl: (3) URL rejected`로 거절한다. 빈칸을 `%20`으로 바꾸면 응답은 모두 같다.
- 2줄: `cat`·`grep`에 폴더를 주면 우리말 안내가 덧붙는다(의도).
- 1줄: `ls -l`의 날짜(고정 시각).

`nmap`·`nc`·`getent`(net-default)는 여전히 대조하지 못했다.

**묶음 2 뒷 절반 (2026-12-24)**: 빈칸이 든 주소를 엔진도 `curl: (3)`으로 거절하게 하고 SQL 미션·레슨을 `-G --data-urlencode`로 바꿨다. SQL, server, foothold의 모범 답안·보스 풀이·레슨 예시 127줄을 `ubuntu:24.04`(curl 8.5.0)로 견줬고 6줄이 달랐다: 거절 안내의 우리말 줄 4줄(의도), 방금 복사한 파일의 시각 1줄(실습은 고정 시각), 컨테이너 파일 시스템의 폴더 링크 수 1줄. `nmap`(server-deps)은 대조하지 못했다. SQL 창구는 같은 응답을 주는 서버에 물었으므로 주입 결과 자체가 아니라 진짜 curl이 그 줄을 보낼 수 있는지를 본 것이다.

## 11. 오너가 정할 것

위의 세 가지(규모, 7/8 표시, 카드 스크롤)와 `sqlite3` 열 이름은 추천대로 정해졌다. 남은 것은 다음 둘이다.

| 질문 | 추천 |
|---|---|
| E3(명령 주입)를 만드나 | 만든다. 실습 가치가 크다. 가상 셸 안에서만 돌고, 별도 보안 검토를 거친다 |
| E5로 `sudo`·setuid를 여나 | 연다. 단, 미션이 적어 준 규칙만 흉내 낸다(지금의 "권한 상승 없음" 원칙 변경이라 승인 필요) |

[top10]: https://owasp.org/Top10/2025/0x00_2025-Introduction/
[wstg]: https://owasp.org/www-project-web-security-testing-guide/latest/4-Web_Application_Security_Testing/
[wstgtoc]: https://github.com/OWASP/wstg/blob/master/document/README.md
[ps]: https://portswigger.net/web-security/all-topics
[pssqli]: https://portswigger.net/web-security/sql-injection
[pscheat]: https://portswigger.net/web-security/sql-injection/cheat-sheet
[psauth]: https://portswigger.net/web-security/authentication
[pspath]: https://portswigger.net/web-security/file-path-traversal
[pscmd]: https://portswigger.net/web-security/os-command-injection
[psac]: https://portswigger.net/web-security/access-control
[psinfo]: https://portswigger.net/web-security/information-disclosure
[psxss]: https://portswigger.net/web-security/cross-site-scripting
[pscsrf]: https://portswigger.net/web-security/csrf
[psssrf]: https://portswigger.net/web-security/ssrf
[psup]: https://portswigger.net/web-security/file-upload
[pslogic]: https://portswigger.net/web-security/logic-flaws
[attack]: https://attack.mitre.org/tactics/enterprise/
[t1040]: https://attack.mitre.org/techniques/T1040/
[t1046]: https://attack.mitre.org/techniques/T1046/
[cron]: https://attack.mitre.org/techniques/T1053/003/
[t1685]: https://attack.mitre.org/techniques/T1685/006/
[t1078]: https://attack.mitre.org/techniques/T1078/
[t1083]: https://attack.mitre.org/techniques/T1083/
[t1087]: https://attack.mitre.org/techniques/T1087/001/
[t1098]: https://attack.mitre.org/techniques/T1098/004/
[t1110]: https://attack.mitre.org/techniques/T1110/
[crack]: https://attack.mitre.org/techniques/T1110/002/
[spray]: https://attack.mitre.org/techniques/T1110/003/
[cwe261]: https://cwe.mitre.org/data/definitions/261.html
[t1136]: https://attack.mitre.org/techniques/T1136/001/
[t1190]: https://attack.mitre.org/techniques/T1190/
[webshell]: https://attack.mitre.org/techniques/T1505/003/
[t1543]: https://attack.mitre.org/techniques/T1543/002/
[t1548]: https://attack.mitre.org/techniques/T1548/003/
[t1552]: https://attack.mitre.org/techniques/T1552/001/
[nist]: https://nvlpubs.nist.gov/nistpubs/Legacy/SP/nistspecialpublication800-115.pdf
[nist63]: https://pages.nist.gov/800-63-4/sp800-63b.html
[bandit]: https://overthewire.org/wargames/bandit/
[natas]: https://overthewire.org/wargames/natas/natas0.html
[htb]: https://academy.hackthebox.com/path/preview/information-security-foundations
[cylab]: https://cylabacademy.org/learners.html
[cs]: https://cheatsheetseries.owasp.org/
[cspw]: https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html
[csauth]: https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html
[csaz]: https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html
[cslog]: https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html
[rfc]: https://www.rfc-editor.org/rfc/rfc9110.html#section-15.5.4
