---
id: shell-loops
title: 반복과 명령 치환
order: 9
minutes: 7
---
같은 일을 파일마다 되풀이할 때는 `for`를 씁니다. `for 이름 in 목록; do 할 일; done` 꼴이고, 할 일 안의 `$이름`이 목록의 값으로 하나씩 바뀝니다.

```bash
$ for n in 1 2 3; do echo "box$n"; done
box1
box2
box3
```

목록 자리에 `keys/*.txt`처럼 적으면 맞는 파일 이름이 모두 들어갑니다.

## $( ): 결과를 끼워 넣기

`$(명령)`은 그 자리에 **명령의 출력**을 넣습니다.

```bash
$ echo "trash.list has $(wc -l < trash.list) lines"
trash.list has 6 lines
```

## xargs: 입력을 인자로

`rm`처럼 파이프의 글을 읽지 않는 명령에는 `xargs`가 입력 줄들을 **인자**로 바꿔 넘깁니다.

```bash
$ head -n 2 trash.list | xargs echo
keys/key03.txt keys/key11.txt
```

지우기 전에 `xargs echo`로 무엇이 넘어가는지 먼저 보는 습관이 좋습니다.

## 공격에서의 반복

비밀번호나 번호를 수백 개 넣어 보는 공격은 결국 반복문입니다.

- **탐지**: 짧은 시간에 몰리는 같은 모양의 요청
- **방어**: 시도 횟수 제한, 지연, 잠금

허락받지 않은 곳에 반복 요청을 보내는 것은 불법입니다.
