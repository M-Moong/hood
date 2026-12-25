---
id: find-files
title: 파일 찾기 (find)
order: 8
minutes: 6
---
`ls`는 지금 폴더만 보여 줍니다. `find`는 **시작 폴더 아래를 전부**, 숨김 폴더까지 훑습니다. `find 시작폴더 조건…` 순서로 씁니다.

```bash
$ find /srv/shop -name '*.ini'
/srv/shop/app/conf/settings.ini
$ find /srv/shop -type d -name conf
/srv/shop/app/conf
```

`*`가 든 이름은 **따옴표**로 감싸야 셸이 먼저 풀어 버리지 않습니다. `-type f`는 파일, `-type d`는 폴더입니다.

## 크기와 권한

- `-size +1k` 1KiB보다 큰 것. 크기를 KiB로 올림해 세므로 `-size -1k`는 **빈 파일만** 나옵니다. 1KiB보다 작은 것은 `-size -1024c`
- `-perm -o+w` 다른 사람(others)에게 쓰기 권한이 **들어 있는** 것
- `-user 이름` 주인이 그 사람인 것

조건을 여러 개 이어 적으면 **모두** 맞는 것만 나옵니다.

```bash
$ find /srv/shop -type f -perm -u+x
/srv/shop/deploy/run.sh
```

## 왜 알아야 하나

서버에 들어온 공격자가 가장 먼저 하는 일 중 하나가 키, 설정, 백업 파일 찾기입니다(MITRE ATT&CK의 파일·폴더 탐색, T1083).

- **탐지**: 웹·서비스 계정이 갑자기 넓은 범위를 훑는 명령
- **방어**: 비밀 파일은 `600`, 웹으로 열리는 폴더 밖에 두기, 주기적으로 내가 먼저 `find`로 점검하기

내 것이 아닌 컴퓨터를 허락 없이 뒤지는 것은 불법입니다.
