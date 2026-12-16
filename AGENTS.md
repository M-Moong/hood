# Hood

초보자용 로컬 해킹 교육·실습 데스크톱 앱. Tauri 2 + Rust + React. 자세한 내용은 [DEVELOPMENT.md](DEVELOPMENT.md).

## 명령

- `pnpm check` 빠른 검사: 포맷, 린트, 타입, clippy, vitest, cargo test
- `pnpm ui` 브라우저에서 화면 확인. 앱 빌드 없음, Tauri 명령은 흉내 ([docs/testing.md](docs/testing.md))
- `pnpm tauri dev` 실제 앱 실행
- `pnpm e2e` 실제 앱 창 자동 조작 (macOS, 배포 검사 때)
- `pnpm release <x.y.z>` `dev`에서 버전 커밋. `main`에 합쳐 push하면 CI가 배포

## 폴더

- `src/` React 화면 (`pages/`, `components/`, `lib/api.ts`가 Tauri 명령 목록)
- `src-tauri/` Tauri 어댑터
- `crates/core-*/` Tauri 비의존 코어 (콘텐츠, 실습 엔진, 진행도 등)
- `content/` 미션·레슨. 빌드 때 바이너리에 번들
- `e2e/` WebdriverIO 시나리오, `scripts/` 릴리스·검사·`pnpm ui`, `docs/` 문서

## 배포 때 볼 핵심 흐름

1. 미션 시작, 터미널에서 풀이, 클리어와 진행도 저장
2. 보스 도전, "확인"으로 채점, 실패·게임오버·격파
3. 자동 업데이트: 설치된 앱이 `latest.json`을 읽고 새 버전 설치

## 금지

- `main` 직접 작업, force push. 작업은 `dev`에서
- 버전은 루트 `Cargo.toml` 한 곳. `package.json`·`tauri.conf.json`에 적지 않는다
- release-it 안 씀 (`scripts/release.mjs`), `CHANGELOG.md`는 손으로 쓴다
- 미션 파일 이름 변경 (진행도 키)
- `crates/core-lab-engine`에서 실제 프로세스·네트워크 접근
- 오너 승인 없이 `src-tauri/capabilities` 권한 확대
