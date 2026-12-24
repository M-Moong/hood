---
id: files-basics
title: 파일 읽고 만들고 옮기기
order: 3
minutes: 10
---
## 만들기

`mkdir`은 폴더를, `touch`는 빈 파일을 만듭니다.

```bash
$ mkdir practice
$ touch practice/memo.txt
```

## 쓰고 읽기

`echo`가 낼 글자를 `>`로 파일에 담고, `cat`으로 파일 내용을 봅니다.

```bash
$ echo "첫 메모" > practice/memo.txt
$ echo "둘째 메모" >> practice/memo.txt
$ cat practice/memo.txt
첫 메모
둘째 메모
```

`>`는 파일 내용을 **덮어씁니다**. 뒤에 덧붙이려면 `>>`를 씁니다.

긴 파일은 `head`로 앞부분만, `tail`로 뒷부분만 봅니다. `-n 1`은 한 줄만 보라는 뜻입니다.

```bash
$ head -n 1 practice/memo.txt
첫 메모
$ tail -n 1 practice/memo.txt
둘째 메모
```

`less`는 긴 파일을 화면 전체로 열어 한 화면씩 보여 주고, `q`로 나옵니다. 파일을 고칠 때는 편집기 `nano`를 씁니다. `Ctrl+O`와 `Enter`로 저장하고 `Ctrl+X`로 나옵니다.

## 복사하고 옮기기

`cp`는 복사, `mv`는 이동하거나 이름을 바꿉니다.

```bash
$ cp practice/memo.txt practice/memo.bak
$ mv practice/memo.bak practice/old.txt
$ ls practice
memo.txt  old.txt
```
