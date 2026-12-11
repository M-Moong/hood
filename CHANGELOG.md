# Changelog

## [Unreleased]

### Changed
- 사이드바의 "진행"과 "미션"을 "미션" 하나로 합쳤다. 미션 화면은 챕터 지도(카드/경로 보기)이고 예전 미션 목록은 없앴다. 플레이 중 상단 경로의 "미션"을 누르면 지도로 간다.
- 화면 확대·축소는 단축키로만 한다: Cmd/Ctrl `+`/`−`로 10%씩 50~200%, `0`은 100%. 바꿀 때 배율이 잠깐 뜬다. 설정의 '화면 크기' 선택은 없앴고 저장해 둔 크기는 같은 배율로 이어진다.

### Added
- 실습 터미널이 초보자가 자주 치는 옵션을 받는다: `grep -c -r -w -o -l -h -F`, `ls -h -R -r -d`, `cat -n`, `echo -e`, `cd -`, `mkdir -v`, `touch -c`, `cp`/`mv -i -n -f -v`, `rm -i -d -v`, `chmod -R -v`, `head`/`tail -c`, `tail -n +N`, `wc -m`. pipes 스테이지는 `grep -c`로 센 답도 인정하고 HoodMan이 한마디 한다. 그 밖의 옵션은 "아직 지원하지 않는 옵션"이라고 알려 준다.
- 스테이지를 깨고 진행 화면에 오면 그 줄에 상태 도장이 한 번 찍히고 다음 스테이지 자물쇠가 풀린다. 마지막 스테이지면 이어서 보스 문이 열리고, 열린 모습으로 겹쳐 넘어간다.
- 격파한 보스 블록은 흐려지고 초록 고무 도장 CLEAR가 처음 볼 때 한 번 찍힌다. 격파 화면은 목표 7개를 모두 체크하고 "진행도로" 버튼을 둔다. GAME OVER 제목의 포커스 윤곽선을 숨겼다.
- 보스 "확인"은 바로 채점하지 않고 확인 창("채점"/"계속하기", Esc는 취소)에서 한 번 더 묻는다.
- 터미널 STAGE 07 "결과 이어 붙이기"(파이프·리다이렉션)와 보스 HOODINAL(목표 7개, 약 15분). 힌트 없이 "확인"으로 채점하고, 미달이면 실패 멘트(공통 50 + 전용 5, 다 쓸 때까지 안 겹침) 뒤 새 환경, 증거·사이트 파일을 잃으면 게임오버. 예전 확인 미션과 트랙 건너뛰기는 없앴고, 보스는 STAGE를 모두 깨야 열린다(예전 확인 미션 기록은 새 보스에 반영되지 않는다).
- 미션 시작 연출(접속 줄, HOOD 로고, 관문 제목; 아무 키로 건너뜀), 이어하기 때 터미널 내역·명령 기록·시뮬레이션 상태·연 힌트 복원(앱을 껐다 켜도 유지). 터미널 첫 줄 안내와 Esc 탈출은 없애고 Tab·Shift+Tab으로 나간다.
- `pnpm check`(포맷·린트·타입·clippy·테스트 한 번에), `pnpm release <x.y.z>`, GitHub Actions 릴리스(`main`에서 macOS aarch64·Windows x64 설치 파일, 서명 없음).
- Rust·pnpm·Node 버전 고정, release 빌드 `lto`·`strip`·`codegen-units=1`.
- 서명 없는 macOS .dmg 빌드 절차(DEVELOPMENT.md), `pnpm check:no-e2e`가 release 산출물(`target/release/hood`, 번들 .app)도 검사.
- `pnpm-workspace.yaml` `allowBuilds`: esbuild만 허용, edgedriver·geckodriver 거부. pnpm 12에서 `pnpm install`이 `ERR_PNPM_IGNORED_BUILDS`로 실패하던 문제 해결.
- E2E 테스트(`pnpm e2e`): WebdriverIO + `@wdio/tauri-service` 내장 드라이버로 실제 앱 창을 조작(5개 화면 이동, 앱 이름·버전, 레슨 완료, 재실행 후 진행률 유지, 전체 초기화). 임시 데이터 폴더 사용.
- E2E Practice Lab 시나리오(두 실습 풀이, 초기화 후 복구, Progress 완료 표시)와 실패 시 스크린샷 저장.
- `pnpm check:no-e2e`: 기본 빌드에 WebDriver 플러그인·권한이 없는지 검사.
- Tauri 2 + React + TypeScript + Vite 프로젝트 골격(pnpm, Tailwind, shadcn/ui, Zustand, TanStack Query, React Router).
- Cargo 워크스페이스와 `core-*` 크레이트 뼈대, `app_info` IPC command.
- 다크 테마 앱 셸(Dashboard, Learning Center, Practice Lab, Progress, Settings 빈 화면).
- HoodMan 앱 아이콘.
- 콘텐츠 로더(`content/` 마크다운 + YAML 메타데이터, 앱에 번들, 잘못된 파일은 파일 이름과 함께 거부).
- SQLite 저장(학습 완료·최근 학습·설정, 스키마 마이그레이션), JSON 내보내기, 전체 초기화(2단계 확인).
- Learning Center(과정 목록·본문·이전/다음·완료), Dashboard(진행률·최근 학습·다음 추천), Progress, Settings(글꼴 크기).
- "Linux 터미널 기초(파일·권한)" 과정 초안(레슨 5개, 오너 검수 전).
- 실습 엔진(`core-lab-engine`): 세션별 메모리 가상 파일시스템(사용자·그룹·권한), 셸 파서(파이프, `>`, `>>`, 따옴표), 명령 20개(pwd, ls, cd, cat, echo, mkdir, touch, mv, cp, rm, chmod, grep, head, tail, wc, whoami, id, clear, help, history). 모르는 명령은 한국어 안내. 명령 길이·출력·파일시스템 크기·파이프 단계 한도.
- 실습 환경(`core-lab-env`): 세션 생성·입력·힌트·초기화(재생성)·종료, 세션 간 격리, 유휴 만료, 동시 세션 수 제한.
- 실습 정의 `content/labs/*.yaml`(초기 파일시스템, 목표 확인, 단계별 힌트)와 실습 2개: 터미널 기초(파일·권한), 로그 읽기(`auth.log`에서 무차별 대입 흔적, 오너 검수 전).
- Practice Lab 화면: 실습 목록, xterm.js 가상 터미널, 목표 체크리스트, 힌트 단계 공개, 초기화(확인 후), 완료 시 SQLite에 기록(내보내기·전체 초기화에 포함).
- 세 번째 실습 "Mock 로그인 SQL 인젝션"(`mock-login-sqli`): 가짜 로그인 서버·메모리 DB·최소 SQL 해석기(`core-lab-engine`)를 Rust로 직접 구현(실제 SQL 엔진·웹 서버 없음). 정상 로그인 실패 확인 → 서버 쿼리 로그 읽기 → 인젝션으로 admin 로그인 → 안전한 코드(파라미터 바인딩)에서 같은 입력이 막히는 것 확인. 범위 밖 SQL은 한국어 안내로 거절, 입력·결과·로그 크기 제한. `lab_web` IPC, 가짜 브라우저 화면(주소창 표시만, 로그인 폼, 요청/응답, 서버 쿼리 로그, 취약/안전 코드 토글), E2E 시나리오. 결정은 ADR 0003.

### Changed
- HoodMan 아이콘에서 화살촉 꼬리를 뺐다(앱 아이콘·사이드바·미션 칸·파비콘).
- **Learning Center와 Practice Lab을 "미션" 하나로 합침**(ADR 0004). 메뉴는 홈·미션·개념 도감·진행도·설정. 터미널 트랙(확인 미션 1 + 미션 6)과 HoodMan 진행(브리핑, 3단계 힌트, 실수 반응, 해설, 개념 카드). 터미널은 장식 틀 없이 화면을 채움.
- 진행 기록 스키마를 새로 만듦: **예전 레슨·실습 완료와 최근 학습 기록은 업데이트하면 삭제**된다(설정은 유지).
- 앱 버전은 루트 `Cargo.toml` 한 곳에서만 관리(`package.json`·`tauri.conf.json`에서 제거). `pnpm lint`는 `pnpm check`로 대체.
- Progress 완료 이력에 실습(이름·완료 시각)을 레슨과 함께 표시하고, Dashboard 전체 진행률에 실습을 포함. `list_labs`가 `completedAt`을 돌려줌.
- 쓰지 않게 된 빈 화면 컴포넌트(`EmptyPage`)와 문구 제거.
- WebDriver 플러그인은 Cargo feature `e2e`와 `tauri.e2e.conf.json`으로 테스트 빌드에만 포함. 기본·배포 빌드에는 없다.

### Removed
- Learning Center·Practice Lab·Dashboard 화면과 전용 IPC, 터미널 창 장식·시작 연출. 로그 읽기·웹 기초·SQL 인젝션 내용은 다음 단계 전까지 앱에서 볼 수 없다.
- 밝은 테마와 Settings의 테마 항목(오너 결정: MVP 제외, 다크 전용). 저장된 `theme` 값은 무시한다.
