---
id: log-sort-uniq
title: sort, uniq, cut으로 순위 매기기
order: 6
minutes: 5
---
`grep`과 `wc -l`은 하나를 골라 셉니다. **모든 값의 횟수**를 한 번에 보려면 칸을 오리고, 줄을 세우고, 합쳐 셉니다.

예시는 홈 폴더의 작은 파일 `snack.txt`(요일, 간식, 개수)입니다.

## cut: 칸 오려 내기

`-d' '`는 빈칸으로 칸을 나누고, `-f2`는 둘째 칸만 남깁니다.

```bash
$ cut -d' ' -f2 snack.txt
사과
귤
사과
감
사과
```

## sort와 uniq: 세우고 합치기

`uniq`는 **이어진** 같은 줄만 합칩니다. 그래서 `sort`로 먼저 모읍니다. `-c`는 몇 번이었는지 셉니다.

```bash
$ cut -d' ' -f2 snack.txt | sort | uniq -c
      1 감
      1 귤
      3 사과
```

## sort -rn: 많은 것부터

`-n`은 숫자 크기순, `-r`은 거꾸로입니다.

```bash
$ cut -d' ' -f2 snack.txt | sort | uniq -c | sort -rn
      3 사과
      1 귤
      1 감
```

## 정리

- `cut -d' ' -f1`: 첫째 칸 오리기
- `sort | uniq -c`: 값마다 횟수 세기
- `| sort -rn`: 많은 것부터 순위
