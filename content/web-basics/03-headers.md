---
id: web-headers
title: 헤더
order: 3
minutes: 6
---
요청과 응답에는 본문 앞에 `이름: 값` 꼴의 줄들이 붙습니다. 이것이 **헤더**입니다. 편지 봉투에 적는 글씨라고 생각하면 됩니다.

## 서버가 적은 헤더

`-I`(대문자 i)는 본문 없이 상태 코드와 응답 헤더만 받습니다.

```bash
$ curl -I hood.lab
HTTP/1.1 200 OK
Server: hoodd/2.4
Content-Type: text/plain; charset=utf-8

```

`Server`는 서버 프로그램의 이름, `Content-Type`은 본문이 어떤 종류의 글인지입니다.

## 내가 적은 헤더

`-v`는 내가 보낸 요청까지 보여 줍니다. `>`가 보낸 줄, `<`가 받은 줄입니다.

```bash
$ curl -v hood.lab
> GET / HTTP/1.1
> Host: hood.lab
> User-Agent: curl/8.7.1
> Accept: */*
>
< HTTP/1.1 200 OK
< Server: hoodd/2.4
< Content-Type: text/plain; charset=utf-8
<
후드 카페입니다. 출석 도장은 /stamp 에서 찍습니다.
```

`User-Agent`는 "나는 이런 프로그램입니다" 하고 소개하는 줄입니다.

## 헤더 바꾸기

요청 헤더는 보내는 쪽이 정합니다. `-H '이름: 값'`으로 바꿀 수 있습니다.

```bash
$ curl -H 'User-Agent: HoodPhone' hood.lab/stamp
출석 완료! 출석 코드: HOOF-7741
```

그래서 서버는 `User-Agent` 같은 헤더만 보고 상대를 믿으면 안 됩니다.
