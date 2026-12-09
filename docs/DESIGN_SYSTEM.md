# DESIGN_SYSTEM — UI/UX 방향 (Phase 0~1)

> 2026-12-09 · 방향만 정의. 최종 값은 구현 Phase에서 대비 검사로 확정. 브랜딩은 BRIEF 따름(변경 금지).

## 1. 디자인 방향

- **Modern Developer Tool**, **Dark Theme First**, **고밀도**, 일관된 디자인 시스템. 검정+초록 구식 해커 스타일 지양.
- 레퍼런스 성격: IDE/문서 도구처럼 정보 밀도 높고 차분한 UI. 마스코트의 엄하고 신비한 톤은 일러스트·빈 화면·피드백 문구에만 절제해 사용(캐릭터 이름은 HoodMan, 제품명은 Hood).
- 가독성 우선: 본문 읽기 폭 제한, 코드·터미널은 모노스페이스.

## 2. 화면 구성·내비게이션

- 좌측 고정 사이드바(아이콘+라벨 축소 가능): Dashboard / Learning Center / Practice Lab / Lab Environment / Progress / Settings.
- 상단 얇은 바: 현재 위치(breadcrumb), 환경 상태 칩(Ready/Running/Failed), 전역 검색(후속).
- Learning Center: 3열(토픽 트리 · 레슨 본문 · 목차/실습 링크).
- Practice Lab: 분할 레이아웃(목표/힌트 패널 · 에디터 · 시뮬레이션 터미널), 패널 크기 조절·저장.
- Lab Environment: 환경 카드(상태·리소스 사용·초기화/종료), 초기화·삭제 등 위험 동작은 확인 모달(전체 초기화는 2단계 확인)로 구분.
- 라우팅: 영역별 최상위 라우트 6개 + 상세(레슨/시나리오 ID). 키보드: 사이드바 이동, 명령 팔레트(후속).
- 안전 표식: 외부 네트워크 차단·시뮬레이션 모드를 상단 칩으로 항상 노출.

## 3. 토큰 방향

색은 브랜딩(어두운 보라빛 검정 + 진홍 `#e5383b`) 기준. 폰트 선택은 구현 시 결정. 수치는 제안이며 구현 시 WCAG 대비로 검증.

| 토큰 그룹 | 방향 |
|---|---|
| surface | 보라빛 검정 계열 3~4단계(bg / panel / raised / overlay), 낮은 채도 |
| accent | 진홍 `#e5383b` 주 강조(버튼, 포커스 링, 진행도), hover/active는 명도 단계 |
| text | primary / secondary / muted, 본문은 AA 이상 |
| semantic | success / warning / danger / info — 초록은 success 용도로만 제한, 화면 주조색 금지 |
| border | 낮은 대비 1px 구분선 |
| 타이포 | UI: 한국어 가독성 좋은 산세리프(시스템 폰트 우선), 코드: 모노스페이스; 고밀도 스케일(12/13/14/16) |
| spacing/radius | 4px 그리드, radius 소(4~6px) |
| motion | 짧고 절제(≤150ms), reduced-motion 존중 |

구현 방식: CSS 변수로 토큰 정의 → Tailwind 테마에 연결 → shadcn/ui 컴포넌트는 소스 소유 후 토큰만 참조. 다크 전용. Light 테마는 MVP에서 제외(오너 결정): 토큰 구조는 유지하되 라이트 값·테마 설정은 두지 않는다.

## 4. 컴포넌트 우선순위

Button, Input, Tabs, Dialog(확인 모달), Tooltip, Resizable Panels, Tree, Markdown 렌더러, Terminal 래퍼, Code Editor 래퍼, Status Chip, Toast, Progress Bar.

## 5. 접근성·일관성

키보드 전 구간 조작, 포커스 링 가시성, 색만으로 상태 전달 금지, 명도 대비 검사. 확정 요구: 키보드만으로 전체 조작 + WCAG AA 대비, 스크린리더는 Radix 기본 수준(PRODUCT_SPEC §6 결정 11). UI 문자열은 한국어 먼저, i18n 구조로 분리(영어는 나중). 명령어·도구 이름은 원문.

## 7. 앱 셸·표면·확대 (2026-12-09 개정)

- **표면 단계**: `--bg #1a1722`(본문 바탕) < `--panel #242030`(사이드바·제목 바·카드) < `--raised #2f2a3b`(hover·선택) < `--overlay #3b3548`(팝업·진행률 트랙). 순수 검정에 가까운 값은 쓰지 않는다. 카드·패널은 `panel` + 1px `--border #4a4458`.
- **글자 대비**: primary `#f3f1f8` / secondary `#c9c3d6` / muted `#a8a1b8` 모두 bg·panel·raised 위에서 AA(4.5:1) 이상. 값은 A11Y_REVIEW.md.
- **사이드바**: 펼침 13rem / 접힘 3.5rem(아이콘만, `title`·sr-only 라벨 유지). 1024px 미만이면 자동 접힘, 하단 토글 버튼(`aria-expanded`)으로 직접 전환. 메뉴는 구분선으로 그룹(Dashboard / 학습 / Settings). 현재 메뉴 = `raised` 배경 + 좌측 3px 진홍 막대 + 굵은 글자.
- **제목 바**: 본문 위 2.75rem 고정 바에 `Hood / 현재 메뉴`(제목은 h1이 아님; 화면 h1은 각 페이지가 가짐).
- **본문**: 여백 1rem(≥640px 1.5rem), 최대 너비 90rem 가운데 정렬. 창 최소 크기 640×480.
- **확대·축소**: Cmd/Ctrl + `+` / `−` / `0`으로 다섯 단계(14·16·18·20·22px 루트 글꼴) 이동, 설정에 저장돼 다음 실행에도 유지. Settings의 '화면 크기' 라디오와 같은 설정 하나다(글꼴 크기 설정을 대체). 크기는 모두 rem이라 함께 커진다.

## 6. Learning Center 규칙 (2026-12-09 개편)

- 3단 구조: 과정 목록(`/learning`, 카드) → 과정(`/learning/course/:id`, 단계 목록+연결 실습) → 레슨(`/learning/:lessonId`). 세 화면 모두 상단에 위치 표시(`Breadcrumb`: Learning Center > 과정 > 레슨, 현재 항목은 `aria-current`).
- 과정 카드: 번호·제목·설명·레슨 수·예상 시간·진행률 바·연결 실습. 이어서 학습할 과정은 `accent` 테두리+"학습 중" 배지, 그 과정만 진홍 버튼. 맨 위 "다음 할 일" 띠에 큰 버튼 하나.
- 단계 표시(`LessonSteps`): 완료=success 체크, 다음 차례=진홍 채움 원+"다음 차례" 글자, 나머지=번호 원. 잠금은 없다. 현재 읽는 레슨은 `raised` 바탕+왼쪽 2px 진홍 선. 색만으로 구분하지 않고 글자("완료", "다음 차례")를 함께 둔다.
- 목록과 본문 구분: 레슨 화면 좌측 목차는 `panel` 바탕+`border` 상자(≥1024px), 좁으면 숨기고 위치 표시·이전/다음으로 이동.
- 본문 읽기: 폭 `70ch`, 15px/1.85. h2 1.1875rem+하단 구분선, h3 1rem, 코드 블록은 `--bg`(가장 어두운 면)+`border`, 인라인 코드는 `--overlay`+`border`. `blockquote`는 핵심 요약 상자(`panel`+왼쪽 3px 진홍).
- 레슨 끝: 높이 48px "학습 완료"(완료 후엔 success 상태 띠), 이전/다음 카드(제목 표시), 과정의 마지막 레슨에는 연결 실습 버튼. 과정↔실습 연결은 `src/lib/learning.ts`의 `courseLab`.

## 7. 터미널 창 (Practice Lab)

- 터미널은 macOS 창처럼 그린다: 제목 막대(`--raised`) + 본문(`--bg`, 글자 `--text-primary`) + `--control-border` 테두리. 제목은 "Hood Terminal — <실습 이름>".
- 신호등 버튼 12px(누르는 영역 24px), 호버·포커스 때 기호(× – +). 색은 `terminalWindow.css`의 `--light-*`만 쓴다(전역 토큰 아님, success 초록 제한 규칙의 예외는 이 세 원뿐). 빨강=실습 종료(확인), 노랑=접기(세션 유지), 초록=크게 보기(Esc로 복귀). 모두 `aria-label`·키보드 지원.
- 터미널 색: 프롬프트 사용자@호스트=success, 경로=info, 커서=accent, 선택 영역=accent 25%, ANSI red=accent. HoodMan 배너는 눈과 Hood 글자만 진홍.
- 시작 연출(≤2초): 커서 깜빡임 → 부팅 줄 → 배너 → 인사. 아무 키나 Esc로 건너뜀. `prefers-reduced-motion`과 e2e 빌드(`VITE_E2E=1`)는 연출 없이 배너만. 가로 60칸 미만은 한 줄 인사.

## 8. 아이콘·워드마크

- 원본은 `assets/hoodman-icon.svg` 하나. 고치면 `public/hoodman-icon.svg`에 복사하고 `pnpm tauri icon assets/hoodman-icon.svg`로 `src-tauri/icons/`를 다시 만든다(데스크톱 전용: 생기는 `ios/`·`android/` 폴더는 지운다).
- 타일은 진홍 그라데이션, 캐릭터는 어두운 실루엣 + 밝은 림(`#ffe3e4`), 노트북 "Hood"는 흰 발광. 어두운 타일로 되돌리지 않는다(어두운 배경에 묻힌다). 타일 위에 색 필터·투명도를 씌우지 않는다.
- 앱 안 로고는 2rem 이상. 사이드바에서는 `bg` 바탕 + 1px `border` 상자에 두고, 아래 구분선으로 메뉴와 나눈다. 접히면 로고만 남긴다.
- 워드마크 "Hood": 1.25rem, bold, `tracking-tight`, `text-primary`. 로고 오른쪽에만 쓴다.
