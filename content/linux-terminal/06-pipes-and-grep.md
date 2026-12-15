---
id: pipes-basics
title: 결과 이어 붙이기
order: 6
minutes: 5
---
눈으로 한 줄씩 셀 셈이냐? 명령에게 시켜라.

## grep: 원하는 줄만 거르기

`grep 글자 파일`은 그 글자가 든 줄만 보여줍니다. 대문자와 소문자를 가립니다.

```bash
$ grep fail visitors.log
09:02 fail stranger
09:07 fail stranger
09:11 fail stranger
```

## wc -l: 줄 세기

`wc -l`은 줄 수를 셉니다. 파일 이름을 직접 주면 이름까지 함께 나옵니다.

```bash
$ wc -l visitors.log
7 visitors.log
```

## |: 앞의 결과를 뒤 명령에 넘기기

`|`(파이프)는 앞 명령의 출력을 뒤 명령의 입력으로 넘깁니다. 거른 줄만 셀 때 씁니다.

```bash
$ grep fail visitors.log | wc -l
3
```

## >: 화면 대신 파일에 담기

`>`를 붙이면 결과가 화면에 나오지 않고 파일에 저장됩니다. 파일에 있던 내용은 **덮어씁니다**. 뒤에 덧붙이려면 `>>`를 씁니다.

```bash
$ grep fail visitors.log > fails.txt
$ cat fails.txt
09:02 fail stranger
09:07 fail stranger
09:11 fail stranger
$ grep fail visitors.log | wc -l > count.txt
$ cat count.txt
3
```
