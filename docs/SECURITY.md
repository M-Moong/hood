# SECURITY

> 2026-12-09 · Hood의 보안 원칙과 현재 상태. 항목별 근거(파일:줄)와 점검 결과는 [SECURITY_REVIEW.md](SECURITY_REVIEW.md), 위협 모델은 [ARCHITECTURE.md §6](ARCHITECTURE.md).

Hood는 사용자가 안전한 모의 환경에서 보안을 배우는 앱이다. 실습 입력이 사용자의 실제 파일·프로세스·네트워크에 닿지 않는 것이 가장 중요한 속성이다.

## 원칙

1. **실행하지 않는다.** 실습 명령·SQL은 Rust 시뮬레이터(메모리 VFS, 최소 SQL 해석기)만 해석한다. 호스트 프로세스·파일·소켓 코드가 없고, 엔진과 환경 크레이트의 소스 검사 테스트가 이를 지킨다(ADR 0002, 0003).
2. **웹뷰를 신뢰하지 않는다.** 민감 동작은 Rust에서 검증한다. IPC는 ID와 짧은 문자열만 받고(경로 입력 없음), 미정의 필드는 거부하고(`deny_unknown_fields`), 길이·형식을 검사한다. 프런트에는 오류 코드만 돌려준다.
3. **최소 권한.** 프런트에 fs·shell·http 플러그인을 주지 않는다. 앱 command 외에 호출할 수 있는 것이 없다.
4. **외부 통신은 업데이트 확인 하나.** 텔레메트리·원격 콘텐츠가 없고, 웹뷰의 외부 연결은 CSP가 막는다. 네트워크 호출은 `tauri-plugin-updater` 하나뿐이다(`src-tauri/src/update.rs`): 시작할 때와 6시간마다 GitHub Pages의 `latest.json`을 읽고, 사용자가 누르면 업데이트 파일을 받아 `tauri.conf.json`의 공개키로 서명을 확인한 뒤 설치한다. 사용자 데이터는 보내지 않는다.
5. **콘텐츠도 비신뢰 입력.** 레슨·실습 정의는 스키마 검증(`deny_unknown_fields`, 중복·빈 본문 거부)을 거쳐 빌드 때 바이너리에 포함되고, 실행 중 외부 파일을 읽지 않는다. 마크다운은 원시 HTML을 렌더링하지 않고 링크·이미지는 글자로만 보인다.
   실습 터미널의 `sudo`도 권한을 올리지 않는다. 뒤의 명령을 같은 모의 사용자(rookie)의 권한으로 해석할 뿐이고, 관리자 셸(`sudo -i`, `sudo su`, `su`)은 없다.
6. **자원은 한도 안에서.** 명령 1024B, 출력 64KiB, 파일 합계 1MiB, 노드 1000개, 경로 깊이 32, 파이프 8단계, 세션 1개·유휴 30분, 웹 입력 100자. 넘으면 안내만 하고 상태는 유지한다. 퍼징성 테스트(`core-lab-engine/src/fuzz_tests.rs`)가 극단 입력에서 패닉·무한 루프가 없음을 확인한다.
7. **로그에 민감정보를 남기지 않는다.** 로그는 tracing으로만 남기고(`println!` 계열 금지, 테스트로 검사) 표준 오류와 앱 데이터 폴더의 `logs/hood.log`에 쓴다. 쓰기 직전에 홈 경로를 `~`, 사용자 이름을 `<user>`로 바꾼다(`core-telemetry`). 파일은 1MiB를 넘으면 `hood.log.1`로 밀어내 둘만 남긴다. 실습 입력 원문은 기록하지 않으며 값이 필요하면 `Redacted`로 감싼다. 로그를 밖으로 보내지 않는다.

## 권한(capability)

`src-tauri/capabilities/default.json`의 `permissions`는 비어 있다. 웹뷰에 플러그인(fs·shell·http·opener 등)을 열지 않는다. updater는 Rust 안에서만 호출한다. 새 권한 추가·확대는 오너 승인 사항이다(ROADMAP 승인 게이트).

## CSP

배포 CSP(`src-tauri/tauri.conf.json`):

```
default-src 'self'; object-src 'none'; base-uri 'self'; form-action 'none';
img-src 'self' data:; style-src 'self' 'unsafe-inline'; connect-src ipc: http://ipc.localhost
```

- 스크립트는 `'self'`만 허용한다(`'unsafe-inline'`은 개발용 `devCsp`에만 있다).
- `style-src 'unsafe-inline'`은 React 인라인 스타일과 xterm이 만드는 `<style>` 때문에 남아 있다. 스크립트 실행은 막혀 있어 XSS 위험은 아니다(수용).
- Isolation 패턴은 쓰지 않는다. 외부 스크립트·원격 콘텐츠가 없고 호출 가능한 command가 모두 앱 내부 기능이라서다. 원격 콘텐츠나 플러그인을 도입하면 재검토한다.

## 테스트 빌드 한정 WebDriver

E2E 테스트는 앱 안의 WebDriver 서버(`tauri-plugin-wdio-webdriver`, 프리릴리스 `2.0.0-next.1`)로 화면을 조작한다. 이 서버는 로컬 포트로 화면 조작·스크립트 실행을 허용하므로 배포 앱에 들어가면 안 된다.

- Cargo feature `e2e`의 optional 의존성이다(`src-tauri/Cargo.toml`). 권한 `wdio-webdriver:default`와 `withGlobalTauri`는 `src-tauri/tauri.e2e.conf.json`에만 있다. e2e 창 처리용 `objc2-app-kit`도 같은 feature 아래에만 있다.
- e2e 빌드도 `HOOD_E2E_DATA_DIR` 없이는 시작하지 않고(사용자 데이터를 건드리지 않음), `TAURI_WEBDRIVER_PORT`가 있을 때만 서버를 연다. 창은 투명·클릭 통과로 띄워 사용자 작업을 가로채지 않는다.
- `pnpm check:no-e2e`가 기본 빌드의 의존성 그래프·설정·생성 capability·바이너리 문자열에 `wdio`가 없음을 확인한다. npm 쪽 `@wdio/*`는 `devDependencies`이며 앱 번들에 들어가지 않는다.

## 의존성 점검 결과 (2026-12-09)

도구: `cargo audit` 0.23.0(RustSec 1629건, `Cargo.lock` 452 크레이트), `pnpm audit`.

| 대상 | 내용 | 상태·이유 |
|---|---|---|
| Rust 취약점 | 0건 | — |
| `chrono 0.4.45` | RUSTSEC-2026-0543 유지보수 중단 **경고**, 수정 버전 없음 | 잠금 파일에만 있고(`serde_with`가 선택적으로 참조) 어떤 빌드의 의존성 그래프에도 없다. 업스트림 추적 |
| `glob` 13.0.7 | moderate 2건 (GHSA-c6wh-w8c3-cv3g, GHSA-qxr8-q827-836c). 경로 `@wdio/mocha-framework > mocha > glob` | 수정 14.0.6은 **주요 버전 변경(13→14)** 이라 고치지 않음. devDependencies(e2e 러너) 전용, 입력은 저장소 안 고정 경로, 앱 번들 미포함. `mocha`가 올리면 해소 |
| `minimatch` 10.2.6 | moderate 2건 (GHSA-c859-jr93-m5j4 등). 경로 `@wdio/* > webdriverio > archiver > readdir-glob > minimatch` | 수정 11.0.8은 **주요 버전 변경(10→11)** 이라 고치지 않음. 위와 같은 이유 |

`pnpm audit`의 4건은 모두 이 두 패키지의 간접 의존성이다. 패치 버전 안에서 고칠 수 있는 항목은 없었다. CI에 `cargo audit`·`pnpm audit`을 넣는 것은 오너 승인 사항이다.

## 남은 위험

- 로그 마스킹은 홈 경로·사용자 이름(3글자 이상)만 지우므로 다른 민감 값은 기록하지 않는 규칙에 의존한다. 로그 파일은 암호화하지 않고 OS 기본 권한을 따른다. 앱 안의 로그 내보내기는 없고 설정에 폴더 경로만 보인다. 공개 이슈에 첨부하기 전에는 내용을 확인한다.
- IPC 인자는 Tauri가 역직렬화한 뒤에 길이를 검사한다. 웹뷰가 거대한 문자열을 보내면 한도 전에 메모리를 쓴다(웹뷰는 앱 자체 코드뿐이라 위험 낮음).
- `core-policy`는 MVP에서 구현하지 않는다(호스트 접근 코드가 없음). 실제 파일 접근·외부 통신을 도입하려면 ADR과 오너 승인이 먼저다.
- 업데이트 서명 개인키가 유출되면 설치된 앱에 위조 업데이트를 보낼 수 있다. 저장소 밖 파일과 GitHub Secrets에만 둔다. Apple·Windows 유료 코드 서명·공증은 하지 않는다(macOS는 ad-hoc 서명). 그래서 처음 설치한 파일의 출처는 OS가 확인해 주지 않고, 사용자는 GitHub Releases에서 받았는지에 의존한다([install.md](install.md)). `main`에 push하면 CI가 서명 키로 빌드해 모든 사용자에게 업데이트가 나가며, `main`·`dev` 브랜치 보호는 강제 push·삭제만 막는다. 외부 접속 0건 E2E 검증은 남아 있다.
- 웹뷰(WebKit) 자체의 취약점은 OS 업데이트에 의존한다. Windows·Linux는 점검하지 않았다(macOS만).
- 시뮬레이터가 실제 Linux·SQL과 달라 학습 오해를 줄 수 있다(콘텐츠 검수로 완화).

## 취약점 제보

[GitHub Issues](https://github.com/M-Moong/hood/issues/new/choose)에 남긴다. 저장소가 공개이므로 악용할 수 있는 세부(재현 입력·공격 방법)는 적지 말고, "보안 문제가 있다"는 이슈만 열면 오너가 비공개로 연락할 방법을 정한다.
