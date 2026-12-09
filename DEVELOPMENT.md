# DEVELOPMENT

## 요구 사항

Node.js, pnpm, Rust(stable, `rustfmt`·`clippy` 포함), macOS는 Xcode Command Line Tools.

## 설치·실행

```sh
pnpm install
pnpm tauri dev      # 데스크톱 앱 (Vite dev 서버 포함)
pnpm dev            # 웹뷰만 (Tauri IPC 없음, Dashboard는 오류 표시)
```

## 검사

```sh
pnpm lint           # ESLint + Prettier --check
pnpm test           # Vitest
pnpm build          # tsc + vite build
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

`src-tauri`에서 `cargo fmt --check && cargo clippy -- -D warnings && cargo test`도 동작한다.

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
- Tauri capability는 `src-tauri/capabilities/default.json`: 플러그인 권한 없음. 확대는 오너 승인 필요.
