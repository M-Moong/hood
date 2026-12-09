# ROADMAP — Phase별 구현 순서와 완료 조건

> 2026-12-09 · Phase 0~1은 본 문서 세트로 완료, 이후 Phase는 오너 승인 후 착수. 각 Phase는 독립 검증 후 다음으로.

| Phase | 범위 | 완료 조건 |
|---|---|---|
| 0 | 제품 이해·사용자 여정·기능 구조 (PRODUCT_SPEC) | 문서 작성, 오너 질문 목록 제출 |
| 1 | 기술 조사·최종 스택·아키텍처·디자인 방향·ADR | TECH_STACK(45개 항목, 항목당 10개 소제목+링크), ARCHITECTURE, DESIGN_SYSTEM, ADR-0001 작성; **오너 승인** |
| 2 | 프로젝트 골격: Tauri 2+React+TS+Vite, Cargo 워크스페이스, lint/format/CI, 최소 capability, 디자인 토큰, 빈 화면 6개와 라우팅 | 앱 기동, `cargo fmt/clippy/test`·`eslint/prettier/vitest` 통과, capability에 fs/shell/http 없음 확인 |
| 3 | 코어 기반: policy(경로·네트워크), 에러 타입, tracing 마스킹, SQLite 진행도, IPC 계약 | 경로 탐색 공격 테스트 통과, 로그 마스킹 테스트, 마이그레이션 테스트 |
| 4 | Learning Center: 콘텐츠 포맷·검증·로더, 레슨 렌더(sanitize), 샘플 토픽 | 잘못된 콘텐츠 거부 테스트, 레슨 열람 E2E |
| 5 | Lab Environment + 실습 엔진: 생명주기, 시뮬레이터, 리소스 한도, 초기화, 고아 정리 | 엔진 `cargo test` 단독 통과(UI 없이), 생명주기 상태 전이 테스트, 한도 초과 시 안전 종료 |
| 6 | Practice Lab UI: 터미널/에디터 연결, 채점·피드백, 시나리오 2~3개 | 시나리오 완주 E2E, 외부 네트워크 접속 0건 검증 |
| 7 | Dashboard·Progress·Settings 완성, 온보딩·안전 고지 | MVP 성공 기준(PRODUCT_SPEC §5) 충족 |
| 8 | 배포 준비: 번들·서명·업데이트 정책, SECURITY/DEVELOPMENT/CHANGELOG 문서 | 오너 결정(질문 1·8) 반영, 위협 모델 재검토 |

## 승인 게이트 (BRIEF)

스택 주요 변경, 대규모 데이터 구조 변경, 데이터 삭제, 보안 경계·권한 확대, 대규모 아키텍처 변경, 외부 네트워크 정책 변경은 구현 전 오너 승인.

## 위험

웹뷰 플랫폼 차이(Tauri), 격리 수준 미정(질문 5·6), Tauri 앱 E2E 도구 지원 범위 미확인, 콘텐츠 제작 인력.
