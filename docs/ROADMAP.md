# ROADMAP — Phase별 구현 순서와 완료 조건

> 2026-12-09 · 스택·MVP 범위는 오너 승인(PRODUCT_SPEC §6). 각 Phase는 독립 검증 후 다음으로.

| Phase | 범위 | 완료 조건 |
|---|---|---|
| 0 | 제품 이해·사용자 여정·기능 구조 (PRODUCT_SPEC) | 문서 작성, 오너 결정 반영(완료) |
| 1 | 기술 조사·최종 스택·아키텍처·디자인 방향·ADR | TECH_STACK(항목당 10개 소제목+링크), ARCHITECTURE, DESIGN_SYSTEM, ADR 0001·0002, 오너 승인(완료) |
| 2 | 프로젝트 골격(macOS): Tauri 2+React+TS+Vite, pnpm, Cargo 워크스페이스, lint/format, 최소 capability, 디자인 토큰, i18n 구조(ko), 빈 화면 6개와 라우팅 | 앱 기동, `cargo fmt/clippy/test`·`pnpm` lint/format/vitest 통과, capability에 fs/shell/http 없음 확인, 키보드로 사이드바 전체 이동 |
| 3 | 코어 기반: policy(네트워크 deny-by-default), 에러 타입, tracing 마스킹+로컬 로그 파일, SQLite 진행도, IPC 계약 | 로그 마스킹 테스트, 마이그레이션 테스트, 외부 네트워크 코드 부재 검증 |
| 4 | Learning Center: `content/` 마크다운+YAML 포맷·스키마 검증·로더, 레슨 렌더(sanitize), 학습 4개 틀 | 잘못된 콘텐츠 거부 테스트, 레슨 열람 E2E, 한국어 콘텐츠 렌더 확인 |
| 5 | 실습 엔진: Rust VFS + 셸 명령 일부(ls, cd, cat, pwd, chmod 등 실습 필요분), 환경 생명주기, 리소스 한도, 초기화, Mock HTTP 시뮬레이터 | 엔진 `cargo test` 단독 통과(UI 없이), 상태 전이 테스트, 한도 초과 시 안전 종료, 호스트 파일·소켓 접근 0건 테스트 |
| 6 | Practice Lab UI + 실습 3개: 터미널 기초(파일·권한), 로그 읽기(가짜 `auth.log`), 웹 기초(Mock HTTP·쿠키), 웹 취약점(Mock 로그인 SQL 인젝션) 중 실습 3종 연결, 채점·힌트 | 각 실습 완주 E2E, 외부 네트워크 접속 0건 검증 |
| 7 | Dashboard·Progress·Settings 완성, 온보딩·안전 고지, JSON 내보내기, 전체 초기화(2단계 확인), 로그 내보내기 | MVP 성공 기준(PRODUCT_SPEC §5) 충족, WCAG AA 대비 점검, 키보드 전체 조작 확인 |
| 8 | 학습 4 + 실습 3 콘텐츠 검수(오너), SECURITY/DEVELOPMENT/CHANGELOG 문서, 위협 모델 재검토 | 콘텐츠 전량 오너 검수, 위협 모델 갱신 |
| 9 | Windows 지원 추가(Phase 9 착수 전), 배포: 서명 계정, 번들, 자동 업데이트 정책 | Windows 빌드·테스트 통과, 서명된 배포물, 업데이트 정책 오너 승인 |

참고: 실습 4개 후보(터미널 기초, 로그 읽기, 웹 기초, SQL 인젝션) 중 MVP는 학습 4 + 실습 3이며 어느 3개를 실습으로 둘지는 Phase 4 시작 시 오너와 확정한다. (콘텐츠 상세는 PRODUCT_SPEC §6 결정 4.)

진행 메모: 학습 플랫폼 기반(콘텐츠 로더, SQLite 진행도·설정, Learning Center, Dashboard, Progress, Settings)을 구현했다. 위 표의 Phase 3(마스킹·로그·policy), 7(온보딩·로그 내보내기)의 나머지와 실습(Phase 5·6)은 남아 있다.

로그 마스킹: `core-telemetry`에 tracing 구독자·마스킹 레이어·`Redacted`를 구현하고 앱 로그를 tracing으로 옮겼다(Phase 3 일부). 로그 파일·내보내기는 남아 있고, `core-policy`는 호스트 접근 코드가 없어 MVP에서 구현하지 않는다(ARCHITECTURE §3).

2026-12-10: Learning Center·Practice Lab을 미션 흐름으로 교체(ADR 0004), 1단계는 터미널 트랙. 다음: 로그 읽기 → 웹 기초 → SQL 인젝션 트랙.

실습 엔진·Practice Lab 1차: Rust VFS·셸 명령 20개·환경 생명주기·한도, 실습 3개(터미널 기초, auth.log, Mock 로그인 SQL 인젝션)와 Practice Lab UI·진행도 기록·실습 E2E를 구현했다(Phase 5·6 일부). 웹 학습용 Mock HTTP 시뮬레이터, 외부 접속 0건 E2E 검증은 남아 있다.

## 승인 게이트 (BRIEF)

스택 주요 변경, 대규모 데이터 구조 변경, 데이터 삭제, 보안 경계·권한 확대, 대규모 아키텍처 변경, 외부 네트워크 정책 변경은 구현 전 오너 승인. 컨테이너·VM 도입, 실제 파일 접근 도입도 해당.

## 위험

웹뷰 플랫폼 차이(Tauri), 셸 시뮬레이션 충실도(실제 Linux와 차이), Tauri 앱 E2E 도구 지원 범위 미확인, 콘텐츠 제작·검수 인력.
