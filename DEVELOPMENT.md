# DEVELOPMENT

## 요구 사항

Node.js(`.node-version`), pnpm(`package.json`의 `packageManager`), rustup(버전은 `rust-toolchain.toml`), macOS는 Xcode Command Line Tools.

## 설치·실행

```sh
pnpm install        # pnpm 12: 빌드 스크립트 허용 목록은 pnpm-workspace.yaml(allowBuilds)
pnpm tauri dev      # 데스크톱 앱 (Vite dev 서버 포함)
pnpm dev            # 웹뷰만 (Tauri IPC 없음, Dashboard는 오류 표시)
```

## 검사

```sh
pnpm check          # prettier → eslint → tsc → cargo fmt → clippy → vitest → cargo test. release CI도 같은 명령
pnpm e2e            # 화면을 바꿨으면 추가로
```

`pnpm-workspace.yaml`의 `allowBuilds`는 esbuild만 빌드 스크립트를 허용한다. `edgedriver`·`geckodriver`(브라우저 드라이버 다운로드)는 Tauri 내장 WebDriver를 쓰므로 거부한다. 새 의존성의 빌드 스크립트가 `ERR_PNPM_IGNORED_BUILDS`로 막히면 필요 여부를 확인한 뒤 이 목록에 추가한다.

## 배포용 빌드 (서명 없는 macOS .dmg)

```sh
CI=true pnpm tauri build   # 서명·공증 없음
pnpm check:no-e2e          # release 산출물에도 wdio가 없는지 확인
```

- 산출물: `target/release/bundle/dmg/Hood_<버전>_aarch64.dmg`, `target/release/bundle/macos/Hood.app` (`target/`은 git 제외). 이름·identifier는 `src-tauri/tauri.conf.json`(`Hood`, `app.hood.desktop`), 버전은 루트 `Cargo.toml`.
- `CI=true`는 .dmg 꾸밈(Finder AppleScript)을 건너뛴다. 없으면 환경에 따라 `bundle_dmg.sh`가 Finder 오류나 "리소스 사용 중"으로 실패한다. 실패 후 남은 마운트는 `hdiutil detach /dev/diskN -force`로 내린다.
- 서명하지 않은 앱은 처음 한 번 Gatekeeper 경고가 뜬다. .dmg를 열어 Hood를 Applications로 옮긴 뒤 다음 중 하나로 연다.
  - Finder에서 Hood.app 우클릭 > 열기 > 열기.
  - 또는 한 번 실행해 막힌 뒤 시스템 설정 > 개인정보 보호 및 보안 > 아래쪽 "그래도 열기".
- 임시 데이터로 시험하려면 `HOME=$(mktemp -d) Hood.app/Contents/MacOS/hood`. 데이터는 `$HOME/Library/Application Support/app.hood.desktop/hood.db`.

## 버전·릴리스

- 버전은 루트 `Cargo.toml`의 `[workspace.package].version` 한 곳에만 둔다. `package.json`·`tauri.conf.json`에는 적지 않는다.
- `CHANGELOG.md`는 한국어로 직접 쓰고, 바꾼 내용은 `[Unreleased]`에 적는다.
- 릴리스 절차:
  1. `dev`에서 `pnpm release <x.y.z>`. 버전 수정, `[Unreleased]`를 `## [x.y.z] — 날짜`로 변경, `Cargo.lock` 갱신, `chore: release vX.Y.Z` 커밋. 태그·push는 하지 않는다. 작업 트리가 깨끗해야 한다.
  2. `dev`를 `main`에 합쳐 push한다.
  3. CI(`.github/workflows/release.yml`)가 감사·검사·빌드를 모두 통과하면 태그 `vX.Y.Z`와 GitHub Release(macOS aarch64 .dmg, Windows x64 설치 파일)를 만든다. 서명하지 않는다.
- Actions에서 수동 실행하면 빌드만 하고 설치 파일을 run에 첨부한다.
- `pnpm audit`가 막으면 예외 여부는 오너가 정한다.

## 커밋

Conventional Commits(`feat` `fix` `docs` `chore` `ci` `refactor` `test` `style`) + 한국어 설명. `design`·`merge` 머리말은 쓰지 않는다.

## E2E (실제 앱 창 자동 조작, macOS)

```sh
pnpm e2e            # e2e 빌드(target/e2e) → WebdriverIO가 앱을 띄워 화면 조작
pnpm check:no-e2e   # 기본 빌드에 WebDriver 플러그인·권한이 없는지 확인
```

- 구성: WebdriverIO + `@wdio/tauri-service`(`driverProvider: 'embedded'`) + 앱 안의 `tauri-plugin-wdio-webdriver`. macOS는 외부 드라이버 없이 이 방식만 지원한다. 별도 설치·macOS 개인정보 권한 변경은 필요 없다.
- **테스트 빌드에만 들어간다**: 플러그인은 Cargo feature `e2e`(`src-tauri/Cargo.toml`, optional 의존성)에서만 컴파일되고, 권한 `wdio-webdriver:default`와 `withGlobalTauri`는 `src-tauri/tauri.e2e.conf.json`(e2e 전용 설정)에만 있다. 기본·배포 빌드(`pnpm tauri build`)에는 플러그인도 권한도 없다. 이유는 docs/ARCHITECTURE.md §6.
- 데이터: e2e 빌드는 `HOOD_E2E_DATA_DIR`(wdio.conf.ts가 실행마다 만드는 임시 폴더)에만 쓰고, 없으면 시작하지 않는다. 사용자 앱 데이터 폴더를 건드리지 않는다.
- 시나리오는 `e2e/specs/`: 1번 spec이 화면 이동·레슨 완료 후 앱 프로세스를 끄고, 서비스가 같은 데이터 폴더로 다시 띄운 뒤 2번 spec이 진행률 유지와 전체 초기화를 확인한다. spec 파일 순서에 의존한다.
- Practice Lab spec(`3-practice-lab.e2e.ts`): 두 실습을 xterm에 명령을 입력해 끝까지 풀고, 초기화 후 파일시스템 복구와 Progress 완료 표시를 확인한다. 실패한 테스트는 `e2e/screenshots/`에 스크린샷을 남긴다(git 제외).
- macOS 웹뷰 한계 두 가지: WebDriver 키 입력은 공백·대문자가 xterm에 닿지 않아 글자는 붙여넣기 이벤트로 넣고 Enter만 키로 보낸다. 창이 다른 앱에 가려지면 `visibilityState`가 hidden이 되어 xterm이 갱신되지 않으므로, e2e 빌드는 창을 보이게 두되 완전 투명·클릭 통과로 모든 창 위에 올리고(`src-tauri/src/native.rs`, objc2-app-kit은 `e2e` feature 전용 의존성) Dock에도 뜨지 않게 한다(Accessory). 포커스를 가져가지 않아 테스트 중에도 다른 작업을 할 수 있다. 3번 이후 spec은 `e2e/wdio.conf.ts`에서 한 앱 세션으로 묶어 실행한다.
- `tauri-plugin-wdio`(IPC 모킹·백엔드 접근)는 쓰지 않는다. 서비스가 명령마다 이 플러그인에 창 상태를 묻고 없으면 5초씩 기다리므로, `e2e/helpers.ts`가 `window.__wdio_original_core__`를 채워 대기를 없앤다. 다중 창이나 IPC 모킹이 필요하면 같은 `e2e` feature·e2e 설정 아래에 도입한다.
- 버전: Rust `tauri-plugin-wdio-webdriver`와 npm `@wdio/tauri-service`는 `2.0.0-next.1`(프리릴리스)로 맞춘다. 안정판 1.5.1의 Rust 플러그인은 Linux gtk 0.18을 요구해 `tauri`를 2.11.6으로 내려야 한다(`links = "gtk-3"` 충돌). 안정판 2.x가 나오면 올린다.

## 콘텐츠

- `content/<course-id>/course.yaml`: `title`, `description`, `order`.
- `content/<course-id>/*.md`: `---` front matter에 `id`(전체에서 유일, 진행도 키이므로 바꾸지 않는다), `title`, `order`, `minutes`.
- 정의하지 않은 키, 중복 id·order, 빈 본문은 거부한다. `cargo test -p core-content`로 확인.
- 빌드 때 바이너리에 번들한다(`crates/core-content/build.rs`). 원시 HTML은 렌더링하지 않고 링크·이미지는 글자로만 보인다.

## 실습 정의

- `content/labs/<id>.yaml` (파일 이름 = `id`). 정의하지 않은 키는 거부한다. 필드: `id`, `title`, `summary`, `order`, `minutes`, `intro`(마크다운), `user`, `cwd`, `groups`, `users`, `files`, `goals`, `hints`.
- `files`: `path`(절대 경로), `dir`, `content`, `mode`("640" 같은 8진수 문자열), `owner`, `group`. 소유자 기본값은 실습 사용자. 상위 폴더는 root 소유로 자동 생성되므로 소유자가 중요한 폴더는 먼저 적는다.
- `goals[].check.type`: `cwd` `dir_exists` `file_exists` `missing` `mode` `file_text` `ran` `all`(`checks` 목록). `ran`은 성공한 명령의 이름(`command`)과 인자 일부(`arg`, 대소문자 무시)로 판정한다.
- 로드할 때 초기 파일시스템을 실제로 만들어 검증한다. `cargo test -p core-content -p core-lab-env`로 확인. 두 실습은 `crates/core-lab-env/tests/labs.rs`가 명령 시퀀스로 끝까지 푼다.
- 안전: 실습 안의 명령은 Rust 시뮬레이터만 해석한다. 엔진 크레이트에서 `grep -rn "std::process\|Command::new\|std::net\|reqwest" crates/core-lab-engine`는 결과가 없어야 한다.

## 로컬 데이터

앱 데이터 폴더(macOS: `~/Library/Application Support/app.hood.desktop/`)의 `hood.db`. JSON 내보내기는 같은 폴더의 `exports/`에 쓴다.
스키마 변경은 `crates/core-progress/src/lib.rs`의 `MIGRATIONS` 끝에 추가한다.

## 구조

- `src/` React 프런트엔드, `src-tauri/` Tauri 어댑터, `crates/core-*` Tauri 비의존 코어 뼈대 (docs/ARCHITECTURE.md).
- 아이콘 재생성: `pnpm tauri icon assets/hoodman-icon.svg` (모바일 아이콘 폴더는 삭제).
- Tauri capability는 `src-tauri/capabilities/default.json`: 플러그인 권한 없음. 확대는 오너 승인 필요. (E2E 전용 권한은 `src-tauri/tauri.e2e.conf.json`에만 둔다.)
- 테마: 다크 전용. 밝은 테마는 MVP에서 제외했다(오너 결정). 예전 설정에 남은 `theme` 값은 읽을 때 버린다.
