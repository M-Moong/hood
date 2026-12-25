# ARCHITECTURE — 구조 초안 (Phase 0~1)

> 2026-12-09 · 근거: docs/BRIEF.md, docs/TECH_STACK.md · 구현 전 설계. 구현 시 변경은 ADR로 기록.

## 1. 원칙

UI와 Rust 코어 분리 · 실습 엔진 독립 테스트 · 콘텐츠와 코드 분리 · 실습 모듈 추가/제거 가능(플러그인 아님) · 민감 동작은 Rust에서 검증 · 외부 통신은 명시적 경계에서만.

## 2. 구조

```
┌────────────── Tauri 앱 (단일 프로세스 트리) ──────────────┐
│  Frontend (React/TS, 웹뷰)                                 │
│   - 화면, 상태(Zustand), 서버성 데이터(TanStack Query)       │
│   - 권한 없음: invoke 가능한 command만 호출                  │
│        │  IPC (Tauri command / event·channel)              │
│  ┌─────▼─────────────────────────────────────────┐        │
│  │ app (tauri 셸): command 핸들러 = 얇은 어댑터     │        │
│  │  입력 검증(스키마) → core 서비스 호출 → DTO 반환  │        │
│  └─────┬─────────────────────────────────────────┘        │
│        │ (Rust 크레이트 경계, Tauri 비의존)                  │
│  core  ├─ lab_engine   실습 규칙·채점·Linux 시뮬레이터(VFS+셸) │
│        ├─ lab_env      환경 생명주기·격리·리소스 한도       │
│        ├─ content      콘텐츠 로드·검증(파일→모델)          │
│        ├─ progress     진행도 저장(rusqlite)               │
│        ├─ policy       (예약·미사용) 경로·네트워크 정책  │
│        └─ telemetry    tracing 설정·로그 민감정보 마스킹   │
└────────────────────────────────────────────────────────────┘
 콘텐츠 파일(레슨/시나리오: Markdown + YAML 메타데이터) — 저장소 `content/` (코드와 분리, UI 문자열은 i18n 리소스로 분리)
```

Cargo 워크스페이스 제안: `crates/core-*`(Tauri 비의존) + `src-tauri`(어댑터). `lab_engine`은 `cargo test`만으로 검증.

## 3. 모듈 경계 규칙

- 프론트 → 코어: Tauri command만. 파일시스템·셸·네트워크 플러그인은 프론트에 부여하지 않음.
- `src-tauri`는 검증·변환만, 로직은 core 크레이트. core는 `tauri` 의존 금지.
- `policy`(경로 정규화·허용 루트 검사·네트워크 deny-by-default)는 **MVP에서 구현하지 않는다**. 호스트 파일·네트워크에 접근하는 코드가 아예 없어 통과시킬 대상이 없다(실습은 VFS·메모리 시뮬레이터만 사용). 크레이트는 자리만 남겨 두고, 호스트 파일 접근이나 외부 통신을 도입할 때 ADR·오너 승인과 함께 채운다. 그때까지는 엔진·env의 소스 검사 테스트와 `pnpm check:no-e2e`가 지킨다.
- 실습 모듈 = `lab_engine`의 trait 구현 + 콘텐츠 매니페스트. 등록/제거는 컴파일 타임 레지스트리 또는 콘텐츠 디렉터리 스캔(동적 코드 로딩 없음).
- 에러: 공개 경계는 `thiserror` 타입 → IPC 오류 코드. `anyhow`는 앱 최상단만.

## 4. 데이터 흐름

1. **둘러보기**: UI → `get_missions` → 트랙·미션(개념 카드 포함)·완료 기록·첫 실행 여부. 설정은 `get_settings`/`set_settings`, 데이터는 `export_progress`/`import_progress`/`reset_all`, 소개 표시는 `mark_intro_seen`.
2. **미션 시작**: UI → `start_mission(mission_id)`(번들 id만) → lab_env가 깨끗한 환경 생성 → 세션 ID 반환.
3. **상호작용**: UI(xterm) → `mission_input(session, line)` → lab_engine 시뮬레이터가 해석(실제 명령 실행 없음). 응답에 목표 달성, 흔한 실수 대사, 완료 결과가 담긴다. `mission_hint`는 아직 못 끝낸 첫 목표의 다음 단계를 준다.
4. **채점**: 엔진이 상태 검사 → 완료하면 `mission_commands`가 progress에 기록(힌트를 하나라도 열었으면 `assisted`).
5. **종료/초기화**: `reset_mission`/`stop_mission` → 환경 폐기.

## 5. 실습 환경 생명주기

`Created → Provisioning → Ready → Running → (Resetting → Ready) | Stopping → Destroyed`, 실패 시 `Failed → Destroyed`.

- 환경 상태는 인메모리 + 앱 전용 임시 디렉터리(앱 데이터 하위, 세션별). 시작 시 이전 잔여 폴더 스캔·삭제.
- 리소스 한도: 세션 수명 타임아웃, 출력 크기·입력 길이 상한, 동시 세션 수 1(MVP), 취소 토큰(Tokio).
- 초기화는 스냅샷 복원이 아니라 **재생성**(단순, 상태 오염 방지).
- 격리 방식(확정, ADR 0002): 앱 안의 Linux 시뮬레이션. Rust 가상 파일시스템(VFS)과 실습에 필요한 셸 명령만 구현. 실제 프로세스·소켓·호스트 파일 접근 없음. 컨테이너·VM은 보류(나중 검토, 도입 시 별도 ADR+오너 승인).
- Mock HTTP(웹 기초, SQL 인젝션 실습)도 인메모리 시뮬레이터로 처리: 실제 포트 바인딩 없음.

## 6. 위협 모델 초안

**자산**: 사용자의 실제 파일/계정, 외부 시스템(오용 방지), 진행도 데이터, 앱 무결성.
**신뢰 경계**: ①웹뷰 ↔ Rust(IPC) ②Rust ↔ OS(파일·네트워크) ③콘텐츠 파일 ↔ 코어(콘텐츠도 비신뢰 입력) ④앱 ↔ 외부 네트워크.

| 위협 | 예 | 완화 |
|---|---|---|
| 프론트 침해(XSS, 악성 마크다운) | 레슨 본문 스크립트 | 엄격 CSP, 마크다운 sanitize, capability 최소(프론트에 fs/shell 없음), Isolation 패턴 검토 |
| 임의 명령 실행 | command에 셸 인자 전달 | 셸·프로세스 실행 command 미제공, 실습 입력은 시뮬레이터만 해석 |
| IPC 입력 변조 | 과대 입력, 타입 위반 | Serde `deny_unknown_fields`, 길이/범위 검증, ID 기반 참조 |
| 경로 탐색 | `../` 로 외부 파일 | policy에서 정규화·허용 루트 검사, 심볼릭 링크 해석 후 재검사, MVP는 호스트 파일 접근 자체가 없음(VFS만 접근). 후속 도입 시 OS 다이얼로그+명시 승인 |
| 외부 공격 오용 | 임의 IP/도메인 입력 | 입력 기능 자체 없음, 코어 네트워크 deny-by-default, 외부 통신 코드는 단일 모듈(초기엔 비어 있음) |
| 파괴 동작 | 삭제/포맷 실습 | 모두 시뮬레이션, 실제 파일 연산은 임시 디렉터리 내로 한정 |
| 리소스 고갈 | 무한 출력/루프 | 타임아웃, 출력 상한, 세션 수 제한 |
| 로그 민감정보 | 경로·사용자명 로그 | `core-telemetry`: 모든 로그는 tracing으로만 남기고(소스 검사 테스트가 `println!`류 금지), 출력 직전 `Masker`가 홈 경로를 `~`, 사용자 이름을 `<user>`로 바꾼다. 실습 입력 원문은 기록하지 않으며 값이 필요하면 `Redacted`로 감싼다. 마스킹·`Redacted` 테스트 있음 |
| 공급망 | 의존성 취약 | 잠금 파일, `cargo audit`/`npm audit` CI(도입은 오너 승인), 최소 플러그인 |
| 업데이트/배포 변조 | 위조 업데이트 | 서명된 업데이트만(후속 결정) |
| 콘텐츠 변조 | 악성 시나리오 | 콘텐츠 스키마 검증, 코드 실행 필드 금지 |
| 테스트용 WebDriver 서버 유입 | E2E 플러그인이 배포 앱에 들어가 로컬 포트로 화면 조작·스크립트 실행 허용 | `tauri-plugin-wdio-webdriver`는 Cargo feature `e2e`의 optional 의존성, 권한은 `tauri.e2e.conf.json`에만. 기본 빌드에서 의존성 그래프·capability·바이너리에 `wdio`가 없는지 `pnpm check:no-e2e`로 검사. e2e 빌드도 `HOOD_E2E_DATA_DIR` 없이는 시작하지 않고 `TAURI_WEBDRIVER_PORT`가 있을 때만 서버를 연다 |

잔여 위험/미정: 웹뷰 취약점(OS 의존), 시뮬레이터가 실제 Linux와 달라 학습 오해를 줄 위험(콘텐츠 검수로 완화), 업데이트·서명 채널(Phase 9에서 결정).

## 7. 관측성

`core-telemetry`가 `tracing` 구독자를 설정한다. 표준 오류와 앱 데이터 폴더의 `logs/hood.log`(1MiB에서 `hood.log.1`로 회전)에 쓰며 모든 출력은 `MaskingWriter`를 거친다(홈 경로·사용자 이름 마스킹). 오류 값과 오류 코드만 기록하고 실습 입력·레슨 본문은 기록하지 않는다. 설정 화면은 로그 폴더 경로만 보여 준다(여는 기능은 권한이 늘어 두지 않는다). 세션별 span, 사용자 내보내기는 Phase 7에서 구현(내보내기도 같은 마스킹). 텔레메트리 없음(확정).

## 8. 진행 데이터

SQLite 로컬 저장(앱 데이터 폴더, `PRAGMA user_version` 마이그레이션). 내보내기는 앱 데이터 폴더의 `exports/`에 쓰므로 추가 Tauri 권한이 없다. JSON 내보내기·가져오기(파일 내용만 IPC로 전달, 확인 후 덮어쓰기)와 전체 초기화(2단계 확인) 제공, 자동 백업 없음. 손상된 DB는 `hood.db.broken-<시각>`으로 옮기고 새로 시작하며, 더 새 스키마나 열 수 없는 DB는 건드리지 않고 안내 화면을 띄운다. 사용자 기록을 DROP·DELETE하는 마이그레이션은 금지. 초기화는 데이터 삭제이므로 UI에서 명시 확인 필수.

## 9. 실습 엔진 구현 현황 (ADR 0002)

- `core-lab-engine`: `Session`(메모리 VFS, 사용자·그룹·권한 rwx, 현재 폴더, 명령 기록, 목표 상태). 셸은 따옴표·`|`·`>`·`>>`·`~`만 지원하고 `;` `&&` `$` `*` `<` 등은 안내 문구로 거절한다. grep은 정규식 없이 글자 검색. `sudo`·네트워크 명령 없음(`curl`은 미션에 `http:` 응답표가 있을 때만 있고, 그 표에서 응답을 고르거나 그 표의 메모리 DB에 묻는다. `sqlite3`는 미션에 `sqlite:`가 있을 때만 있고 메모리 표에만 묻는다). 호스트 프로세스·파일·네트워크 접근 코드가 없고, 소스 검사 테스트가 이를 지킨다.
- 한도(`Limits`): 명령 1024바이트, 출력 64KiB, 파일 내용 합계 1MiB, 노드 1000개, 경로 깊이 32, 이름 255바이트, 파이프 8단계, 기록 200개. 넘으면 오류 안내만 하고 상태는 유지한다.
- `core-lab-env`: 세션 id(`s<숫자>`) 검증, 동시 세션 1개(새로 시작하면 오래된 세션 종료), 30분 유휴 만료, 초기화 = 정의로 새 `Session` 생성. 상태는 `Ready`/`Running`이고 종료는 세션 제거다(정리할 호스트 자원이 없으므로 `Provisioning`·`Failed`·고아 정리는 두지 않았다).
- IPC: `get_missions`, `mark_intro_seen`, `start_mission`, `mission_input`, `mission_complete`, `mission_hint`, `reset_mission`, `stop_mission`. 요청·응답 방식이며 event/channel 스트림은 쓰지 않는다(출력이 작아 불필요). 완료는 Rust가 판정해 SQLite(`mission_completions`)에 기록한다.
- 미션 정의(`content/missions/`)는 `core-content`의 `Mission`이고 환경·목표만 `LabDef`로 바꿔 `core-lab-env`에서 돌린다(ADR 0004).
- 목표는 한 번 달성하면 유지된다. 확인 종류: `cwd`, `dir_exists`, `file_exists`, `missing`, `mode`, `file_text`, `versions`, `ran`, `all`.
- 웹 실습(ADR 0003, SQL 인젝션 트랙에서 다시 쓸 예정이며 지금은 IPC·화면이 없다): 정의에 `web`이 있으면 `LabSession::Web`(`sqli.rs`)이 돈다. 메모리 표 + 최소 SQL 해석기(`sql.rs`: SELECT/WHERE/AND/OR/리터럴/`--`/`?`)가 취약 모드(문자열 이어 붙임)와 안전 모드(값 바인딩)를 같은 방식으로 실행하고, 범위 밖 SQL은 한국어 안내로 거절한다. 목표는 `event` 확인(`login_failed`, `log_viewed`, `admin_injected`, `safe_blocked`)만 쓴다. 한도: 입력 칸 100자, SQL 토큰 200개, 결과 50행, 로그 50건. 실제 SQL 엔진·소켓·HTTP 서버 없음(소스 검사 테스트가 지킨다).
- 알려진 차이: `ls`는 한 줄에 하나씩 출력하고 `total` 줄·실제 수정 시각이 없다. 이 차이는 콘텐츠 검수에서 확인한다.
