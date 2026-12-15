# Hood

해킹 초보자를 위한 로컬 터미널 기초 학습 데스크톱 앱. 지금 열린 것은 터미널 기초 과정이고, 로그 읽기·웹 기초·SQL 인젝션 트랙은 준비 중. 마스코트: HoodMan(후드 쓴 악마 선생님).

실습은 전부 앱 안의 가짜 컴퓨터에서 돌고, 실제 파일·프로세스·네트워크에 닿지 않는다.

## 설치

[최신 릴리스](https://github.com/M-Moong/hood/releases/latest)에서 내려받는다. macOS(Apple Silicon)는 `.dmg`, Windows(x64)는 `.exe`.

패키지 관리자로도 설치할 수 있다(**다음 릴리스부터** 동작한다. winget은 첫 등록이 승인된 뒤부터).

```sh
# macOS (Homebrew)
brew install --cask m-moong/hood/hood

# Windows (winget)
winget install M-Moong.Hood
```

유료 코드 서명·공증을 하지 않아 처음 열 때 경고가 뜬다. 넘기는 방법은 **[설치 안내](docs/install.md)**.

앱은 새 버전이 있는지 GitHub(Releases·Pages)에 접속해 확인한다. 이때 GitHub에 IP 주소가 전달된다. 사용 기록은 보내지 않는다.

## 합법·윤리 사용

여기서 배운 기술은 **내 것이거나 소유자가 명시적으로 허락한 시스템**에만 써야 한다. 허락 없이 남의 컴퓨터·계정·네트워크에 접근하거나 접근을 시도하는 것은 불법이며 처벌받을 수 있다. 이 앱은 방어를 이해하기 위한 학습용이고, 배운 내용을 사용해 생긴 책임은 사용자에게 있다.

## 버그 신고

[GitHub Issues](https://github.com/M-Moong/hood/issues/new/choose)에 남긴다. 비밀번호·개인정보는 적지 않는다.

## 개발

[DEVELOPMENT.md](DEVELOPMENT.md) · 요구사항 요약 [docs/BRIEF.md](docs/BRIEF.md)

## 라이선스

[MIT](LICENSE)
