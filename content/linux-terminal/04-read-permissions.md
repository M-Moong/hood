---
id: permissions-read
title: 파일 권한 읽기
order: 4
minutes: 8
---
Linux는 파일마다 **누가 무엇을 할 수 있는지** 정해 둡니다. `ls -l`로 확인합니다.

```bash
$ ls -l share
-rw------- 1 student student 37 Dec  9 09:00 diary.txt
-rw------- 1 root    root    16 Dec  9 09:00 master.key
-rw-r--r-- 1 student student 32 Dec  9 09:00 menu.txt
-rw-rw-rw- 1 student student 30 Dec  9 09:00 plan.txt
```

## 첫 10글자 해석

`diary.txt`의 `-rw-------`를 네 부분으로 끊어 읽습니다.

```text
-     rw-      ---     ---
종류  소유자   그룹    그 외
```

- 종류: `-`는 일반 파일, `d`는 폴더
- `r`: 읽기, `w`: 쓰기, `x`: 실행, `-`: 그 권한 없음

따라서 `diary.txt`는 소유자 `student`만 읽고 쓸 수 있고, 그룹과 그 외 사용자는 아무것도 할 수 없습니다.

소유자 이름 뒤의 두 칸은 그룹 이름과 파일 크기(바이트), 그 뒤는 날짜와 파일 이름입니다. 실습의 날짜는 모두 똑같이 표시됩니다.

## 폴더의 권한은 뜻이 조금 다릅니다

- `r`: 안의 이름 목록 보기
- `w`: 안에 파일 만들기·지우기 (`x`도 있어야 합니다)
- `x`: 들어가기(`cd`)와 안의 파일에 접근하기

## 권한이 없으면

```bash
$ cat share/master.key
cat: share/master.key: Permission denied
  → 권한이 없어요. ls -l로 파일의 권한을 확인해 보세요.
```

`master.key`는 주인인 `root`만 읽을 수 있어 `student`는 거절당합니다.

`Permission denied`는 고장이 아니라 보호 장치가 제대로 동작한 것입니다.
