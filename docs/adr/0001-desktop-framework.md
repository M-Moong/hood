# ADR 0001: 데스크톱 프레임워크로 Tauri 2 채택

- 상태: 승인됨(오너, 2026-12-09)
- 날짜: 2026-12-09

## 맥락

Hood는 Rust 코어, UI/코어 분리, capability 최소화, 민감 동작 Rust 검증이 필요한 로컬 교육 앱이다. 후보: Tauri 2, Electron, Rust 네이티브 GUI(iced, egui, Slint, Dioxus).

## 결정

Tauri 2 + 웹 프론트(React/TypeScript)를 채택한다.

## 근거

- Tauri 공식 문서는 웹뷰를 비신뢰로 가정하고 CSP와 capability를 경계로 삼는다고 명시(docs: security/lifecycle). 요구된 "capability 최소화"와 직접 대응.
- 코어가 Rust이므로 실습 엔진을 Tauri 비의존 크레이트로 분리해 독립 테스트 가능.
- 리치 콘텐츠(마크다운, Monaco, xterm.js)는 웹 생태계 활용이 유리. Rust 네이티브 GUI는 해당 위젯을 직접 구현해야 하고 대체로 1.0 미만(iced 0.14, egui 0.38, Dioxus 0.7, 2026-12-09 조회).
- 활동성: `tauri-apps/tauri` 최근 push 2026-12-08, `tauri-v2.13.0`(2026-11-28).

## 대안과 기각 이유

- **Electron**: 웹뷰 일관성·E2E 성숙도는 장점이나 코어가 Node라 Rust 코어 원칙과 불일치, 보안 설정을 개발자가 별도 강화해야 함.
- **iced / egui / Slint / Dioxus**: 리치 텍스트·에디터·터미널 생태계 부족, 1.0 미만, Slint는 라이선스 확인 필요.

## 결과·위험

- OS 웹뷰 차이로 플랫폼별 렌더링·웹뷰 버전 이슈 가능 → 지원 OS는 macOS 먼저, Windows는 Phase 9 전 추가(확정). CI에서 대상 OS 검증.
- 서드파티 보안 글은 Tauri 설정 실수를 주요 위험으로 지적(2차 자료, 근거 수준 낮음) → capability 최소화·CSP·Isolation 검토를 Phase 2 완료 조건에 포함.
- Tauri 앱 E2E는 `tauri-driver` 지원 범위 미확인(조사되지 않음) → Phase 6에서 평가.
- 프레임워크 변경은 BRIEF상 오너 승인 사항.
