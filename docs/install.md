# 설치 안내

내려받기: [최신 릴리스](https://github.com/M-Moong/hood/releases/latest)

Hood는 유료 코드 서명·공증을 하지 않는다. 그래서 macOS와 Windows가 처음 한 번 경고를 띄운다. 위 릴리스 페이지에서 직접 받은 파일인지 확인한 뒤 아래대로 연다.

## 명령 한 줄로 설치

**다음 릴리스부터** 동작한다. winget은 첫 등록이 승인된 뒤부터다. 이렇게 설치해도 아래의 처음 열 때 경고는 뜰 수 있다.

```sh
# macOS (Homebrew)
brew install --cask m-moong/hood/hood

# Windows (winget)
winget install M-Moong.Hood
```

## macOS (Apple Silicon)

1. `.dmg`를 열고 **Hood**를 **Applications(응용 프로그램)** 폴더로 끌어 옮긴다.
2. Hood를 한 번 실행한다. 차단 경고가 뜨면 "완료"(또는 "취소")를 누른다. **"휴지통으로 이동"은 누르지 않는다.**
3. 아래 중 하나로 연다.
   - **macOS 15 이상:** 시스템 설정 → **개인정보 보호 및 보안** → 아래로 내려 "보안" 항목의 **"그래도 열기"** → 암호 입력.
   - **macOS 14 이하:** Finder에서 Hood를 **우클릭 → 열기 → 열기**.

### "손상되었기 때문에 열 수 없습니다"가 뜨거나 "그래도 열기"가 없을 때

터미널 앱에서 아래 명령을 실행한 뒤 다시 연다. 내려받은 파일에 붙는 격리 표시를 지우는 명령이라, 위 릴리스 페이지에서 받은 Hood에만 쓴다. (v0.1.0은 이 방법이 필요하다.)

```sh
xattr -dr com.apple.quarantine /Applications/Hood.app
```

## Windows (x64)

1. 내려받은 `.exe`를 실행한다.
2. "Windows의 PC 보호"(SmartScreen) 창이 뜨면 **추가 정보**를 누른 뒤 **실행**을 누른다.
3. 설치 프로그램의 안내를 따른다.

## 업데이트

새 버전이 나오면 앱이 알려 준다. 누르면 받아서 서명을 확인하고 설치한 뒤 다시 시작한다. 설정에서 직접 확인할 수도 있다.

## 문제가 생기면

[GitHub Issues](https://github.com/M-Moong/hood/issues/new/choose)에 운영체제 버전, Hood 버전, 뜬 경고 문구를 적어 남긴다.
