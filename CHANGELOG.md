# Changelog

## [Unreleased]

### Added
- E2E 테스트(`pnpm e2e`): WebdriverIO + `@wdio/tauri-service` 내장 드라이버로 실제 앱 창을 조작(5개 화면 이동, 앱 이름·버전, 레슨 완료, 재실행 후 진행률 유지, 전체 초기화). 임시 데이터 폴더 사용.
- `pnpm check:no-e2e`: 기본 빌드에 WebDriver 플러그인·권한이 없는지 검사.
- Tauri 2 + React + TypeScript + Vite 프로젝트 골격(pnpm, Tailwind, shadcn/ui, Zustand, TanStack Query, React Router).
- Cargo 워크스페이스와 `core-*` 크레이트 뼈대, `app_info` IPC command.
- 다크 테마 앱 셸(Dashboard, Learning Center, Practice Lab, Progress, Settings 빈 화면).
- HoodMan 앱 아이콘.
- 콘텐츠 로더(`content/` 마크다운 + YAML 메타데이터, 앱에 번들, 잘못된 파일은 파일 이름과 함께 거부).
- SQLite 저장(학습 완료·최근 학습·설정, 스키마 마이그레이션), JSON 내보내기, 전체 초기화(2단계 확인).
- Learning Center(과정 목록·본문·이전/다음·완료), Dashboard(진행률·최근 학습·다음 추천), Progress, Settings(글꼴 크기).
- "Linux 터미널 기초(파일·권한)" 과정 초안(레슨 5개, 오너 검수 전).

### Changed
- WebDriver 플러그인은 Cargo feature `e2e`와 `tauri.e2e.conf.json`으로 테스트 빌드에만 포함. 기본·배포 빌드에는 없다.

### Removed
- 밝은 테마와 Settings의 테마 항목(오너 결정: MVP 제외, 다크 전용). 저장된 `theme` 값은 무시한다.
