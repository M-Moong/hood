---
id: files-basics
title: 파일 읽고 만들고 옮기기
order: 3
minutes: 10
---
## 파일 읽기

`cat`은 파일 내용을 화면에 그대로 보여줍니다.

```bash
$ cat notes.txt
회의는 금요일 3시
```

긴 파일은 `head`로 앞부분만, `tail`로 뒷부분만 봅니다.

## 만들기

`mkdir`은 폴더를, `touch`는 빈 파일을 만듭니다.

```bash
$ mkdir practice
$ touch practice/memo.txt
$ echo "첫 메모" > practice/memo.txt
$ cat practice/memo.txt
첫 메모
```

`>`는 파일 내용을 **덮어씁니다**. 뒤에 덧붙이려면 `>>`를 씁니다.

## 복사하고 옮기기

`cp`는 복사, `mv`는 이동하거나 이름을 바꿉니다.

```bash
$ cp practice/memo.txt practice/memo.bak
$ mv practice/memo.bak practice/old.txt
```

## 지우기 (주의)

```bash
$ rm practice/old.txt
```

`rm`으로 지운 파일은 **휴지통에 가지 않습니다**. 실행 전에 `ls`로 대상을 확인하는 습관을 들이세요. `rm -r`은 폴더 안의 모든 것을 지우므로 특히 조심합니다.
