---
id: pwd-ls-cd
title: 내 위치 확인하고 이동하기
order: 2
minutes: 8
---
Linux의 파일은 **폴더**(디렉터리라고도 부릅니다) 안에 나무 모양으로 들어 있습니다. 맨 꼭대기는 `/`이고 **루트**라고 부릅니다.

## pwd: 지금 어디에 있나

```bash
$ pwd
/home/student
```

## ls: 여기에 무엇이 있나

```bash
$ ls
Documents
Downloads
```

이름이 `.`으로 시작하는 파일은 숨김 파일입니다. `-a` 옵션을 붙이면 함께 보입니다. `ls` 뒤에 폴더 이름을 적으면 그 폴더를 들여다봅니다.

```bash
$ ls -a Downloads
.
..
photo-list.txt
.whisper
```

여기서 `.`은 현재 폴더, `..`은 한 단계 위 폴더입니다.

## cd: 이동하기

```bash
$ cd Documents
$ pwd
/home/student/Documents
$ cd ..
$ pwd
/home/student
```

`cd`만 입력하면 어디에 있든 홈 폴더로 돌아갑니다.

## 절대 경로와 상대 경로

- **절대 경로**: `/`부터 시작합니다. 예: `/home/student/Documents`
- **상대 경로**: 지금 위치에서 시작합니다. 예: `Documents`. 대문자와 소문자를 가립니다.

> 직접 해 보기: `cd /`로 꼭대기에 올라가 `ls`로 둘러본 뒤, `cd`로 돌아오세요.
