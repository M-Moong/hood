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

## 구조

- `src/` React 프런트엔드, `src-tauri/` Tauri 어댑터, `crates/core-*` Tauri 비의존 코어 뼈대 (docs/ARCHITECTURE.md).
- 아이콘 재생성: `pnpm tauri icon assets/hoodman-icon.svg` (모바일 아이콘 폴더는 삭제).
- Tauri capability는 `src-tauri/capabilities/default.json`: 플러그인 권한 없음. 확대는 오너 승인 필요.
