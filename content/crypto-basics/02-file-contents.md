---
id: crypto-file-contents
title: 파일 속 글 들여다보기
order: 2
minutes: 6
---
확장자는 이름의 일부일 뿐입니다. 종류는 **내용**으로 봅니다.

```bash
$ file usb/receipt.jpg usb/player.bin
usb/receipt.jpg: Unicode text, UTF-8 text
usb/player.bin:  data
$ strings usb/player.bin | grep license
license_key=HK-7Q2-LUNA
```

`file`이 `data`라고 하면 글이 아닌 파일입니다. 그래도 그 안에 적어 넣은 글은 남아 있어서 `strings`로 뽑힙니다. 16진수로 직접 보려면 `xxd 파일`을 씁니다.

## 탐지

배포하는 프로그램에 `strings`를 돌려 키·주소·비밀번호가 박혔는지 확인합니다.

## 방어

- 키는 프로그램에 넣지 않고 실행할 때 안전한 곳에서 읽습니다.
- 사진은 올리기 전에 촬영 위치 같은 정보를 지웁니다. 카메라가 넣는 위치는 대개 이진수라 `strings`로는 안 보입니다. `exiftool` 같은 전용 도구로 확인합니다.

허락 없이 남의 파일·기기를 뒤지는 것은 불법입니다.
