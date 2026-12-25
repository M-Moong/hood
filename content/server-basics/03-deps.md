---
id: server-deps
title: 낡은 부품 점검
order: 3
minutes: 6
---
서버는 남이 만든 부품(라이브러리, 도구) 위에서 돕니다. 부품에 구멍이 있으면 내 코드가 멀쩡해도 뚫립니다.

## 밖에서 보이는 버전

```bash
$ nmap -sV -p 8080 web
Starting Nmap 7.94 ( https://nmap.org ) at 2026-12-09 09:00 KST
Nmap scan report for web (10.30.0.20)
Host is up (0.00044s latency).
PORT     STATE SERVICE  VERSION
8080/tcp open  http-alt CafeAdmin 1.2.0

Service detection performed. Please report any incorrect results at https://nmap.org/submit/ .
Nmap done: 1 IP address (1 host up) scanned in 5.03 seconds
```

공격자도 똑같이 볼 수 있습니다.

## 설치 목록과 공지 견주기

```bash
$ cat deps.txt
beanweb 2.1.0
imgkit 4.2.1
yamlite 5.3.0
reqlet 2.9.0
logpipe 1.4.2
$ grep imgkit advisories.txt
HOOD-26-01  imgkit    4.3.0  사진을 열면 명령이 실행됨
```

공지는 "이 버전보다 낮으면 위험"으로 읽습니다. 이름이 올라 있어도 내 버전이 그 이상이면 이미 고친 것입니다. 버전은 점으로 나눈 숫자를 앞에서부터 견줍니다. `2.10`은 `2.9`보다 **높습니다**.

Ubuntu·Debian 같은 배포판은 버전 번호를 그대로 두고 구멍만 고치기도 합니다(백포트). 배너로 본 버전은 **의심 단서**이고, 진짜 고쳐졌는지는 패키지 관리자나 배포판 공지로 확인합니다.

## 고치기

고친 버전을 설치 목록에 적어야 다음에 설치할 때도 낡은 것이 돌아오지 않습니다.

## 탐지와 방어

설치 목록을 취약 공지와 자동으로 견주는 도구를 정기적으로 돌립니다. 쓰지 않는 부품은 지웁니다. 이 실습의 공지와 부품 이름은 지어낸 것입니다.
