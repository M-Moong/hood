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

## 배포용 빌드 (macOS .dmg, 유료 서명·공증 없음)

업데이트 파일 서명 키가 있어야 빌드가 끝난다. 개인키와 비밀번호는 저장소 밖 `~/.tauri/hood.key`, `~/.tauri/hood.key.password`에 두고 백업한다(잃으면 설치된 앱에 업데이트를 보낼 수 없다).

```sh
export TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/hood.key)"
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$(cat ~/.tauri/hood.key.password)"
CI=true pnpm tauri build   # ad-hoc 서명만. Apple 인증서·공증 없음
codesign --verify --deep --strict target/release/bundle/macos/Hood.app
pnpm check:no-e2e          # release 산출물에도 wdio가 없는지 확인
```

- 산출물: `target/release/bundle/dmg/Hood_<버전>_aarch64.dmg`, `target/release/bundle/macos/Hood.app` (`target/`은 git 제외). 이름·identifier는 `src-tauri/tauri.conf.json`(`Hood`, `app.hood.desktop`), 버전은 루트 `Cargo.toml`.
- 업데이트 파일: `target/release/bundle/macos/Hood.app.tar.gz`, `.sig`.
- `CI=true`는 .dmg 꾸밈(Finder AppleScript)을 건너뛴다. 없으면 환경에 따라 `bundle_dmg.sh`가 Finder 오류나 "리소스 사용 중"으로 실패한다. 실패 후 남은 마운트는 `hdiutil detach /dev/diskN -force`로 내린다.
- 공증하지 않은 앱은 처음 한 번 Gatekeeper가 막는다. 여는 방법은 [docs/install.md](docs/install.md).
- 임시 데이터로 시험하려면 `HOME=$(mktemp -d) Hood.app/Contents/MacOS/hood`. 데이터는 `$HOME/Library/Application Support/app.hood.desktop/hood.db`.

## 버전·릴리스

- 버전은 루트 `Cargo.toml`의 `[workspace.package].version` 한 곳에만 둔다. `package.json`·`tauri.conf.json`에는 적지 않는다.
- `CHANGELOG.md`는 한국어로 직접 쓰고, 바꾼 내용은 `[Unreleased]`에 적는다.
- 릴리스 절차:
  1. `dev`에서 `pnpm release <x.y.z>`. 버전 수정, `[Unreleased]`를 `## [x.y.z] — 날짜`로 변경, `Cargo.lock` 갱신, `chore: release vX.Y.Z` 커밋. 태그·push는 하지 않는다. 작업 트리가 깨끗해야 한다.
  2. `dev`를 `main`에 합쳐 push한다.
  3. CI(`.github/workflows/release.yml`)가 감사·검사·빌드를 모두 통과하면 태그 `vX.Y.Z`와 GitHub Release(`Hood_macOS.dmg`(aarch64), `Hood_Windows_setup.exe`(x64))를 만들고, 업데이트 파일과 `latest.json`은 GitHub Pages에 올린다. macOS는 ad-hoc 서명만 하고 Apple·Windows 유료 코드 서명은 하지 않는다. Release 노트 끝에는 [docs/install.md](docs/install.md) 링크가 붙는다.
  4. 마지막 `verify` job이 초록인지 확인한다. Pages와 Release의 `latest.json`이 새 버전이고 파일이 내려받아지는지 검사한다. 손으로 볼 때: `curl -fsSL https://m-moong.github.io/hood/latest.json`. 릴리스는 게시됐는데 `pages`·`verify`가 실패하면 Actions에서 **Re-run failed jobs**를 누른다(새로 실행하면 이미 게시된 버전이라 건너뛴다).
  5. 릴리스 뒤 `homebrew` job은 [tap](https://github.com/M-Moong/homebrew-hood)의 `Casks/hood.rb` 버전·sha256을 갱신하고, `winget` job은 `M-Moong.Hood`가 winget-pkgs에 등록돼 있으면 새 버전 PR을 연다. `RELEASE_BOT_TOKEN`이 없으면 건너뛴다.
- GitHub Secrets: `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`(위 두 파일의 내용), `RELEASE_BOT_TOKEN`(classic, `public_repo`·`workflow` 이상. 만료되면 새 토큰으로 덮어쓴다).
- 설치된 앱은 시작할 때와 6시간마다 `https://m-moong.github.io/hood/latest.json`을 확인한다. 로그인 없이 받으므로 저장소(Release)가 공개여야 동작한다.
- Actions에서 수동 실행하면 빌드만 하고 설치 파일을 run에 첨부한다.
- `pnpm audit`가 막으면 예외 여부는 오너가 정한다.

### brew·winget 첫 등록 (다음 릴리스 뒤 한 번)

v0.1.0 dmg는 서명이 깨진 빌드라 등록하지 않는다. 다음 릴리스가 게시된 뒤 순서대로 한다.

1. `homebrew` job이 초록이고 tap의 `Casks/hood.rb`가 새 버전·sha256인지 확인한다(그 전에는 sha256이 0으로 채워진 초안이다).
2. Apple Silicon Mac에서 `brew install --cask m-moong/hood/hood`로 설치해 앱이 열리는지 확인한다([설치 안내](docs/install.md)의 경고 넘기기 포함).
3. `packaging/winget/`의 세 파일을 채운다: `PackageVersion`(세 파일), `InstallerUrl`, `InstallerSha256`(`shasum -a 256 Hood_Windows_setup.exe`), `ReleaseDate`, `ReleaseNotesUrl`.
4. Windows에서 `winget validate <폴더>`와 `winget install --manifest <폴더>`로 확인한다. 설치 뒤 "설치된 앱"의 이름·게시자가 `AppsAndFeaturesEntries`와 같은지 본다.
5. `microsoft/winget-pkgs`의 `manifests/m/M-Moong/Hood/<버전>/`에 넣어 PR을 낸다(오너 확인 뒤). 승인되면 그다음 릴리스부터 `winget` job이 PR을 자동으로 연다.
6. 승인 뒤 README·설치 안내의 "다음 릴리스부터" 표시를 지운다.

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
- 시나리오는 `e2e/specs/`: 1번이 첫 실행에서 첫 미션을 끝내고 앱 프로세스를 끄면, 서비스가 같은 데이터 폴더로 다시 띄운 뒤 2번이 이어하기·개념 도감 유지를 확인한다. 3~6번(힌트 3단계, 보스 실패·게임오버·격파, 키보드, 반응형·한글 폭)은 한 세션에서 이어 돈다. spec 파일 순서에 의존한다.
- 검수용 스크린샷은 `screenshots/`에 남는다(git 제외). 실패한 테스트 화면은 `e2e/screenshots/`.
- macOS 웹뷰 한계 두 가지: WebDriver 키 입력은 공백·대문자가 xterm에 닿지 않아 글자는 붙여넣기 이벤트로 넣고 Enter만 키로 보낸다. 창이 다른 앱에 가려지면 `visibilityState`가 hidden이 되어 xterm이 갱신되지 않으므로, e2e 빌드는 창을 보이게 두되 완전 투명·클릭 통과로 모든 창 위에 올리고(`src-tauri/src/native.rs`, objc2-app-kit은 `e2e` feature 전용 의존성) Dock에도 뜨지 않게 한다(Accessory). 포커스를 가져가지 않아 테스트 중에도 다른 작업을 할 수 있다. 3번 이후 spec은 `e2e/wdio.conf.ts`에서 한 앱 세션으로 묶어 실행한다.
- `tauri-plugin-wdio`(IPC 모킹·백엔드 접근)는 쓰지 않는다. 서비스가 명령마다 이 플러그인에 창 상태를 묻고 없으면 5초씩 기다리므로, `e2e/helpers.ts`가 `window.__wdio_original_core__`를 채워 대기를 없앤다. 다중 창이나 IPC 모킹이 필요하면 같은 `e2e` feature·e2e 설정 아래에 도입한다.
- 버전: Rust `tauri-plugin-wdio-webdriver`와 npm `@wdio/tauri-service`는 `2.0.0-next.1`(프리릴리스)로 맞춘다. 안정판 1.5.1의 Rust 플러그인은 Linux gtk 0.18을 요구해 `tauri`를 2.11.6으로 내려야 한다(`links = "gtk-3"` 충돌). 안정판 2.x가 나오면 올린다.

## 콘텐츠

- 웹 미션: 미션 파일에 `http:` 응답표를 두면 그 미션의 터미널에 `curl`이 생긴다(`crates/core-lab-engine/src/http.rs`).
- SQL 미션: 응답에 `sql:`(질문 틀과 메모리 표)을 두면 입력을 끼워 넣은 문장의 결과로 응답하고, `sqlite:`를 두면 터미널에 `sqlite3`가 생긴다. 해석기는 `crates/core-lab-engine/src/sql.rs`, 진짜 SQLite는 쓰지 않는다.
- 트랙: `content/missions/tracks.yaml`(순서 = 목록 순서, `id` `title` `description`). 미션 파일이 없는 트랙은 "준비 중".
- 미션: `content/missions/<트랙>/<id>.yaml`, 파일 이름이 진행도 키이므로 바꾸지 않는다. 필드: `title`, `order`, `placement`(보스), `minutes`, `briefing`(3줄 이하), `user` `cwd` `groups` `users` `files`, `goals`(2~4개, 각 `id` `text` `check` `hint{direction, command, answer[]}`), `mistakes`(`command`, `arg?`, `shows?` 화면에 이 글이 나왔을 때만, `without?` 이 옵션이 있으면 조용, `line`), `nudge`, `success{line, assisted, explain[3]}`, `cards`(1~2장, `id` `title` `body` `more?`=레슨 id). 보스(`placement: true`)는 `goals` 6~8개이고 `hint`·`mistakes`·`nudge`·`success.assisted`가 없으며, 대신 `fail_lines`(전용 실패 멘트), `keep`(처음 내용이 어느 파일에도 안 남으면 게임오버인 `files` 경로)을 둔다. 공통 실패 멘트는 `content/missions/fail-lines.yaml`, 보스 이름은 `ko.chapter.boss`. 보스 `check`는 "확인" 시점의 상태로 채점하므로 `ran`·`cwd`를 쓰지 않는다.
- `hint.answer`를 차례로 치면 그 목표가 달성되어야 한다(테스트가 모든 번들 미션을 이렇게 푼다).
- `files`: `path`(절대 경로), `dir`, `content`, `mode`("640" 같은 8진수 문자열), `owner`, `group`. 상위 폴더는 root 소유로 자동 생성되므로 소유자가 중요한 폴더는 먼저 적는다.
- `check.type`: `cwd` `dir_exists` `file_exists` `missing` `mode` `file_text` `versions` `ran` `all`. `versions`는 `file_text`에 `at_least`를 더한 것으로, 그 이름의 `이름==버전` 줄은 더 높은 버전도 된다. `ran`은 성공한 명령의 이름(`command`)과 인자 일부(`arg`, 대소문자 무시)로 판정한다.
- 개념 카드 "더 보기" 본문: `content/<course-id>/course.yaml` + `*.md`(front matter `id` `title` `order` `minutes`).
- `content/labs/*.yaml`은 지금 앱이 쓰지 않는다. 다음 단계 트랙의 재료이며 엔진 테스트가 쓴다.
- 정의하지 않은 키·중복 id는 거부한다. `cargo test -p core-content`로 확인. 빌드 때 바이너리에 번들한다(`crates/core-content/build.rs`). 원시 HTML은 렌더링하지 않고 링크·이미지는 글자로만 보인다.
- 안전: 명령은 Rust 시뮬레이터만 해석한다. `grep -rn "std::process\|Command::new\|std::net\|reqwest" crates/core-lab-engine`는 결과가 없어야 한다.

## 로컬 데이터

앱 데이터 폴더(macOS: `~/Library/Application Support/app.hood.desktop/`)의 `hood.db`. JSON 내보내기는 같은 폴더의 `exports/`에 쓴다.
스키마 변경은 `crates/core-progress/src/lib.rs`의 `MIGRATIONS` 끝에 추가한다.

## 구조

- `src/` React 프런트엔드, `src-tauri/` Tauri 어댑터, `crates/core-*` Tauri 비의존 코어 뼈대 (docs/ARCHITECTURE.md).
- 아이콘 재생성: `pnpm tauri icon assets/hoodman-icon.svg` (모바일 아이콘 폴더는 삭제).
- Tauri capability는 `src-tauri/capabilities/default.json`: 플러그인 권한 없음(updater는 Rust에서만 호출해 권한이 필요 없다). 확대는 오너 승인 필요. (E2E 전용 권한은 `src-tauri/tauri.e2e.conf.json`에만 둔다.)
- 테마: 다크 전용. 밝은 테마는 MVP에서 제외했다(오너 결정). 예전 설정에 남은 `theme` 값은 읽을 때 버린다.
