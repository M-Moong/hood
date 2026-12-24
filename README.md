<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="96" alt="Hood 앱 아이콘: HoodMan">

# Hood

**터미널에 직접 명령을 치면서 배우는 해킹**

초보자용 데스크톱 앱이에요. 후드를 쓴 악마 선생님 HoodMan이 가르쳐요.

<a href="https://github.com/M-Moong/hood/releases/latest/download/Hood_macOS.dmg"><img src="docs/images/download-macos-ko.png" width="250" alt="macOS용 내려받기"></a>
<a href="https://github.com/M-Moong/hood/releases/latest/download/Hood_Windows_setup.exe"><img src="docs/images/download-windows-ko.png" width="250" alt="Windows용 내려받기"></a>

macOS (Apple Silicon) · Windows (x64)

처음 열 때 막히면 (macOS는 **휴지통으로 이동** 말고 **완료**): [macOS 여는 방법](#macos-경고-넘기기) · [Windows 여는 방법](#windows-smartscreen-경고-넘기기)

</div>

<a href="docs/media/hood-intro.mp4"><img src="docs/media/hood-intro.gif" alt="Hood 소개 영상: 미션 지도에서 스테이지를 열고, 터미널에 chmod 명령을 쳐서 클리어해요 (눌러서 45초 영상 보기)"></a>

## 무엇을 배우나

챕터 9개에 STAGE 62개와 보스 9명이에요. 보스는 STAGE를 모두 깨야 열려요. 처음이라면 Terminal부터 시작하세요. 다른 챕터의 STAGE 01도 바로 열 수 있어요.

| 챕터 | 배우는 것 | 보스 |
| --- | --- | --- |
| 1. Terminal | 길을 찾고, 파일을 다루고, 권한을 잠가요. | HOODINAL |
| 2. Log | 남은 기록에서 누가 무엇을 했는지 찾아내요. | HOODLOG |
| 3. Network | HoodMan 연구실 내부망을 뒤져 숨은 서버와 열린 포트를 찾아내요. | NETHOOD |
| 4. Web | 브라우저와 서버가 무엇을 주고받는지 봐요. | WEBHOOD |
| 5. SQL | 입력이 명령으로 바뀌는 순간을 잡아 막아요. | SQHOOD |
| 6. Crypto | 잠근 척한 글을 풀고, 남겨 둔 비밀을 찾아내요. | CRYPTHOOD |
| 7. Auth | 로그인 흐름의 빈틈을 찾고 고친 모습과 견줘요. | HOODAUTH |
| 8. Server | 서버에 심어 둔 것을 찾고, 서버가 대신 해 주는 일을 따져 봐요. | SERVERHOOD |
| 9. Foothold | 들어온 사람의 흔적을 따라가 다시 들어올 문을 찾아내요. | FOOTHOOD |

**Chapter 10**은 업데이트 예정이에요.

<img src="docs/images/missions.png" alt="미션 화면: 챕터 9개 중 Crypto, Auth, Server, Foothold 챕터 카드가 가로로 놓이고, 카드마다 STAGE 목록과 격파한 보스가 보여요">

## 이렇게 풀어요

- STAGE를 열면 HoodMan이 목표를 내줘요. 오른쪽 터미널에 직접 명령을 쳐서 목표를 채우면 클리어예요.
- 막히면 **힌트**를 단계별로 볼 수 있어요. 쓰면 '훈수 받음'으로 남을 뿐 벌점은 없어요.
- 클리어하면 목표마다 내가 친 명령과 모범 답안을 나란히 보여 줘요.
- 보스전에는 힌트가 없어요. 목표를 다 채웠다 싶으면 **확인**을 눌러 채점받아요.

<img src="docs/images/mission.png" alt="풀이 화면: 왼쪽에 HoodMan의 설명과 목표, 오른쪽에 터미널">

## 배움을 도와주는 화면

- **홈**: 오늘의 한 문제를 풀고, 챕터가 어떤 순서로 이어지는지 볼 수 있어요.
- **도감**: 배운 개념이 카드로 모여요. STAGE를 깰 때마다 새 카드가 열려요.
- **명령어**: 용도별로 모은 명령 목록이에요. 검색할 수 있고, 옵션 뜻과 실행 예시·출력을 함께 보여 줘요.

<img src="docs/images/commands.png" alt="명령어 화면: 검색창 아래에 명령, 뜻, 실행 예시가 줄지어 있어요">

## 안전

모든 실습은 **앱 안의 가상 환경**에서 돌아요. 내 컴퓨터의 실제 파일·프로세스·네트워크는 건드리지 않아요.

여기서 배운 기술은 **내 것이거나 소유자가 명시적으로 허락한 시스템**에만 써 주세요. 허락 없이 남의 컴퓨터·계정·네트워크에 접근하거나 접근을 시도하는 것은 불법이며 처벌받을 수 있어요. 배운 내용을 사용해 생긴 책임은 사용자에게 있어요.

## 설치

위의 링크나 [최신 릴리스](https://github.com/M-Moong/hood/releases/latest)에서 내려받아요. macOS는 Homebrew로도 설치할 수 있어요.

```sh
brew install --cask m-moong/hood/hood
```

Windows의 winget 설치는 등록 승인을 기다리고 있어요. 그 전에는 설치 파일을 써 주세요.

어느 방법이든 처음 열 때 경고가 뜰 수 있어요. 아래 순서대로 넘기면 돼요.

**왜 경고가 뜨나요?** 개인 개발자라 유료 인증서 서명이 없어서예요. 소스는 이 저장소에 모두 공개돼 있어요. **이 저장소에서 받은 파일일 때만** 계속해 주세요.

### macOS: 경고 넘기기

1. `Hood_macOS.dmg`를 열고 **Hood**를 **응용 프로그램** 폴더로 끌어다 놓아요.
2. Hood를 한 번 열고, 경고가 뜨면 **완료**를 눌러요(*휴지통으로 이동*은 누르지 마세요).

   <img src="docs/images/warn-mac-1-ko.png" width="300" alt="‘Hood’을(를) 열지 않음 경고에서 완료 누르기">

3. **시스템 설정 → 개인정보 보호 및 보안**의 **보안** 항목에서 **그래도 열기**를 누르고, 다시 묻는 창에서도 열기를 고른 뒤 암호를 입력해요. 이 버튼은 열려고 한 뒤 약 한 시간 동안 보여요. ([Apple 안내](https://support.apple.com/ko-kr/102445))

   <img src="docs/images/warn-mac-2-ko.png" width="540" alt="보안 항목의 그래도 열기 버튼">

**macOS 14 이하**는 2~3번 대신 **응용 프로그램** 폴더에서 Hood를 Control-클릭(우클릭) → **열기** → **열기**를 눌러요. macOS 15부터는 이 방법이 통하지 않아요.

**“손상되었기 때문에 열 수 없습니다”**가 뜨면 먼저 파일을 다시 내려받아 보세요. 그래도 같으면 터미널에서 아래 명령을 실행해요. 이 앱의 macOS 다운로드 검사를 없애는 명령이라, 이 저장소에서 받은 파일에만 쓰세요.

```sh
xattr -dr com.apple.quarantine /Applications/Hood.app
```

### Windows: SmartScreen 경고 넘기기

1. `Hood_Windows_setup.exe`를 실행해요. Edge가 내려받기를 막으면 다운로드 목록의 **…** → **유지**를 누르고, 다시 물으면 **더 보기**에서 계속 받기를 골라요.
2. **Windows의 PC 보호** 창(SmartScreen)이 뜨면 **추가 정보**를 눌러요.

   <img src="docs/images/warn-win-1-ko.png" width="420" alt="Windows의 PC 보호 창에서 추가 정보 누르기">

3. **실행**을 눌러요.

   <img src="docs/images/warn-win-2-ko.png" width="420" alt="추가 정보를 펼친 창에서 실행 누르기">

스마트 앱 컨트롤이나 회사 정책은 서명 없는 앱을 아예 막을 수 있어요. ([Microsoft 설명](https://learn.microsoft.com/ko-kr/windows/apps/package-and-deploy/smartscreen-reputation))

## 자동 업데이트

앱을 켤 때와 6시간마다 새 버전을 확인해요. 새 버전이 나오면 알려 주고, 누르면 받아서 설치한 뒤 다시 시작해요. 설정에서 직접 확인할 수도 있어요.

업데이트를 확인할 때 GitHub(Releases·Pages)에 접속하므로 GitHub에 IP 주소가 전달돼요. 사용 기록은 보내지 않아요.

## 진행 기록과 삭제

진행 기록은 내 컴퓨터에만 저장돼요. 완전히 지우려면 앱을 삭제한 뒤 아래 폴더도 지워요. 지운 기록은 되돌릴 수 없어요.

- macOS: `~/Library/Application Support/app.hood.desktop`
- Windows: `%APPDATA%\app.hood.desktop`

## 버그 신고

[GitHub Issues](https://github.com/M-Moong/hood/issues/new/choose)에 남겨 주세요. 비밀번호·개인정보는 적지 마세요.

## 개발

```sh
pnpm install
pnpm tauri dev   # 앱 실행
pnpm ui          # 앱 빌드 없이 브라우저에서 화면만 확인
pnpm check       # 포맷·린트·타입·테스트
```

자세한 내용은 [DEVELOPMENT.md](DEVELOPMENT.md), 요구사항 요약은 [docs/BRIEF.md](docs/BRIEF.md)에 있어요. 버전별 변경은 [CHANGELOG.md](CHANGELOG.md)에 있어요.

## 라이선스

[MIT](LICENSE)
