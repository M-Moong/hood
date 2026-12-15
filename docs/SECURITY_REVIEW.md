# SECURITY_REVIEW — MVP 보안·의존성 점검

> 2026-12-09 · 대상: 브랜치 `Moong/security-dependency-audit-fixes`(dev 6878e0b 기준) · 기준: docs/ARCHITECTURE.md §6 위협 모델, docs/ROADMAP.md Phase 3·5·8 완료 조건.
> 결과 표기: ✅ 지킴 · ⚠️ 부분(조치함 또는 잔여 위험 있음) · ❌ 미구현(예정된 Phase)

## 1. 위협 모델 항목별 점검

| 항목 | 근거(파일:줄) | 결과 | 조치 |
|---|---|---|---|
| 프론트 침해: CSP | `src-tauri/tauri.conf.json:17` `default-src 'self'`, `connect-src ipc:`만. 배포 CSP에 `script-src 'unsafe-inline'` 없음(`devCsp`에만) | ⚠️ | `object-src 'none'; base-uri 'self'; form-action 'none'`을 csp·devCsp에 추가(`default-src`가 대체하지 않는 항목). `style-src 'unsafe-inline'`은 React `style` 속성·xterm 때문에 남김(스크립트 실행 불가, 수용) |
| 프론트 침해: 악성 마크다운 | `src/components/Markdown.tsx:4-13` `skipHtml`, rehype-raw 없음, `a`·`img`는 글자로만. `dangerouslySetInnerHTML`·`innerHTML`·`eval`·`fetch` 사용처 없음(`src/` grep) | ✅ | 없음. Rust가 준 글(`exchange.page`·`response`)도 React 텍스트 노드로만 출력(`LoginBrowser.tsx:122,143`) |
| 프론트 침해: capability 최소 | `src-tauri/capabilities/default.json` `permissions: []`, 플러그인(fs·shell·http) 없음. 생성 산출물 `gen/schemas/capabilities.json`도 동일 | ✅ | 없음. 기본 빌드에 불필요한 권한 없음 → 제거할 것 없음 |
| 프론트 침해: Isolation 패턴 | 미사용 | ⚠️ | "검토" 항목. 호출 가능한 command가 모두 앱 내부 시뮬레이션·진행도뿐이고 외부 스크립트가 없어 MVP에서는 도입하지 않음. 원격 콘텐츠·플러그인 도입 시 재검토 |
| 임의 명령 실행 | `src-tauri/src/lib.rs:33-49` 등록된 command 15개 모두 셸·프로세스 미사용. `std::process`·`Command::new`·`std::net`은 엔진·env 소스 검사 테스트가 금지(`core-lab-engine/src/tests.rs:570-`, `core-lab-env/src/tests.rs:182-`) | ✅ | 없음. 테스트 코드 밖에서 `process`·`Command` 사용 0건(grep) |
| IPC 입력 변조: 타입·미정의 필드 | `WebAction` `deny_unknown_fields`(`sqli.rs:49`), `Settings`(`core-progress/src/lib.rs:44`), 콘텐츠 정의(`def.rs`, `core-content/src/lib.rs:41-50`). 나머지 command 인자는 `String`·`bool` 단일 값 | ✅ | 없음 |
| IPC 입력 변조: 길이·범위 | 명령 `core-lab-env/src/lib.rs:207`(`max_line` 1024B, 엔진 `session.rs:100`에서 한 번 더), 웹 입력 `:236-240`, 실습 id `:170`(64B), 세션 id 형식 `:117`, 레슨 id는 번들 목록 조회만(`commands.rs:25-31`, 테스트 `:117-127`) | ⚠️ | 위 검증은 Tauri가 인자를 `String`으로 역직렬화한 뒤에 돈다. 웹뷰가 거대한 문자열을 보내면 한도 전에 메모리를 쓴다(웹뷰는 자체 코드뿐이라 위험 낮음). 후속: 요청 크기 상한은 Tauri 설정에 없어 보류, 보고서 §4에 기록 |
| 경로 탐색 | 호스트 파일 접근 코드 없음. 실습 경로는 VFS 안에서만 `normalize`(`vfs.rs:150-171`, 깊이 한도 포함)로 해석. IPC에 경로 인자 없음(ID만) | ✅ | 퍼징 테스트로 `../` 300회·깊이 500 경로·`~` 반복 입력 확인(§3). 진행도 내보내기 경로는 앱 데이터 폴더 고정(`src-tauri/src/lib.rs:24`)·`create_new`로 덮어쓰기 없음(`core-progress/src/lib.rs:190`). `policy` 크레이트는 아직 비어 있으나 호스트 파일 접근 자체가 없어 현재 위험 없음 |
| 외부 공격 오용·네트워크 deny-by-default | 앱 코드의 네트워크 호출은 업데이트 확인·다운로드 하나뿐(`update.rs`, §7). CSP `connect-src`가 웹뷰 외부 통신 차단 | ⚠️ | `core-policy`는 호스트 접근 코드가 없어 MVP에서 구현하지 않기로 하고 ARCHITECTURE §3에 정리(자리 표시 크레이트). 현재는 "코드가 없음"과 소스 검사 테스트로 지킴. 참고: 기본 의존성 그래프에 `tauri`가 끌어오는 `reqwest`·`hyper`·`tokio`가 있으나(`cargo tree -p hood -i reqwest`) 앱 코드는 호출하지 않음. 외부 접속 0건 E2E는 ROADMAP에 남아 있음 |
| 파괴 동작 | 삭제·권한 변경 명령은 VFS 메모리 값만 바꿈. 앱이 쓰는 호스트 파일은 앱 데이터 폴더의 `hood.db`(손상 시 백업본 포함), `exports/*.json`, `logs/hood.log`·`hood.log.1`뿐 | ✅ | 없음 |
| 리소스 고갈: 한도 | `Limits`(`core-lab-engine/src/lib.rs`): 줄 1024B, 출력 64KiB(`session.rs:120,168`), 파일 합계 1MiB·노드 1000(`vfs.rs:232-243`), 깊이 32, 파이프 8(`session.rs:145`), 기록 200(`:113`). 웹: 칸 100자·로그 50·표 5개/50행(`sqli.rs:17-21`), SQL 토큰 200·결과 50행(`sql.rs:21-23,66`). 세션 1개·유휴 30분(`core-lab-env/src/lib.rs:45-51,145`) | ✅ | 퍼징 테스트 추가(§3). 패닉·무한 루프 없음 |
| 리소스 고갈: 타임아웃·취소 | 요청당 동기 처리, 입력 상한 때문에 한 번 실행이 짧음. 장시간 루프 없음(루프는 모두 입력 길이에 비례) | ✅ | 실행 시간 상한(20초)을 퍼징 테스트에 포함. 별도 취소 토큰은 필요 없음 |
| 세션 격리 | 세션 id는 `s<숫자>`만 허용(`lib.rs:117`), 세션당 별도 `Session`(VFS 복제), 동시 1개, 새 세션 시작 시 이전 세션 종료(`:180-190`), 만료 세션은 `unknown_session`. 단위 테스트 `tests.rs:480` | ✅ | 없음 |
| 로그 민감정보 | 로그는 tracing으로만 남김(앱 버전, 오류 값, 고정 문구). 표준 오류와 `logs/hood.log`에 쓰며(`core-telemetry` `init`, 호출은 `src-tauri/src/lib.rs` `run`), `MaskingWriter`가 홈 경로(`HOME`·`USERPROFILE`)→`~`, 사용자 이름(`USER`·`USERNAME`, 3글자 이상)→`<user>`로 바꾼 뒤 씀. 파일은 1MiB를 넘으면 `hood.log.1`로 회전(둘만 유지). 값이 필요하면 `Redacted`(`[redacted]` 출력). 외부 전송 없음 | ✅ | 테스트 7개: 홈·이름 마스킹, Windows 변수, 낱말 경계, `Redacted`, 회전, 무관한 글 보존, `commands.rs`·`mission_commands.rs`·`lib.rs`의 `println!`류 금지 |
| 앱 종료 시 정리 | 실습 환경은 메모리에만 있어 프로세스 종료와 함께 사라짐(`core-lab-env/src/lib.rs:3-4`). 임시 폴더·소켓·자식 프로세스 없음. SQLite는 연결 drop 시 닫힘(트랜잭션 `reset`은 drop 시 롤백) | ✅ | 정리할 호스트 자원이 없음. 내보낸 JSON은 사용자 자료라 남김(문서화됨) |
| 공급망 | 잠금 파일(`Cargo.lock`·`pnpm-lock.yaml`) 있음. 플러그인 없음 | ⚠️ | §2에 감사 결과. CI 도입은 오너 승인 사항이라 하지 않음 |
| 업데이트·배포 변조 | `tauri-plugin-updater`(`src-tauri/src/update.rs`)가 `https://m-moong.github.io/hood/latest.json`을 읽고, 받은 파일을 `tauri.conf.json`의 minisign 공개키로 확인한 뒤에만 설치. 웹뷰에는 updater 권한 없음(command `check_update`·`install_update`만, 인자 없음). §7 | ⚠️ | 업데이트 파일은 서명 확인. 첫 설치 파일은 유료 서명·공증 없음(§7) |
| 콘텐츠 변조 | `deny_unknown_fields`, 중복·빈 본문 거부, 로드 시 초기 VFS를 실제로 만들어 검증(`core-lab-engine/src/def.rs`, `core-content/src/lib.rs`). 콘텐츠는 빌드 때 바이너리에 포함(`core-content/build.rs`), 실행 중 외부 파일을 읽지 않음. 코드 실행 필드 없음 | ✅ | 없음 |
| 테스트용 WebDriver 서버 유입 | `src-tauri/Cargo.toml` `e2e` feature의 optional 의존성(`tauri-plugin-wdio-webdriver`, `objc2-app-kit`), 권한은 `tauri.e2e.conf.json`에만, `HOOD_E2E_DATA_DIR` 없으면 시작 안 함(`lib.rs`). `scripts/check-no-e2e.sh` | ✅ | 재확인: `cargo tree -p hood -e normal`에 wdio 없음, `pnpm check:no-e2e` 통과(§5). e2e 창 처리를 바꾸며 추가한 `objc2-app-kit`도 같은 feature 아래에만 둠(기본 빌드 컴파일 제외, `Cargo.lock`에는 `hood`의 의존성 한 줄만 추가) |
| 프로세스 단위: `withGlobalTauri` | `tauri.conf.json`에 없음(e2e 설정에만 `true`) | ✅ | 없음 |

## 2. 의존성 감사

### Rust — `cargo audit` 0.23.0 (RustSec DB 1629건, `Cargo.lock` 449 크레이트)

`cargo install`로 전역에 설치하지 않고 임시 폴더(`--root` 스크래치)에 받아 실행했다.

| 크레이트 | 내용 | 판정 |
|---|---|---|
| `chrono 0.4.45` | RUSTSEC-2026-0543, 유지보수 중단 **경고**(취약점 아님), 수정 버전 없음 | 잠금 파일에만 있고(`serde_with`가 선택적으로 참조) 어떤 빌드의 의존성 그래프(`cargo tree -i chrono --all-features --target all`)에도 들어오지 않음. 조치 없음, 업스트림 추적 |

취약점(vulnerability) 0건.

### Node — `pnpm audit` (4건, 모두 moderate, **전부 devDependencies의 간접 의존성**)

| 패키지 | 경로 | 영향 버전 → 수정 버전 | 판정 |
|---|---|---|---|
| `glob` 13.0.7 (GHSA-c6wh-w8c3-cv3g, GHSA-qxr8-q827-836c) | `@wdio/mocha-framework > mocha > glob` | ≤14.0.5 → ≥14.0.6 | **주요 버전 변경 필요(13→14)**. 규칙에 따라 고치지 않음 |
| `minimatch` 10.2.6 (GHSA-c859-jr93-m5j4 등) | `@wdio/* > webdriverio > archiver > readdir-glob > minimatch` | ≤11.0.7 → ≥11.0.8 | **주요 버전 변경 필요(10→11)**. 규칙에 따라 고치지 않음 |

- 패치 버전 안에서 해결 가능한 항목은 없다(최신 `@wdio/*` 10.2.0·`mocha` 12.0.3이 이미 해당 메이저를 고정). `pnpm.overrides`로 강제하면 주요 버전 변경이라 하지 않았다. 업스트림(mocha, readdir-glob)이 올리면 `pnpm update`로 해소된다.
- 위험 평가: 모두 e2e 테스트 러너 도구이고 앱 번들(`vite build` 산출물)에 들어가지 않는다. 취약 함수는 패턴·경로 처리이며 입력은 저장소 안의 고정 경로다. 배포물에는 영향 없음.
- `pnpm outdated`: `lucide-react` 1.88→1.89(마이너, 보안 무관), `typescript` 6→7(주요, 하지 않음). 보안 수정 아님이라 건드리지 않음.

### e2e 전용·프리릴리스 의존성이 기본 빌드에 안 들어가는지

- `tauri-plugin-wdio-webdriver 2.0.0-next.1`(Rust), `@wdio/tauri-service 2.0.0-next.1`(npm)은 프리릴리스다.
- Rust: `cargo tree -p hood -e normal --target all`에서 `wdio`·`axum` 없음. `--features e2e`일 때만 `wdio-webdriver`·`axum`이 들어온다. `pnpm check:no-e2e`(그래프·capability 설정·빌드한 바이너리 `strings`·생성 capability 산출물 검사) 통과.
- npm: `@wdio/*`는 `devDependencies`이며 프런트 소스 어디에서도 import하지 않음(`e2e/`만 사용).
- 주의: `Cargo.lock`은 feature와 무관하게 e2e 의존성까지 모두 담으므로 `cargo audit`는 e2e 쪽 크레이트도 함께 본다(0건).

## 3. 실습 엔진 퍼징성 테스트 (`crates/core-lab-engine/src/fuzz_tests.rs`, 6개)

고정 시드 xorshift라 재현 가능하며, 각 테스트는 20초 안에 끝나야 한다.

| 테스트 | 입력 | 확인 |
|---|---|---|
| `shell_survives_long_lines_and_limits_output` | 1천만 글자 줄, `ls ` 10만 번, 따옴표·역슬래시·`~` 1024B, 큰 파일 `cat` | 패닉 없음, 출력 ≤ 64KiB(+안내 문구) |
| `shell_survives_deep_paths_and_node_floods` | 깊이 500 경로를 모든 경로 명령에, `../` 300회, 폴더를 32단계 넘게 중첩, 파일 1050개 생성 | 깊이 ≤ 32, 노드 ≤ 1000 |
| `shell_pipe_repeats_are_capped` | 파이프 1·8·9·100·500단, `\|\|`·`> >` 같은 잘못된 문법 | 8단계 한도 안내, 패닉 없음 |
| `shell_random_special_chars_never_panic` | 따옴표·`$`·`;`·`\0`·ANSI·RTL·이모지·한글 조합 줄 2만 개 | 패닉 없음, 출력 상한 |
| `web_login_survives_long_and_special_input` | 100만 글자·따옴표 100개·`UNION`·`DROP`·`%s%n`·무작위 조합 3천 건 × 취약/안전 모드 | 패닉 없음, 로그 ≤ 50건 |
| `sql_interpreter_survives_extreme_sql` | 괄호 10만 겹, `OR` 10만 개, 따옴표 10만 개, 제어 문자 | 스택 오버플로·패닉 없음(토큰 상한 거절) |

결과: 6개 모두 통과, 약 0.2초. 발견된 패닉·무한 루프 없음 → 엔진 코드 수정 없음.

참고(실패가 아니라 테스트 작성 중 확인한 동작): 한도(1024B)보다 긴 `cd ../../…` 줄은 안내 문구로 거절된다.

## 4. 남은 위험·미확인

1. 로그 파일(`logs/hood.log`, 1MiB 회전)의 마스킹은 `Masker`가 아는 값(홈 경로·사용자 이름)만 지운다. 다른 민감 값은 기록하지 않는 규칙과 `Redacted`로 막는다. 마스킹은 tracing fmt가 한 이벤트를 한 번에 쓴다는 가정에 기댄다(`shortcut` 주석). 앱 안의 로그 내보내기는 없다(설정에 폴더 경로만 표시). `core-policy`는 MVP에서 구현하지 않는다.
2. Tauri가 IPC 인자를 역직렬화한 뒤에야 길이 검증이 돈다. 설정으로 요청 크기를 제한하는 방법을 찾지 못해 보류.
3. `style-src 'unsafe-inline'`(xterm·React 인라인 스타일). 스크립트는 `'self'`만 허용이라 XSS 위험은 아님. xterm이 내부 `<style>`을 만들어 완전히 없애기 어렵다.
4. xterm은 실습 출력의 ANSI 제어 문자를 해석한다. 사용자가 입력한 값이 그대로 돌아오는 것이므로 사용자 본인에게만 영향(웹뷰 밖 효과 없음).
5. `hood.db`·`exports/`·`logs/`의 파일 권한은 OS 기본값(umask)을 따른다. 진행도 데이터와 마스킹한 로그뿐이다.
6. 업데이트·배포의 남은 위험은 §7. 외부 접속 0건 E2E 검증(ROADMAP Phase 6)은 아직 없다.
7. 확인하지 못한 것: Windows·Linux 동작(macOS만 검증), `docs/SECURITY.md`(이 브랜치에 파일이 없어 대조하지 못함), 웹뷰 자체(WebKit) 취약점.

## 5. 이번에 바꾼 것

- `src-tauri/tauri.conf.json`: CSP·devCsp에 `object-src 'none'; base-uri 'self'; form-action 'none'` 추가(권한 축소만, 새 권한 없음).
- `crates/core-lab-engine/src/fuzz_tests.rs` 추가(테스트 전용), `sqli_tests.rs`의 `lab()` 가시성만 `pub(crate)`.
- `docs/adr/0003-…`: 상태 "승인됨(2026-12-09, 오너 승인)".
- e2e 창 방해 제거(§6).
- 로그 민감정보: `core-telemetry`에 tracing 구독자·`MaskingWriter`·`Redacted` 구현(의존성 `tracing-subscriber` 추가, `cargo audit` 재실행 결과 변동 없음), 앱의 `eprintln!` 4곳을 `tracing::error!`로 교체. `core-policy`는 MVP 미구현으로 ARCHITECTURE에 정리.
- `docs/SECURITY.md` 작성(이 문서와 같은 내용을 원칙 중심으로 요약).

## 6. e2e 창 처리 변경 (오너 작업 방해 제거)

- 문제: e2e 빌드가 창을 always-on-top + `set_focus`로 올려 spec마다 화면을 가로챘다.
- 변경: 창은 `tauri.e2e.conf.json`에서 `visible: false`로 만들고, `setup`(e2e·macOS 전용)에서 Dock 숨김(Accessory), 완전 투명(alpha 0)·클릭 통과·모든 창 위 레벨로 바꾼 뒤 `show()`한다(`src-tauri/src/native.rs`, 참고: 다른 저장소의 같은 방식). 렌더링은 계속되어 `visibilityState`는 visible, xterm이 갱신된다. 포커스를 가져가지 않는다.
- `objc2-app-kit`(`default-features = false`)은 `e2e` feature의 optional macOS 의존성이다. 기본·배포 빌드에는 컴파일되지 않고 코드도 `cfg(all(feature = "e2e", target_os = "macos"))`다.
- `e2e/wdio.conf.ts`: spec 3번 이후를 한 앱 세션으로 묶어 앱 실행이 줄었다.
- 검증: `pnpm e2e` 3회 연속 통과, 실행 중 최전면 앱이 Hood로 바뀐 적 없음(1초 간격 표본).

## 7. 업데이트·배포 (2026-12-15 추가)

§1~§6은 2026-12-09 점검 기록이다. 그 뒤 자동 업데이트와 공개 배포가 들어와 아래를 더한다.

- 흐름: 설치된 앱이 시작할 때와 6시간마다 Pages의 `latest.json`을 읽는다(v0.1.0은 Release의 `latest.json`. 그래서 CI가 계속 첨부). 사용자가 누르면 내려받아 공개키로 서명을 확인하고 설치한 뒤 다시 시작한다. 보내는 사용자 데이터는 없고, GitHub에 IP 주소가 전달된다(README에 고지).
- E2E 빌드는 업데이트 확인을 끈다. 따라서 실제 다운로드·설치는 자동 시험이 없다. CI의 `verify` job은 `latest.json`의 버전과 파일 존재만 본다.
- 서명 개인키: GitHub Secrets와 저장소 밖 파일에만 둔다. 유출되면 위조 업데이트가 가능하고, 잃으면 설치된 앱에 업데이트를 보낼 수 없다(백업 필요).
- 배포 권한: `main`에 push하면 곧 전 사용자 업데이트가 된다. `main`·`dev`는 강제 push·삭제만 막고, PR·승인 필수는 걸지 않는다(오너 결정: 봇이 직접 push). 저장소 쓰기 권한이나 봇 토큰이 탈취되면 막을 장치가 없다(수용).
- macOS 설치 파일은 ad-hoc 서명(CI가 `codesign --verify --deep --strict`로 확인), 공증 없음. Windows는 서명 없음. 두 OS 모두 처음 실행 때 경고가 뜨고 여는 방법은 [install.md](install.md). 첫 설치 파일의 무결성은 GitHub Releases(HTTPS)에 의존한다.
