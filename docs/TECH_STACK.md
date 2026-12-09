# TECH_STACK — 기술 조사·선정 보고서

> 작성일 2026-12-09 · Phase 0~1 · 구현 전 기획 문서. 스택은 2026-12-09 오너 승인(PRODUCT_SPEC §6).

## 조사 방법과 한계

- 버전·활동 수치는 2026-12-09에 `gh api`(GitHub 저장소·릴리스)로 직접 조회한 값. 공식 문서는 Context7(Tauri docs)로 확인한 항목만 근거로 사용.
- 'GitHub 활동'은 별·push·릴리스 날짜일 뿐 점유율/인기도의 증거가 아님. 시장 점유율·설문 순위는 전부 "조사되지 않음".
- Tauri 대 Electron 비교 웹 검색 결과는 대부분 2차 블로그이며 수치(성능·용량)가 서로 상충해 근거로 쓰지 않음. 공식 자료만 인용.
- '실제 사용 사례'는 공식 저장소에 명시된 것만 기재, 나머지는 "조사되지 않음".

각 항목 형식: 기술명 / 역할 / 선정 이유 / 시장 동향 / 실제 사용 사례 / 장점 / 단점 / 대안 / 결론 / 공식 자료.

## Desktop 프레임워크

### Tauri 2

#### 기술명
Tauri 2

#### 역할
Rust 코어 + OS 웹뷰(WRY) 프론트 셸. IPC(command/event), capability, 번들러 제공.

#### 선정 이유
BRIEF 요구(Rust 코어, UI 분리, capability 최소화, 민감 동작 Rust 검증)와 직접 일치. 공식 문서가 capability+CSP를 웹뷰 격리 경계로 명시.

#### 시장 동향
GitHub `tauri-apps/tauri`: ★113,661, 최근 push 2026-12-08, 최신 릴리스 `tauri-v2.13.0` (2026-11-28) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 라이선스 Apache-2.0.

#### 실제 사용 사례
조사되지 않음 (공식 사례 목록 미확인).

#### 장점
Rust 코어와 한 프로세스 모델. 기본 거부 capability 시스템. Isolation 패턴 제공. 프론트 생태계(React 등) 그대로 사용.

#### 단점
OS 웹뷰 의존: 플랫폼별 렌더링·웹뷰 버전 차이. 서드파티 글(Bishop Fox, Snyk)은 설정 실수가 실제 위험이라고 지적(2차 자료). 플랫폼별 E2E 도구 제약 가능성(Phase 5에서 확인).

#### 대안
Electron, Rust 네이티브 GUI

#### 최종 결론
**채택**

#### 공식 자료
- https://tauri.app/
- https://github.com/tauri-apps/tauri
- https://tauri.app/security/

### Electron

#### 기술명
Electron

#### 역할
Chromium+Node.js 번들 데스크톱 셸.

#### 선정 이유
비교 대상. 웹뷰 일관성이 장점이나 코어가 Node라 'Rust 코어' 원칙과 어긋남.

#### 시장 동향
GitHub `electron/electron`: ★124,378, 최근 push 2026-12-09, 최신 릴리스 `v45.6.2` (2026-12-08) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 라이선스 MIT.

#### 실제 사용 사례
VS Code 등 다수 앱이 사용(electronjs.org 앱 목록에 기재된 것으로 알려짐; 이번 조사에서 개별 확인은 조사되지 않음).

#### 장점
렌더링 일관성(Chromium 번들). 성숙한 도구·E2E 지원. 자체 보안 패치 배포.

#### 단점
설치 용량 큼. Node 권한 모델은 개발자가 contextIsolation 등을 직접 강화해야 함. Rust 코어와 별도 네이티브 모듈 필요.

#### 대안
Tauri 2

#### 최종 결론
**제외**

#### 공식 자료
- https://www.electronjs.org/
- https://github.com/electron/electron

### iced

#### 기술명
iced

#### 역할
순수 Rust GUI(Elm 스타일).

#### 선정 이유
Rust 단일 스택 후보로 검토.

#### 시장 동향
GitHub `iced-rs/iced`: ★32,239, 최근 push 2026-12-05, 최신 릴리스 `0.14.0` (2025-12-07) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 1.0 미만.

#### 실제 사용 사례
조사되지 않음.

#### 장점
웹뷰 없음, Rust만으로 UI.

#### 단점
마크다운·코드 에디터·터미널 등 리치 위젯을 직접 만들거나 대체 필요. 1.0 미만 API. 접근성·IME는 조사되지 않음.

#### 대안
Tauri 2

#### 최종 결론
**제외**

#### 공식 자료
- https://iced.rs/
- https://github.com/iced-rs/iced

### egui

#### 기술명
egui

#### 역할
즉시 모드 Rust GUI.

#### 선정 이유
Rust 단일 스택 후보로 검토.

#### 시장 동향
GitHub `emilk/egui`: ★32,730, 최근 push 2026-12-08, 최신 릴리스 `0.38.0` (2026-12-01) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 1.0 미만.

#### 실제 사용 사례
조사되지 않음.

#### 장점
설정 쉬움, 도구형 UI에 적합.

#### 단점
고밀도 문서형 UI(마크다운, 에디터) 부적합 가능. 디자인 시스템 구축 비용. 1.0 미만.

#### 대안
Tauri 2

#### 최종 결론
**제외**

#### 공식 자료
- https://github.com/emilk/egui

### Slint

#### 기술명
Slint

#### 역할
선언형 Rust/C++/JS GUI 툴킷.

#### 선정 이유
Rust 단일 스택 후보로 검토.

#### 시장 동향
GitHub `slint-ui/slint`: ★24,879, 최근 push 2026-12-08, 최신 릴리스 `v1.19.1` (2026-11-24) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 라이선스 모델(GPL/로열티프리/상용)은 조사되지 않음 — 채택 시 확인 필요.

#### 실제 사용 사례
조사되지 않음.

#### 장점
네이티브 UI, 1.x.

#### 단점
리치 텍스트·에디터·터미널 위젯 생태계 부족 가능. 라이선스 확인 필요.

#### 대안
Tauri 2

#### 최종 결론
**제외**

#### 공식 자료
- https://slint.dev/
- https://github.com/slint-ui/slint

### Dioxus

#### 기술명
Dioxus

#### 역할
Rust로 React 유사 UI를 작성하는 프레임워크(웹/데스크톱).

#### 선정 이유
Rust 풀스택 후보로 검토.

#### 시장 동향
GitHub `DioxusLabs/dioxus`: ★40,068, 최근 push 2026-12-08, 최신 릴리스 `v0.7.11` (2026-11-27) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 1.0 미만.

#### 실제 사용 사례
조사되지 않음.

#### 장점
Rust만으로 UI. 핫 리로드.

#### 단점
1.0 미만. 에디터·터미널 등 JS 생태계 자산 사용 어려움. 디자인 시스템 라이브러리 부족.

#### 대안
Tauri 2

#### 최종 결론
**제외**

#### 공식 자료
- https://dioxuslabs.com/
- https://github.com/DioxusLabs/dioxus

## Frontend 프레임워크

### React

#### 기술명
React

#### 역할
컴포넌트 UI 라이브러리.

#### 선정 이유
shadcn/ui·Radix·TanStack·Monaco 래퍼 등 후보 라이브러리 대부분이 React 우선. 에이전트·기여자 숙련도 높음(추측 아님: 아래 스택 선택의 직접 근거는 라이브러리 호환).

#### 시장 동향
GitHub `facebook/react`: ★252,537, 최근 push 2026-12-08, 최신 릴리스 `v19.3.1` (2026-10-14) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 

#### 실제 사용 사례
조사되지 않음.

#### 장점
거대한 생태계 호환, 풍부한 Tauri 예제 가능.

#### 단점
보일러플레이트·상태 규율 필요. 런타임 크기(Svelte 대비)는 조사되지 않음.

#### 대안
Vue, Svelte

#### 최종 결론
**채택**

#### 공식 자료
- https://react.dev/
- https://github.com/facebook/react

### Vue

#### 기술명
Vue

#### 역할
점진적 UI 프레임워크.

#### 선정 이유
대안 비교.

#### 시장 동향
GitHub `vuejs/core`: ★55,309, 최근 push 2026-12-09, 최신 릴리스 `v3.5.47` (2026-12-03) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
학습 곡선 완만, 공식 라우터/스토어.

#### 단점
shadcn/ui 계열 대응(포트) 의존. React 대비 팀 합의 필요.

#### 대안
React

#### 최종 결론
**보류**

#### 공식 자료
- https://vuejs.org/
- https://github.com/vuejs/core

### Svelte

#### 기술명
Svelte

#### 역할
컴파일러 기반 UI 프레임워크.

#### 선정 이유
대안 비교.

#### 시장 동향
GitHub `sveltejs/svelte`: ★90,349, 최근 push 2026-12-08, 최신 릴리스 `svelte@5.60.2` (2026-12-04) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
작은 번들, 간결한 문법.

#### 단점
Monaco/xterm 래퍼·디자인 시스템 컴포넌트 선택지가 React보다 좁을 수 있음(미검증).

#### 대안
React

#### 최종 결론
**보류**

#### 공식 자료
- https://svelte.dev/
- https://github.com/sveltejs/svelte

## TypeScript vs JavaScript

### TypeScript

#### 기술명
TypeScript

#### 역할
정적 타입 JS 상위집합.

#### 선정 이유
IPC 계약(command 입력·출력 타입)을 프론트에서 명시. 콘텐츠 스키마 타입화.

#### 시장 동향
GitHub `microsoft/TypeScript`: ★112,040, 최근 push 2026-12-08, 최신 릴리스 `v7.0.2` (2026-08-20) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 7.x 변경점은 마이그레이션 시 공식 노트 확인 필요.

#### 실제 사용 사례
조사되지 않음.

#### 장점
타입 안전, IDE 지원, 라이브러리 타입 제공.

#### 단점
빌드 단계·설정 필요. 타입은 런타임 검증을 대체하지 않음(IPC는 Rust에서 재검증).

#### 대안
JavaScript

#### 최종 결론
**채택**

#### 공식 자료
- https://www.typescriptlang.org/
- https://github.com/microsoft/TypeScript

### JavaScript

#### 기술명
JavaScript

#### 역할
동적 타입 스크립트 언어.

#### 선정 이유
비교 대상.

#### 시장 동향
별도 조사 없음: 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
설정 불필요.

#### 단점
IPC 타입 불일치가 런타임에서야 발견됨.

#### 대안
TypeScript

#### 최종 결론
**제외**

#### 공식 자료
- https://developer.mozilla.org/docs/Web/JavaScript

## Styling / UI 컴포넌트

### Tailwind CSS

#### 기술명
Tailwind CSS

#### 역할
유틸리티 CSS.

#### 선정 이유
디자인 토큰을 CSS 변수와 연결, 고밀도 UI 빠른 구성, shadcn/ui 기반.

#### 시장 동향
GitHub `tailwindlabs/tailwindcss`: ★99,230, 최근 push 2026-12-08, 최신 릴리스 `v4.3.5` (2026-11-06) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
토큰화 용이, 번들 작음(JIT), 일관 스타일.

#### 단점
클래스 난립. v4 설정 방식은 구축 시 공식 문서 확인.

#### 대안
CSS Modules, Vanilla Extract(조사되지 않음)

#### 최종 결론
**채택**

#### 공식 자료
- https://tailwindcss.com/
- https://github.com/tailwindlabs/tailwindcss

### shadcn/ui

#### 기술명
shadcn/ui

#### 역할
소스 복사형 React 컴포넌트 모음(Radix+Tailwind 기반).

#### 선정 이유
컴포넌트 소스를 프로젝트가 소유 → 브랜드 토큰(진홍·보라빛 검정) 적용과 고밀도 커스터마이징 자유.

#### 시장 동향
GitHub `shadcn-ui/ui`: ★130,273, 최근 push 2026-12-08, 최신 릴리스 `shadcn@4.24.1` (2026-12-04) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
의존성 락인 낮음, 접근성 기반 컴포넌트.

#### 단점
업데이트 자동 반영 안 됨(수동 diff). 컴포넌트 품질 책임이 프로젝트에 있음.

#### 대안
Mantine, Chakra UI

#### 최종 결론
**채택**

#### 공식 자료
- https://ui.shadcn.com/
- https://github.com/shadcn-ui/ui

### Radix UI (Primitives)

#### 기술명
Radix UI (Primitives)

#### 역할
접근성 있는 헤드리스 React 프리미티브.

#### 선정 이유
다이얼로그·메뉴·탭 등 접근성 처리. shadcn/ui 하위로 간접 사용.

#### 시장 동향
GitHub `radix-ui/primitives`: ★19,827, 최근 push 2026-12-07, 최신 태그 `1.6.7`(GitHub release 객체 없음, 태그만 확인).

#### 실제 사용 사례
조사되지 않음.

#### 장점
헤드리스라 스타일 자유, 접근성.

#### 단점
직접 조합 시 보일러플레이트(shadcn이 완화).

#### 대안
React Aria(조사되지 않음)

#### 최종 결론
**채택**

#### 공식 자료
- https://www.radix-ui.com/primitives
- https://github.com/radix-ui/primitives

### Mantine

#### 기술명
Mantine

#### 역할
스타일 포함 React 컴포넌트 라이브러리.

#### 선정 이유
대안 비교.

#### 시장 동향
GitHub `mantinedev/mantine`: ★32,091, 최근 push 2026-12-08, 최신 릴리스 `9.9.0` (2026-12-04) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
완성형 컴포넌트·훅 다수.

#### 단점
자체 스타일 시스템 → Tailwind 토큰 중심 설계와 이중화. 브랜드 커스터마이징 비용.

#### 대안
shadcn/ui

#### 최종 결론
**제외**

#### 공식 자료
- https://mantine.dev/
- https://github.com/mantinedev/mantine

### Chakra UI

#### 기술명
Chakra UI

#### 역할
스타일 포함 React 컴포넌트 라이브러리.

#### 선정 이유
대안 비교.

#### 시장 동향
GitHub `chakra-ui/chakra-ui`: ★40,788, 최근 push 2026-12-08, 최신 릴리스 `@chakra-ui/panda-preset@3.38.0` (2026-11-03; 모노레포 패키지별 릴리스) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
완성형 컴포넌트, 테마 시스템.

#### 단점
Mantine과 동일한 이중화 문제.

#### 대안
shadcn/ui

#### 최종 결론
**제외**

#### 공식 자료
- https://chakra-ui.com/
- https://github.com/chakra-ui/chakra-ui

## 상태 관리

### Zustand

#### 기술명
Zustand

#### 역할
최소 React 전역 상태 스토어.

#### 선정 이유
UI 상태(선택 레슨, 패널 레이아웃) 전용. 서버성 데이터는 TanStack Query로 분리.

#### 시장 동향
GitHub `pmndrs/zustand`: ★59,257, 최근 push 2026-12-07, 최신 릴리스 `v5.1.0` (2026-11-06) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 라이선스 MIT.

#### 실제 사용 사례
조사되지 않음.

#### 장점
보일러플레이트 적음, 작음.

#### 단점
대규모 규율은 개발자 몫.

#### 대안
Redux Toolkit, Jotai

#### 최종 결론
**채택**

#### 공식 자료
- https://zustand.docs.pmnd.rs/
- https://github.com/pmndrs/zustand

### Redux Toolkit

#### 기술명
Redux Toolkit

#### 역할
Redux 공식 권장 도구 세트.

#### 선정 이유
대안 비교.

#### 시장 동향
GitHub `reduxjs/redux-toolkit`: ★11,250, 최근 push 2026-12-08, 최신 릴리스 `v2.16.0` (2026-11-29) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
엄격한 패턴, 디버깅 도구.

#### 단점
이 규모의 로컬 앱에는 과함.

#### 대안
Zustand

#### 최종 결론
**제외**

#### 공식 자료
- https://redux-toolkit.js.org/
- https://github.com/reduxjs/redux-toolkit

### Jotai

#### 기술명
Jotai

#### 역할
원자 단위 상태.

#### 선정 이유
대안 비교.

#### 시장 동향
GitHub `pmndrs/jotai`: ★21,473, 최근 push 2026-12-01, 최신 릴리스 `v3.1.0` (2026-12-01) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
세밀한 구독.

#### 단점
Zustand와 중복 도입 방지를 위해 1개만 선택.

#### 대안
Zustand

#### 최종 결론
**보류**

#### 공식 자료
- https://jotai.org/
- https://github.com/pmndrs/jotai

### TanStack Query

#### 기술명
TanStack Query

#### 역할
비동기 데이터 캐시/동기화.

#### 선정 이유
Tauri `invoke` 결과(레슨 목록, 진행도)의 캐시·무효화·로딩/오류 상태 관리. IPC 래퍼를 queryFn으로 사용 예정.

#### 시장 동향
GitHub `TanStack/query`: ★50,895, 최근 push 2026-12-09, 최신 릴리스 태그 `v5.90.3`; 릴리스 `release-2026-12-08-0832` (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
캐시·재시도·무효화 표준화.

#### 단점
로컬 IPC는 네트워크 재시도 기본값을 조정해야 함(구현 시 설정).

#### 대안
수동 useEffect, SWR(조사되지 않음)

#### 최종 결론
**채택**

#### 공식 자료
- https://tanstack.com/query
- https://github.com/TanStack/query

## 라우팅

### React Router

#### 기술명
React Router

#### 역할
React 라우팅 라이브러리.

#### 선정 이유
화면 6개 수준의 SPA 내비게이션. 데스크톱은 SSR 불필요하므로 SPA/라이브러리 모드로 사용 예정(8.x에서 모드 구성은 도입 시 공식 문서 확인).

#### 시장 동향
GitHub `remix-run/react-router`: ★56,666, 최근 push 2026-12-08, 최신 릴리스 `react-router@8.5.3` (2026-11-24) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
익숙한 API, 안정적 유지보수.

#### 단점
8.x 마이그레이션 노트 확인 필요.

#### 대안
TanStack Router

#### 최종 결론
**채택**

#### 공식 자료
- https://reactrouter.com/
- https://github.com/remix-run/react-router

### TanStack Router

#### 기술명
TanStack Router

#### 역할
타입 안전 React 라우터.

#### 선정 이유
대안 비교.

#### 시장 동향
GitHub `TanStack/router`: ★15,505, 최근 push 2026-12-08, 최신 릴리스 `release-2026-12-05-1858` (2026-12-05) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
경로·파라미터 타입 안전.

#### 단점
화면이 적어 이득 작음. TanStack Query와 통합은 장점이나 필수 아님.

#### 대안
React Router

#### 최종 결론
**보류**

#### 공식 자료
- https://tanstack.com/router
- https://github.com/TanStack/router

## Rust 라이브러리

### Tokio

#### 기술명
Tokio

#### 역할
Rust 비동기 런타임.

#### 선정 이유
실습 환경 수명주기, 타임아웃, 취소, 이벤트 스트리밍. Tauri가 내부적으로 사용.

#### 시장 동향
GitHub `tokio-rs/tokio`: ★34,009, 최근 push 2026-12-07, 최신 릴리스 `tokio-1.54.1` (2026-10-21) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
성숙한 비동기 생태계, 타이머·채널·취소.

#### 단점
DB 등 동기 API는 `spawn_blocking` 필요.

#### 대안
async-std 등(조사되지 않음)

#### 최종 결론
**채택**

#### 공식 자료
- https://tokio.rs/
- https://github.com/tokio-rs/tokio

### Serde

#### 기술명
Serde

#### 역할
Rust 직렬화/역직렬화.

#### 선정 이유
IPC 페이로드, 콘텐츠 메타(TOML/YAML/JSON) 파싱, `deny_unknown_fields`로 엄격 검증.

#### 시장 동향
GitHub `serde-rs/serde`: ★11,179, 최근 push 2026-12-08, 최신 릴리스 `v1.0.230` (2026-12-08) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
사실상 Rust 표준 직렬화.

#### 단점
검증 로직(범위, 경로)은 별도 구현 필요.

#### 대안
—

#### 최종 결론
**채택**

#### 공식 자료
- https://serde.rs/
- https://github.com/serde-rs/serde

### SQLx

#### 기술명
SQLx

#### 역할
비동기 SQL 툴킷(컴파일 타임 쿼리 검사 지원).

#### 선정 이유
SQLite 접근 후보.

#### 시장 동향
GitHub `launchbadge/sqlx`: ★17,915, 최근 push 2026-12-04, 최신 태그 `v0.9.1`(release 객체 없음).

#### 실제 사용 사례
조사되지 않음.

#### 장점
비동기, 마이그레이션, 컴파일 타임 검사.

#### 단점
컴파일 타임 검사는 DB/오프라인 메타데이터 준비 필요. 단일 사용자 로컬 DB에는 과함.

#### 대안
rusqlite

#### 최종 결론
**보류**

#### 공식 자료
- https://docs.rs/sqlx
- https://github.com/launchbadge/sqlx

### rusqlite

#### 기술명
rusqlite

#### 역할
SQLite 동기 Rust 바인딩.

#### 선정 이유
로컬 단일 사용자 진행도 저장. `bundled` 기능으로 SQLite 내장 가능(도입 시 문서 확인). 호출은 `spawn_blocking` 경유.

#### 시장 동향
GitHub `rusqlite/rusqlite`: ★4,660, 최근 push 2026-12-08, 최신 릴리스 `v0.43.0` (2026-11-15) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
단순, 의존성 적음, SQLite 기능 직접 노출.

#### 단점
동기 API, 마이그레이션 도구 별도(예: 간단한 버전 테이블 직접 구현).

#### 대안
SQLx

#### 최종 결론
**채택**

#### 공식 자료
- https://docs.rs/rusqlite
- https://github.com/rusqlite/rusqlite

### thiserror

#### 기술명
thiserror

#### 역할
에러 타입 derive 매크로.

#### 선정 이유
코어 모듈 경계의 타입 있는 에러(IPC 오류 코드 매핑).

#### 시장 동향
GitHub `dtolnay/thiserror`: ★5,769, 최근 push 2026-11-23, 최신 릴리스 `2.0.21` (2026-09-23) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
보일러플레이트 제거, 경계 에러 명확.

#### 단점
—

#### 대안
anyhow, 수동 구현

#### 최종 결론
**채택**

#### 공식 자료
- https://docs.rs/thiserror
- https://github.com/dtolnay/thiserror

### anyhow

#### 기술명
anyhow

#### 역할
동적 에러 컨텍스트.

#### 선정 이유
앱 최상위·내부 도구에서만 사용. 모듈 경계 공개 에러에는 사용 안 함.

#### 시장 동향
GitHub `dtolnay/anyhow`: ★6,863, 최근 push 2026-12-06, 최신 릴리스 `1.0.105` (2026-11-23) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
간편한 컨텍스트 체인.

#### 단점
타입 구분 불가 → IPC 오류 매핑에 부적합.

#### 대안
thiserror

#### 최종 결론
**채택**

#### 공식 자료
- https://docs.rs/anyhow
- https://github.com/dtolnay/anyhow

### tracing

#### 기술명
tracing

#### 역할
구조적 로깅/계측.

#### 선정 이유
로그 필드 단위 마스킹(민감정보 제거), 실습 세션별 span.

#### 시장 동향
GitHub `tokio-rs/tracing`: ★7,171, 최근 push 2026-11-12, 최신 릴리스 `tracing-appender-0.2.5` (2026-04-17; 모노레포 패키지별) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
구조화 필드, span, 필터.

#### 단점
마스킹 레이어는 직접 구현.

#### 대안
log 크레이트(조사되지 않음)

#### 최종 결론
**채택**

#### 공식 자료
- https://docs.rs/tracing
- https://github.com/tokio-rs/tracing

### Tauri command

#### 기술명
Tauri command

#### 역할
Tauri의 Rust 함수 → 프론트 IPC 진입점.

#### 선정 이유
프론트가 호출할 수 있는 유일한 경로. 각 command에서 입력 검증·권한 확인. 임의 명령 실행 command는 만들지 않음.

#### 시장 동향
Tauri 2 릴리스에 포함(위 Tauri 2 항목 참조).

#### 실제 사용 사례
조사되지 않음.

#### 장점
타입 있는 인자(Serde), capability로 노출 제어.

#### 단점
command 수가 늘면 검증 코드 분산 → 코어 서비스 계층에 집중 필요.

#### 대안
event/channel(스트리밍용), 로컬 HTTP 서버(제외)

#### 최종 결론
**채택**

#### 공식 자료
- https://tauri.app/develop/calling-rust/

## 에디터 / 터미널

### Monaco Editor

#### 기술명
Monaco Editor

#### 역할
VS Code의 코드 에디터 컴포넌트.

#### 선정 이유
실습 코드/설정 보기·편집(Phase 3 이후). 지연 로딩.

#### 시장 동향
GitHub `microsoft/monaco-editor`: ★47,052, 최근 push 2026-12-08, 최신 릴리스 `v0.58.0` (2026-11-23) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 저장소 설명상 VS Code 에디터 기반.

#### 실제 사용 사례
VS Code가 사용한다고 저장소에 명시(독립 확인은 조사되지 않음).

#### 장점
풍부한 기능, 하이라이팅.

#### 단점
번들 큼, 워커 설정 필요(Vite). 모바일 부적합(데스크톱이라 무관).

#### 대안
CodeMirror 6

#### 최종 결론
**채택**

#### 공식 자료
- https://microsoft.github.io/monaco-editor/
- https://github.com/microsoft/monaco-editor

### CodeMirror 6

#### 기술명
CodeMirror 6

#### 역할
모듈형 웹 코드 에디터.

#### 선정 이유
경량 대안.

#### 시장 동향
GitHub `codemirror/dev`·`codemirror/view`: 아카이브 상태, 최종 push 2026-04. 이전 위치/유지보수 현황은 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
가볍고 모듈형.

#### 단점
공식 저장소 아카이브 확인 → 현재 유지보수 경로 확인 전까지 판단 보류.

#### 대안
Monaco

#### 최종 결론
**보류**

#### 공식 자료
- https://codemirror.net/

### xterm.js

#### 기술명
xterm.js

#### 역할
웹 터미널 렌더러.

#### 선정 이유
시뮬레이션 터미널 UI 출력용. 실제 셸/PTY는 연결하지 않음(보안). 가짜 셸은 Rust 코어의 실습 엔진이 이벤트로 공급.

#### 시장 동향
GitHub `xtermjs/xterm.js`: ★21,409, 최근 push 2026-12-07, 최신 릴리스 `6.0.0` (2025-12-22) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
VS Code 터미널이 사용한다는 점은 알려져 있으나 이번 조사에서 확인: 조사되지 않음.

#### 장점
터미널 UX 표준 컴포넌트.

#### 단점
실제 PTY 연결 시 임의 명령 실행 위험 → 본 제품에서는 금지.

#### 대안
직접 구현 DOM 렌더

#### 최종 결론
**채택**

#### 공식 자료
- https://xtermjs.org/
- https://github.com/xtermjs/xterm.js

## 저장소

### SQLite

#### 기술명
SQLite

#### 역할
임베디드 SQL DB.

#### 선정 이유
진행도, 설정, 실습 이력 저장. 단일 파일, 백업 쉬움.

#### 시장 동향
별도 지표 조사: 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
서버 불필요, 트랜잭션.

#### 단점
동시 쓰기 제한(단일 사용자 앱에서는 문제 없음 예상). 스키마 마이그레이션 직접 관리.

#### 대안
JSON 파일, 임베디드 KV(조사되지 않음)

#### 최종 결론
**채택**

#### 공식 자료
- https://www.sqlite.org/

### tauri-plugin-sql

#### 기술명
tauri-plugin-sql

#### 역할
프론트에서 SQL을 직접 실행하는 Tauri 플러그인.

#### 선정 이유
대안 비교.

#### 시장 동향
GitHub `tauri-apps/plugins-workspace`: ★1,863, 최근 push 2026-12-08. 플러그인별 릴리스는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
프론트에서 쉬운 DB 접근.

#### 단점
프론트가 SQL 접근권을 가짐 → '민감 동작은 Rust에서 검증' 원칙 위반.

#### 대안
rusqlite + Tauri command

#### 최종 결론
**제외**

#### 공식 자료
- https://v2.tauri.app/plugin/sql/
- https://github.com/tauri-apps/plugins-workspace

## 테스트

### Vitest

#### 기술명
Vitest

#### 역할
Vite 네이티브 단위 테스트.

#### 선정 이유
프론트 로직·컴포넌트 단위 테스트.

#### 시장 동향
GitHub `vitest-dev/vitest`: ★17,727, 최근 push 2026-12-08, 최신 릴리스 `v5.1.2` (2026-11-25) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
Vite 설정 공유, 빠름.

#### 단점
jsdom/브라우저 모드 선택 필요.

#### 대안
Jest(조사되지 않음)

#### 최종 결론
**채택**

#### 공식 자료
- https://vitest.dev/
- https://github.com/vitest-dev/vitest

### React Testing Library

#### 기술명
React Testing Library

#### 역할
사용자 관점 React 컴포넌트 테스트.

#### 선정 이유
접근성 쿼리 기반 컴포넌트 테스트.

#### 시장 동향
GitHub `testing-library/react-testing-library`: ★19,703, 최근 push 2026-08-27, 최신 릴리스 `v16.3.3` (2026-08-27) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
구현 세부 대신 동작 검증.

#### 단점
최근 push가 3개월 이상 전(활동 낮음 신호; 영향은 조사되지 않음).

#### 대안
Vitest Browser Mode(조사되지 않음)

#### 최종 결론
**채택**

#### 공식 자료
- https://testing-library.com/docs/react-testing-library/intro/
- https://github.com/testing-library/react-testing-library

### Playwright

#### 기술명
Playwright

#### 역할
브라우저 E2E.

#### 선정 이유
프론트 E2E(Tauri 명령은 mock). 실제 Tauri 앱 E2E는 `tauri-driver`(WebDriver) 별도 평가(Phase 6).

#### 시장 동향
GitHub `microsoft/playwright`: ★102,124, 최근 push 2026-12-09, 최신 릴리스 `v1.65.2` (2026-12-01) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. `tauri-apps/tauri` 릴리스에 `tauri-driver-v2.2.0`(2026-11-28) 존재.

#### 실제 사용 사례
조사되지 않음.

#### 장점
다중 브라우저, 강력한 디버깅.

#### 단점
Tauri 웹뷰 직접 구동은 공식 지원 범위 조사되지 않음.

#### 대안
tauri-driver+WebDriver

#### 최종 결론
**채택**

#### 공식 자료
- https://playwright.dev/
- https://github.com/microsoft/playwright

### cargo test (Rust 내장 테스트)

#### 기술명
cargo test (Rust 내장 테스트)

#### 역할
Rust 단위/통합 테스트.

#### 선정 이유
실습 엔진 독립 테스트(Tauri 없이 코어 크레이트 단독).

#### 시장 동향
Rust 툴체인 내장(별도 릴리스 없음).

#### 실제 사용 사례
조사되지 않음.

#### 장점
추가 의존성 없음.

#### 단점
프로퍼티/스냅샷 테스트는 별도 크레이트 필요(조사되지 않음).

#### 대안
nextest(조사되지 않음)

#### 최종 결론
**채택**

#### 공식 자료
- https://doc.rust-lang.org/cargo/commands/cargo-test.html

## 빌드 / 품질

### pnpm

#### 기술명
pnpm

#### 역할
Node 패키지 매니저.

#### 선정 이유
오너 결정(2026-12-09): 패키지 매니저는 pnpm.

#### 시장 동향
GitHub `pnpm/pnpm`: ★37,239, 최근 push 2026-12-09, 최신 릴리스 `v12.28.0` (2026-12-07) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음. 라이선스 MIT.

#### 실제 사용 사례
조사되지 않음.

#### 장점
엄격한 의존성 해석, 디스크 절약(공식 주장; 이번 조사에서 수치 검증: 조사되지 않음).

#### 단점
npm 대비 도구 호환 이슈 가능(조사되지 않음). CI에서 버전 고정 필요.

#### 대안
npm, Yarn

#### 최종 결론
**채택**

#### 공식 자료
- https://pnpm.io/
- https://github.com/pnpm/pnpm

### Vite

#### 기술명
Vite

#### 역할
프론트 빌드/개발 서버.

#### 선정 이유
Tauri 프론트 빌드의 표준 조합, Vitest와 설정 공유.

#### 시장 동향
GitHub `vitejs/vite`: ★84,553, 최근 push 2026-12-08, 최신 릴리스 `v8.4.2` (2026-12-08) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
빠른 HMR, 풍부한 플러그인.

#### 단점
메이저 버전 변경이 잦아 도입 시 마이그레이션 노트 확인.

#### 대안
webpack(조사되지 않음)

#### 최종 결론
**채택**

#### 공식 자료
- https://vite.dev/
- https://github.com/vitejs/vite

### ESLint

#### 기술명
ESLint

#### 역할
JS/TS 린터.

#### 선정 이유
프론트 규칙 강제.

#### 시장 동향
GitHub `eslint/eslint`: ★27,710, 최근 push 2026-12-08, 최신 릴리스 `v10.16.0` (2026-11-27) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
규칙·플러그인 생태계.

#### 단점
설정 복잡(flat config).

#### 대안
Biome

#### 최종 결론
**채택**

#### 공식 자료
- https://eslint.org/
- https://github.com/eslint/eslint

### Prettier

#### 기술명
Prettier

#### 역할
코드 포매터.

#### 선정 이유
포맷 통일.

#### 시장 동향
GitHub `prettier/prettier`: ★52,687, 최근 push 2026-12-08, 최신 릴리스 `3.10.2` (2026-12-03) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
설정 최소, 널리 지원.

#### 단점
린트와 별도 도구.

#### 대안
Biome

#### 최종 결론
**채택**

#### 공식 자료
- https://prettier.io/
- https://github.com/prettier/prettier

### rustfmt

#### 기술명
rustfmt

#### 역할
Rust 공식 포매터.

#### 선정 이유
Rust 포맷 통일(`cargo fmt --check` CI).

#### 시장 동향
GitHub `rust-lang/rustfmt`: ★7,063, 최근 push 2026-12-08. GitHub 릴리스 `v1.6.0`(2023-07)이나 도구는 Rust 툴체인과 함께 배포됨.

#### 실제 사용 사례
조사되지 않음.

#### 장점
공식, 설정 최소.

#### 단점
—

#### 대안
—

#### 최종 결론
**채택**

#### 공식 자료
- https://github.com/rust-lang/rustfmt
- https://rust-lang.github.io/rustfmt/

### clippy

#### 기술명
clippy

#### 역할
Rust 공식 린터.

#### 선정 이유
`cargo clippy -- -D warnings` CI.

#### 시장 동향
GitHub `rust-lang/rust-clippy`: ★13,738, 최근 push 2026-12-08. 툴체인 동봉(별도 GitHub 릴리스 없음).

#### 실제 사용 사례
조사되지 않음.

#### 장점
공식, 관용구 점검.

#### 단점
—

#### 대안
—

#### 최종 결론
**채택**

#### 공식 자료
- https://github.com/rust-lang/rust-clippy
- https://doc.rust-lang.org/clippy/

### Biome

#### 기술명
Biome

#### 역할
린트+포맷 통합 도구.

#### 선정 이유
ESLint+Prettier 대체 후보.

#### 시장 동향
GitHub `biomejs/biome`: ★26,415, 최근 push 2026-12-08, 최신 릴리스 `@biomejs/biome@2.6.10` (2026-12-03) (2026-12-09 `gh api` 조회). 점유율·순위는 조사되지 않음.

#### 실제 사용 사례
조사되지 않음.

#### 장점
단일 도구, 빠름.

#### 단점
ESLint 플러그인 규칙(React/접근성 등) 동등성은 조사되지 않음.

#### 대안
ESLint+Prettier

#### 최종 결론
**보류**

#### 공식 자료
- https://biomejs.dev/
- https://github.com/biomejs/biome

## 요약 스택 표

| 영역 | 사용 | 보류 | 제외 |
|---|---|---|---|
| Desktop 프레임워크 | Tauri 2 | - | Electron, iced, egui, Slint, Dioxus |
| Frontend 프레임워크 | React | Vue, Svelte | - |
| TypeScript vs JavaScript | TypeScript | - | JavaScript |
| Styling / UI 컴포넌트 | Tailwind CSS, shadcn/ui, Radix UI (Primitives) | - | Mantine, Chakra UI |
| 상태 관리 | Zustand, TanStack Query | Jotai | Redux Toolkit |
| 라우팅 | React Router | TanStack Router | - |
| Rust 라이브러리 | Tokio, Serde, rusqlite, thiserror, anyhow, tracing, Tauri command | SQLx | - |
| 에디터 / 터미널 | Monaco Editor, xterm.js | CodeMirror 6 | - |
| 저장소 | SQLite | - | tauri-plugin-sql |
| 테스트 | Vitest, React Testing Library, Playwright, cargo test (Rust 내장 테스트) | - | - |
| 빌드 / 품질 | pnpm, Vite, ESLint, Prettier, rustfmt, clippy | Biome | - |

## 도입 시 확인할 사항

- 지원 OS: macOS 먼저, Windows는 Phase 9 전 추가(PRODUCT_SPEC §6). 웹뷰·E2E 전략은 이에 맞춤.
- YAML 파서: `serde-saphyr`(`deserialize`만). Serde 타입으로 바로 읽고 `deny_unknown_fields`를 쓸 수 있어 선정. 다른 파서와의 비교 조사는 하지 않음.
- 마크다운 렌더: `react-markdown`. 기본적으로 원시 HTML을 렌더링하지 않아 선정.
- CodeMirror 저장소 아카이브의 이전 위치 확인 필요(보류 해제 조건).
