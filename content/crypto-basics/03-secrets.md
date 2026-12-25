---
id: crypto-secrets
title: 남아 있는 비밀 찾기
order: 3
minutes: 6
---
비밀은 코드보다 주변에 남습니다. `.env`, 설정 백업, 배포 기록, 옛 폴더입니다.

```bash
$ grep -r PASSWORD app
app/.env:DB_PASSWORD=cookie-jar-9
app/server.py:db_password = os.environ["DB_PASSWORD"]
$ grep -r Bearer app/logs
app/logs/deploy.log:[12/08 21:01] curl -H "Authorization: Bearer hk_live_5Zt9Qm" https://deploy.hood.lab/start
```

코드 저장소라면 git 기록도 봅니다. 지운 파일도 git 기록에는 남습니다.

`-r`은 하위 폴더와 점(.)으로 시작하는 파일까지 뒤집니다. 명령을 통째로 기록하면 명령에 붙인 비밀도 기록됩니다.

## 탐지

저장소와 배포 폴더를 주기적으로 훑고, 비밀 파일을 누가 언제 읽었는지 기록합니다.

## 방어

- 비밀은 저장소 밖의 **비밀 관리 도구**로 넣습니다. 환경 변수는 차선입니다. 로그나 오류 덤프로 샐 수 있습니다.
- 비밀 파일은 `chmod 600`으로 좁히고, 옛 백업은 지웁니다.
- **한 번 샌 값은 지우는 것으로 끝나지 않습니다. 새 값으로 바꿉니다.**
