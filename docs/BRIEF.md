# Hood 원 요구사항 요약 (2026-12-09 오너 제공, 구 코드명 HACKLAB)

- 제품: 해킹 초보자용 로컬 기반 교육+실습 데스크톱 앱. Rust는 수단, 본질은 교육과 안전한 실습.
- 영역: Dashboard, Learning Center, Practice Lab, Lab Environment, Progress, Settings. 한 번에 다 구현하지 않음.
- 안전: 실습 대상은 앱 제공 Mock/로컬 교육 환경만. 외부 네트워크 기본 차단, 임의 IP/도메인 공격 입력 기능 금지, 실제 파일 접근은 별도 승인, 파괴 동작은 시뮬레이션, 환경 격리·초기화.
- 기술 조사 영역: Desktop(Tauri 2/Electron/Rust 프레임워크), Frontend(React/Vue/Svelte), TS vs JS, Styling(Tailwind/shadcn/Radix/Mantine/Chakra), State(Zustand/RTK/Jotai/TanStack Query), Routing, Rust(Tokio/Serde/SQLx/SQLite/thiserror/anyhow/tracing/Tauri command), Editor/Terminal(Monaco/CodeMirror/xterm.js), Storage, Testing(Vitest/RTL/Playwright/Rust), Build/Quality(Vite/ESLint/Prettier/rustfmt/clippy).
- 기술 보고 형식(기술마다): 기술명, 역할, 선정 이유, 시장 동향, 실제 사용 사례, 장점, 단점, 대안, 최종 결론(채택/보류/제외), 공식 자료. 근거 없는 인기도 추측 금지, 조사 못 했으면 "조사되지 않음".
- UI: Modern Developer Tool, Dark Theme First, 고밀도, 일관된 디자인 시스템. 검정+초록 구식 해커 스타일 지양.
- 아키텍처 원칙: UI와 Rust 코어 분리, 실습 엔진 독립 테스트, 콘텐츠 코드 분리, 실습 모듈 추가/제거 가능, 민감 동작은 Rust에서 검증, 외부 통신은 명시적 경계에서만. 플러그인은 초기 구현 안 함.
- 보안: Tauri capability 최소화, 프론트에서 임의 명령 실행 금지, IPC 입력 검증, 경로 탐색 방지, 로그 민감정보 제거, 리소스 제한, 위협 모델 작성.
- 문서: README, PRODUCT_SPEC, TECH_STACK, ARCHITECTURE, DESIGN_SYSTEM, DEVELOPMENT, ROADMAP, SECURITY, CHANGELOG, ADR.
- 승인 필요: 스택 주요 변경, 대규모 데이터 구조 변경, 데이터 삭제, 보안 경계·권한 확대, 대규모 아키텍처 변경, 외부 네트워크 정책 변경.
- 첫 작업(구현 금지): 1 제품 이해 요약, 2 사용자 여정, 3 기능 구조, 4 기술 조사, 5 비교, 6 최종 스택(사용/보류), 7 아키텍처, 8 UI/UX 방향, 9 로드맵+완료 조건, 10 보고 후 승인 대기.
# 브랜딩 (2026-12-09 결정)
- 앱 이름: Hood (2026-12-09 확정, 제품·브랜드)
- 마스코트 캐릭터 이름: HoodMan. 후드를 쓴 악마, 엄하고 신비한 선생님. 뿔, 빛나는 붉은 눈, 몸 뒤로 잘린 화살촉 꼬리, 노트북 뒷면에 "Hood".
- 색: 어두운 보라빛 검정 + 진홍(#e5383b). 검정+초록 해커 스타일 지양.
- 시안: assets/hoodman-icon.svg
