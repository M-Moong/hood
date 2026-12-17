---
id: permissions-change
title: chmod로 권한 바꾸기
order: 5
minutes: 10
---
`chmod`는 파일 권한을 바꾸는 명령입니다. 파일의 소유자(또는 관리자)만 바꿀 수 있습니다.

## 기호 방식

대상(`u` 소유자, `g` 그룹, `o` 그 외, `a` 모두)에 `+`로 더하고 `-`로 뺍니다.

```bash
$ chmod u+x hello.sh
$ chmod o-w plan.txt
$ ls -l
total 12
-rwxr--r-- 1 rookie rookie 11 Dec  9 09:00 hello.sh
-rw-rw-r-- 1 rookie rookie 30 Dec  9 09:00 plan.txt
-rw-r--r-- 1 rookie rookie 26 Dec  9 09:00 secret.txt
```

첫 줄은 소유자에게 실행 권한을 더하고, 둘째 줄은 그 외 사용자의 쓰기 권한을 뺍니다. `ls -l`로 바뀐 결과를 확인합니다.

실제 Linux에서는 실행 권한이 있는 스크립트를 `./hello.sh`로 돌리지만, 여기선 안 됩니다. 권한만 바꿔 봅니다.

## 숫자 방식

`r=4`, `w=2`, `x=1`을 더해 소유자·그룹·그 외 순서로 세 자리를 씁니다.

```text
7 = rwx    6 = rw-    5 = r-x    4 = r--    0 = ---
```

```bash
$ chmod 600 secret.txt
$ chmod 755 hello.sh
$ ls -l
total 12
-rwxr-xr-x 1 rookie rookie 11 Dec  9 09:00 hello.sh
-rw-rw-r-- 1 rookie rookie 30 Dec  9 09:00 plan.txt
-rw------- 1 rookie rookie 26 Dec  9 09:00 secret.txt
```

`600`은 소유자만 읽고 쓰기, `755`는 소유자는 전부에 나머지는 읽기·실행입니다.

## 보안 습관

- `chmod 777`은 **누구나** 읽고 고치고 실행할 수 있게 만듭니다. 문제를 급히 해결하려고 쓰지 마세요.
- 필요한 사람에게 필요한 권한만 주는 것을 **최소 권한 원칙**이라고 합니다.

## 확인 문제

비밀번호를 적어 둔 파일을 나만 읽을 수 있게 하려면? `chmod 400 파일이름`입니다. 수정도 해야 한다면 `600`을 씁니다.
