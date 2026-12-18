<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="96" alt="Hood 앱 아이콘: HoodMan">

# Hood

**터미널에 직접 명령을 치면서 배우는 해킹**

초보자용 데스크톱 앱이에요. 후드를 쓴 악마 선생님 HoodMan이 가르쳐요.

**[macOS용 내려받기](https://github.com/M-Moong/hood/releases/latest/download/Hood_macOS.dmg)** · **[Windows용 내려받기](https://github.com/M-Moong/hood/releases/latest/download/Hood_Windows_setup.exe)**

macOS (Apple Silicon) · Windows (x64)

</div>

<img src="docs/images/mission.png" alt="미션 화면: 왼쪽에 HoodMan의 설명과 목표, 오른쪽에 터미널">

## 무엇을 배우나

| 챕터 | 배우는 것 | 보스 |
| --- | --- | --- |
| 1. Terminal | 길을 찾고, 파일을 다루고, 권한을 잠가요. | HOODINAL |
| 2. Log | 남은 기록에서 누가 무엇을 했는지 찾아내요. | HOODLOG |
| 3. Web | 브라우저와 서버가 무엇을 주고받는지 봐요. | WEBHOOD |
| 4. SQL | 입력이 명령으로 바뀌는 순간을 잡아 막아요. | SQHOOD |

- 챕터마다 STAGE를 차례로 깨면 **보스**가 열려요. 보스전에는 힌트가 없어요.
- 배운 개념은 **개념 도감**에 카드로 모여 있어요.
- **Chapter 5**는 업데이트 예정이에요.

<img src="docs/images/missions.png" alt="미션 지도: Terminal, Log, Web, SQL 챕터와 각 챕터의 보스 문">

## 안전

모든 실습은 **앱 안의 가상 환경**에서 돌아요. 내 컴퓨터의 실제 파일·프로세스·네트워크는 건드리지 않아요.

여기서 배운 기술은 **내 것이거나 소유자가 명시적으로 허락한 시스템**에만 써 주세요. 허락 없이 남의 컴퓨터·계정·네트워크에 접근하거나 접근을 시도하는 것은 불법이며 처벌받을 수 있어요. 배운 내용을 사용해 생긴 책임은 사용자에게 있어요.

## 설치

위의 링크나 [최신 릴리스](https://github.com/M-Moong/hood/releases/latest)에서 내려받아요. 패키지 관리자로도 설치할 수 있어요.

```sh
# macOS (Homebrew)
brew install --cask m-moong/hood/hood
```

```sh
# Windows (winget): 첫 등록 승인 대기 중이라 아직 설치되지 않아요
winget install M-Moong.Hood
```

### 처음 열 때 경고 넘기기

유료 코드 서명·공증을 하지 않아 처음 한 번 경고가 떠요. **이 저장소에서 받은 파일일 때만** 계속해 주세요.

**macOS (Gatekeeper)**

1. `.dmg`를 열고 **Hood**를 **응용 프로그램** 폴더로 끌어다 놓아요.
2. Hood를 한 번 열고, 경고가 뜨면 **완료**를 눌러요(*휴지통으로 이동*은 누르지 마세요).
3. **시스템 설정 → 개인정보 보호 및 보안**의 **보안** 항목에서 **그래도 열기**를 눌러요. macOS 14 이하는 Finder에서 Hood를 우클릭 → **열기** → **열기**예요.

**“손상되었기 때문에 열 수 없습니다”**가 뜨면 터미널에서 아래 명령을 실행한 뒤 다시 열어요.

```sh
xattr -dr com.apple.quarantine /Applications/Hood.app
```

**Windows (SmartScreen)**

1. 내려받은 `.exe`를 실행해요.
2. **Windows의 PC 보호** 창이 뜨면 **추가 정보** → **실행**을 눌러요.

더 자세한 내용은 [설치 안내](docs/install.md)에 있어요.

## 자동 업데이트

새 버전이 나오면 앱이 알려 주고, 누르면 받아서 설치한 뒤 다시 시작해요. 설정에서 직접 확인할 수도 있어요.

업데이트를 확인할 때 GitHub(Releases·Pages)에 접속하므로 GitHub에 IP 주소가 전달돼요. 사용 기록은 보내지 않아요.

## 버그 신고

[GitHub Issues](https://github.com/M-Moong/hood/issues/new/choose)에 남겨 주세요. 비밀번호·개인정보는 적지 마세요.

## 개발

```sh
pnpm install
pnpm tauri dev   # 앱 실행
pnpm check       # 포맷·린트·타입·테스트
```

자세한 내용은 [DEVELOPMENT.md](DEVELOPMENT.md), 요구사항 요약은 [docs/BRIEF.md](docs/BRIEF.md)에 있어요. 버전별 변경은 [CHANGELOG.md](CHANGELOG.md)에 있어요.

## 라이선스

[MIT](LICENSE)
