---
id: log-brute-force
title: 무차별 대입 공격의 흔적
order: 5
minutes: 8
---
**무차별 대입(brute force)** 은 비밀번호를 수없이 바꿔 가며 로그인을 반복 시도하는 공격입니다. 사람이 손으로 치지 않고 **프로그램**이 자동으로 합니다. 그래서 로그에 특징적인 모양이 남습니다.

## 로그에 어떻게 보이나

연습용 예시입니다(실습 로그와는 다른 값입니다).

```text
Dec  9 10:00:01 hood-server sshd[3001]: Failed password for root from 198.51.100.200 port 41000 ssh2
Dec  9 10:00:04 hood-server sshd[3005]: Invalid user admin from 198.51.100.200 port 41002
Dec  9 10:00:05 hood-server sshd[3008]: Failed password for invalid user admin from 198.51.100.200 port 41002 ssh2
Dec  9 10:00:09 hood-server sshd[3011]: Failed password for root from 198.51.100.200 port 41004 ssh2
```

의심 신호는 세 가지입니다.

1. **같은 IP**에서 `Failed password`가 연달아 나온다.
2. **간격이 몇 초**로 일정하다. 사람의 속도가 아니다.
3. `root`, `admin`, `test` 같은 **흔한 계정 이름**을 돌려 가며 시도한다. `Invalid user`가 섞여 나오는 이유입니다.

## 정상적인 실패와 구별하기

비밀번호를 한두 번 틀리는 것은 흔합니다. 판단 기준은 **횟수와 몰림**입니다.

- 한 IP에서 몇 번 실패한 뒤 성공 → 대개 오타
- 한 IP에서 짧은 시간에 수십 번 실패 → 자동화된 시도 가능성이 큼

## 가장 중요한 질문: 들어왔나?

실패가 많았다는 사실보다 **결국 성공했는가**가 더 중요합니다. 같은 IP를 성공 기록에서도 확인합니다.

```bash
$ grep Accepted /var/log/auth.log | grep 198.51.100.23
Dec  9 12:40:31 hood-server sshd[1442]: Accepted password for student from 198.51.100.23 port 44020 ssh2
```

결과가 있으면 그 IP가 **실제로 로그인에 성공**한 것입니다. `for` 뒤의 계정이 뚫린 계정입니다. 결과가 없으면 막아 낸 것입니다.

## 조사 순서 정리

1. `head`/`tail`로 로그 모양을 익힌다.
2. `grep Failed`로 실패 줄만 거른다.
3. IP 주소를 보며 한쪽에 몰렸는지 본다. `grep IP | wc -l`로 개수를 비교한다.
4. 의심 IP가 `Accepted`에도 나오는지 확인한다.

## 실제 대응은?

이 과정은 **읽고 알아내는 것**까지 다룹니다. 실제 서버라면 비밀번호 변경, 해당 IP 차단, 접속 방식 점검 등을 이어서 합니다. 확인 없이 계정을 지우거나 다른 사람 서버를 조사하는 일은 하지 않습니다. **내가 관리하는 서버의 로그만** 봅니다.
