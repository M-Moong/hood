---
id: web-hidden-paths
title: 숨겨진 경로
order: 4
minutes: 5
---
서버는 경로를 아는 사람에게 페이지를 줍니다. **링크가 걸려 있는지는 상관없습니다.**

## 화면에 안 보이는 글

브라우저는 HTML의 `<!-- -->` 사이(주석)를 화면에 그리지 않습니다. 하지만 응답에는 그대로 들어 있습니다.

```bash
$ curl hood.lab
<html>
  <h1>후드 카페</h1>
  <p>커피와 케이크를 팝니다.</p>
  <!-- TODO: 손님이 보기 전에 /test-kitchen 페이지 지울 것 -->
</html>
```

## robots.txt

`/robots.txt`는 검색 로봇에게 "이 경로는 들르지 마" 하고 부탁하는 파일입니다. 누구나 읽을 수 있습니다.

```bash
$ curl hood.lab/robots.txt
User-agent: *
Disallow: /backstage
$ curl hood.lab/backstage
직원 창고
근무표는 /backstage/schedule
```

`Disallow`는 부탁일 뿐 자물쇠가 아닙니다. 숨기려고 적은 경로가 오히려 안내문이 됩니다.

## 막으려면

경로를 숨기는 것은 보호가 아닙니다. 보여 주면 안 되는 페이지는 서버가 **누구인지 확인하고** 아니면 `401`이나 `403`으로 거절해야 합니다.
