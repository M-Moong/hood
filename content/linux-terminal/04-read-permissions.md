---
id: permissions-read
title: 파일 권한 읽기
order: 4
minutes: 8
---
Linux는 파일마다 **누가 무엇을 할 수 있는지** 정해 둡니다. `ls -l`로 확인합니다.

```bash
$ ls -l
drwxr-xr-x 2 student student 4096 Dec  1 10:00 practice
-rw-r----- 1 student staff     21 Dec  1 10:05 notes.txt
```

## 첫 10글자 해석

`-rw-r-----`를 네 부분으로 끊어 읽습니다.

```text
-     rw-      r--     ---
종류  소유자   그룹    그 외
```

- 종류: `-`는 일반 파일, `d`는 폴더
- `r`: 읽기, `w`: 쓰기, `x`: 실행, `-`: 그 권한 없음

따라서 `notes.txt`는 소유자 `student`가 읽고 쓸 수 있고, `staff` 그룹은 읽기만 가능하며, 그 외 사용자는 아무것도 할 수 없습니다.

## 폴더의 권한은 뜻이 조금 다릅니다

- `r`: 안의 이름 목록 보기
- `w`: 안에 파일 만들기·지우기 (`x`도 있어야 합니다)
- `x`: 들어가기(`cd`)와 안의 파일에 접근하기

## 권한이 없으면

```bash
$ ls -l master.key
-rw------- 1 root student 14 Dec  1 10:00 master.key
$ cat master.key
cat: master.key: Permission denied
```

`master.key`는 주인인 `root`만 읽을 수 있어 `student`는 거절당합니다.

`Permission denied`는 고장이 아니라 보호 장치가 제대로 동작한 것입니다.
