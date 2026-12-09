# A11Y_REVIEW — 접근성 점검 (2026-12-09)

기준: PRODUCT_SPEC 결정(키보드만으로 전체 조작, WCAG AA 대비, 스크린리더는 Radix 기본 수준). 대비는 토큰 값으로 WCAG 상대 휘도 공식으로 계산했다.

## 키보드

| 항목 | 결과 | 조치 |
|---|---|---|
| 포커스 순서 | 사이드바 5개 → 본문. 매번 사이드바를 지나야 함 | 본문으로 건너뛰기 버튼 추가(`Layout`; 링크는 WebDriver Enter에 반응하지 않아 버튼), `<main>`에 포커스 이동 |
| 보이는 포커스 | 버튼·사이드바·카드 링크는 있음. 뒤로 가기 링크, `pre`(tabIndex 0), 제목 등은 브라우저 기본에 의존 | `index.css`에 전역 `:focus-visible` 2px 진홍 윤곽선 |
| 터미널 창 버튼 | 신호등 3개는 `button`+`aria-label`, 크게 보기 중 Esc 복귀, 시작 연출은 아무 키로 건너뜀·reduced-motion 생략 | 단위 테스트로 검증 |
| xterm 탈출 | xterm이 Tab을 입력으로 삼켜 Tab으로는 못 나옴. Esc → 목표 제목으로 포커스 이동은 이미 있음 | 유지. 안내 문구(`terminalHelp`) 있음. E2E로 검증 |
| 다이얼로그 | 모달 다이얼로그 없음(초기화·전체 삭제는 인라인 확인 칸, 취소에 `autoFocus`). 포커스 가두기 불필요 | 확인 칸에서 Esc로 취소, 취소 후 처음 누른 버튼으로 포커스 복귀(`Lab`, `Progress`) |
| 실습 3개 끝까지 | 터미널 2개: 입력은 xterm, 힌트·초기화는 버튼. SQLi: 폼·버튼·토글 모두 네이티브 요소 | 막히는 곳 없음 |
| E2E | — | `e2e/specs/5-keyboard.e2e.ts`: 건너뛰기 → 터미널 Esc → Tab으로 초기화 버튼 → Enter → Esc 복귀 |

## 색 대비 (WCAG AA: 글자 4.5:1, UI 3:1)

| 조합 | 대비 | 결과 | 조치 |
|---|---|---|---|
| primary/secondary/muted 글자 × bg·panel·raised | 5.58 이상(muted×raised 5.58, secondary 8.09 이상) | 통과 | 2026-12-09 표면을 밝히며 토큰 재조정 |
| success·warning·danger·info 글자 × bg·panel | 6.2 이상 | 통과 | — |
| 흰 글자 × `--accent-solid` `#c92a2d` (버튼) | 5.45 | 통과 | — |
| 흰 글자 × `--accent` `#e5383b` (버튼 hover) | 4.23(밝아진 표면에서도 동일) | **미달** | hover 배경을 새 토큰 `--accent-solid-hover` `#d6302f`(4.86)로 교체 |
| `--accent` 글자 × panel (Dashboard 링크 hover) | 4.37 | **미달** | `--accent-hover` `#ff4d4f`(panel 4.85)로 교체 |
| `--accent` 포커스 윤곽선 × bg·panel·raised (UI 3:1) | 3.27 이상 | 통과 | — |
| 입력 칸 테두리 `--border` × bg | 1.9 | **미달**(UI 3:1) | `--control-border` `#8a8398`(bg 4.86, panel 4.37, raised 3.82) 사용 |
| `--text-muted` × `--overlay` | 4.73 | 글자로 쓰이지 않음(overlay는 진행률 트랙) | — |

카드 구분선 `--border` `#4a4458`(bg 1.9, panel 1.7)는 장식이라 대비 요구 대상이 아니다(정보는 제목·글자로 전달).

## 스크린리더

| 항목 | 결과 | 조치 |
|---|---|---|
| 아이콘만 있는 버튼 | 없음. 아이콘은 모두 글자와 함께 쓰이거나 `aria-hidden`, 완료 체크는 `aria-label="완료"` | — |
| 진행률 바 | 네이티브 `<progress>`(role progressbar, 값·최댓값)에 `aria-label` | 이미 충족 |
| 힌트 공개 | 힌트 목록 `aria-live="polite"` | 이미 충족 |
| 목표 달성 | 전체 완료 문구만 `role="status"`이고 조건부 생성이라 개별 목표 변화는 알리지 않음 | 항상 존재하는 `sr-only` `role="status"`로 "목표 n/m" 알림 추가(`Lab`) |
| 로그인 결과·로그 | 결과 영역 `role="status"`, 로그 `aria-live` | 이미 충족 |

## 남은 위험

- 실제 스크린리더(VoiceOver) 청취 검증은 하지 못했다. xterm은 `screenReaderMode`로 켜져 있다.
- 라우트 이동 시 포커스 이동·문서 제목 갱신은 하지 않았다(새 기능 범위).
- macOS WebDriver는 일부 키(공백·대문자)가 xterm에 닿지 않아 키보드 E2E는 Tab·Enter·Esc에 한정했다.
