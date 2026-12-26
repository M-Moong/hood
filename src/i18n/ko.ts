// UI 문자열 리소스(한국어). 명령어·도구 이름은 원문 유지.
const mod = /Mac/.test(navigator.userAgent) ? "Cmd" : "Ctrl";

type Rows = [command: string, meaning: string, options?: [flag: string, meaning: string][]][];
/**
 * 실습 터미널 명령: 챕터 id → 용도 → [명령, 뜻, 옵션 뜻]. 미션 화면과 홈이 함께 쓴다.
 * 옵션은 엔진의 help_of가 적은 것만(commands.test.ts가 대조한다).
 */
const commands: Record<
  "terminal" | "logs" | "web" | "sqli" | "network" | "crypto" | "auth" | "server" | "foothold",
  Record<string, Rows>
> = {
  terminal: {
    "길 찾기": [
      ["pwd", "지금 있는 폴더"],
      [
        "ls [-l -a -t]",
        "파일 목록",
        [
          ["-l", "자세히"],
          ["-a", "숨김 파일까지"],
          ["-t", "시간순"],
        ],
      ],
      ["cd 폴더", "폴더 이동"],
      ["find 폴더 -name '*.txt'", "조건에 맞는 파일 찾기"],
      ["tree [-L 2]", "폴더 속 모양", [["-L", "N단계까지"]]],
      ["basename / dirname 경로", "경로에서 이름만, 폴더만"],
      ["which / type 명령", "그 명령이 무엇인지"],
    ],
    "파일 다루기": [
      ["cat 파일", "파일 내용 보기"],
      ["less / more 파일", "파일을 한 화면씩 보기(q로 나가기)"],
      ["nano 파일", "편집기(저장 Ctrl+O, 나가기 Ctrl+X)"],
      ["echo 글자", "글자 출력"],
      ["printf 형식 값", "형식대로 출력"],
      ["mkdir [-p] 폴더", "폴더 만들기", [["-p", "중간 폴더까지"]]],
      ["rmdir 폴더", "빈 폴더 지우기"],
      ["touch 파일", "빈 파일 만들기"],
      ["mv 원본 대상", "옮기기·이름 바꾸기"],
      ["cp [-r] 원본 대상", "복사", [["-r", "폴더째"]]],
      [
        "rm [-r] 대상",
        "삭제(되돌릴 수 없음)",
        [
          ["-r", "폴더째"],
          ["-f", "없어도 조용히"],
        ],
      ],
      ["ln -s 원본 링크", "심볼릭 링크 만들기"],
      ["file / stat 파일", "파일 종류, 자세한 정보"],
      [
        "du [-sh] / df [-h]",
        "폴더 크기, 디스크(가짜)",
        [
          ["-s", "합계만"],
          ["-h", "K·M으로"],
        ],
      ],
      ["base64 [-d] / xxd", "base64로 바꾸기·풀기, 16진수", [["-d", "되돌리기"]]],
      ["md5sum / sha256sum 파일", "해시값"],
    ],
    "권한과 나": [
      ["chmod 모드 파일", "권한 바꾸기"],
      ["sudo 명령", "그대로 실행 (권한은 안 올라감)"],
      ["whoami, id", "나는 누구인가"],
      ["ps [aux]", "프로세스 목록(가짜)"],
      ["date", "hoodlab의 시각(고정)"],
    ],
    "잇기와 도움": [
      ["history, clear, help", "기록·화면 지우기·도움말"],
      ["man 명령", "명령 설명 보기"],
      ["명령 --help", "쓸 수 있는 옵션 보기"],
      ["a | b", "a의 출력을 b에 넘기기"],
      ["tee [-a] 파일", "화면에 보이면서 파일에도 저장", [["-a", "이어 쓰기"]]],
      ["xargs 명령", "넘겨받은 낱말을 명령의 인자로"],
      ["> 파일, >> 파일", "저장, 이어 쓰기"],
      ["2> 파일, < 파일", "오류 저장, 파일에서 읽기"],
      ["*, ?, [abc], {1..5}", "여러 파일 이름 한 번에"],
      ["a && b, a || b, a ; b", "이어서 실행(성공하면, 실패하면, 차례로)"],
      ["x=값, $x, $(명령)", "변수와 명령 결과 끼워 넣기"],
      ["export 이름=값", "환경 변수로 만들기"],
      ["env / printenv / unset 이름", "환경 변수 보기, 변수 지우기"],
      ["alias ll='ls -l' / unalias ll", "별명 만들기, 지우기"],
      ["seq 1 5", "숫자를 차례로"],
      ["for/while … do …; done", "반복(until도)"],
      ["if/case … fi", "조건에 따라 하기"],
      ["$(( 3 + 4 )), ${x:-기본값}", "계산, 값 다듬기"],
      ["<< EOF, ( … ), f() { …; }", "여러 줄 입력, 묶기, 함수"],
      ["test 조건, [ 조건 ]", "조건이 맞으면 성공"],
      ["true, false", "그냥 성공, 그냥 실패"],
      ["!!, ↑", "직전 명령 다시 쓰기"],
    ],
  },
  logs: {
    찾기: [
      [
        "grep [-i -v -n -E] 패턴 파일",
        "패턴(정규식)에 맞는 줄 찾기",
        [
          ["-i", "대소문자 무시"],
          ["-v", "안 맞는 줄"],
          ["-n", "줄 번호"],
          ["-E", "확장 정규식"],
        ],
      ],
      ["head / tail [-n N]", "앞쪽·뒤쪽 줄", [["-n", "N줄"]]],
      ["nl / tac / rev 파일", "줄 번호, 줄 거꾸로, 글자 거꾸로"],
      ["strings 파일", "읽을 수 있는 글자만"],
      ["diff [-u] 파일 파일", "두 파일의 다른 줄", [["-u", "앞뒤 줄과 함께"]]],
    ],
    "세고 정리하기": [
      [
        "wc [-l -w -c]",
        "줄·단어 세기",
        [
          ["-l", "줄"],
          ["-w", "낱말"],
          ["-c", "바이트"],
        ],
      ],
      [
        "sort [-r -n -u -k -t]",
        "줄 정렬",
        [
          ["-r", "거꾸로"],
          ["-n", "숫자"],
          ["-u", "겹치는 줄 빼기"],
          ["-k", "기준 칸"],
          ["-t", "칸 구분자"],
        ],
      ],
      [
        "uniq [-c -d -u]",
        "이어진 같은 줄 합치기",
        [
          ["-c", "몇 번인지"],
          ["-d", "겹친 줄만"],
          ["-u", "안 겹친 줄만"],
        ],
      ],
      [
        "cut -f 번호 [-d 글자] / -c 범위",
        "칸·글자 골라내기",
        [
          ["-f", "칸"],
          ["-d", "구분자"],
          ["-c", "글자"],
        ],
      ],
      ["awk '{print $1}' 파일", "칸 뽑기, 조건, 합계"],
      ["sed 's/옛글/새글/g' 파일", "글 바꾸기, 줄 고르기"],
      ["tr a-z A-Z", "글자 바꾸기·지우기"],
    ],
  },
  web: {
    "응답 보기": [
      ["curl 주소", "페이지 받기"],
      ["curl -i / -I 주소", "상태 코드·응답 헤더 보기"],
      ["curl -v 주소", "보낸 요청까지 보기"],
    ],
    "요청 바꾸기": [
      ["curl -H '이름: 값'", "요청 헤더 바꾸기"],
      ["curl -d '이름=값'", "폼 값을 POST로 보내기"],
      ["curl -b '이름=값'", "쿠키 붙이기"],
      ["curl -G --data-urlencode q=값", "빈칸이 든 검색어를 주소에 붙이기"],
      ["curl -L / -o 파일", "옮긴 주소 따라가기, 저장"],
      ["curl -c 파일 / -b 파일", "받은 쿠키 저장, 보내기"],
    ],
  },
  sqli: {
    "DB에 묻기": [
      ["sqlite3 파일 .tables", "표 이름 보기"],
      ['sqlite3 파일 "SELECT …"', "DB에 묻기(ORDER BY, LIMIT, COUNT도)"],
      ["sqlite3 -column 파일 …", "표처럼 줄 맞춰 보기"],
    ],
    "웹으로 찔러 보기": [
      ["curl 주소", "페이지 받기"],
      ["curl -i 주소", "상태 코드·응답 헤더 보기"],
      ["curl -d '이름=값'", "폼 값을 POST로 보내기"],
      ["curl -b '이름=값'", "쿠키 붙이기"],
      ["curl -G --data-urlencode q=값", "빈칸이 든 검색어를 주소에 붙이기"],
    ],
  },
  network: {
    "내부망 살피기": [
      ["ip addr [-br]", "내 주소와 대역 (ip a)", [["-br", "한 줄씩 짧게"]]],
      ["ping -c 3 호스트", "응답하는지, 얼마나 빠른지", [["-c", "보낼 횟수"]]],
      ["getent hosts 이름", "이름이 어떤 주소인지 (/etc/hosts)"],
      ["nc 호스트 포트", "접속해서 배너 읽기 (echo 글 | nc …로 한 줄 보내기)"],
      [
        "nc -zv 호스트 포트",
        "포트가 열려 있는지만 확인",
        [
          ["-z", "접속만 확인"],
          ["-v", "결과 설명"],
        ],
      ],
      [
        "ss -tlnp",
        "내 컴퓨터가 듣고 있는 포트와 프로그램",
        [
          ["-t", "TCP"],
          ["-l", "듣는 것만"],
          ["-n", "숫자로"],
          ["-p", "프로그램"],
        ],
      ],
      ["nmap -sn 대역", "살아 있는 호스트 찾기"],
      [
        "nmap [-p 포트] [-sV] 호스트",
        "열린 포트와 서비스 버전 찾기",
        [
          ["-p", "검사할 포트"],
          ["-sV", "서비스 버전"],
        ],
      ],
    ],
  },
  crypto: {
    "숨긴 것 꺼내기": [
      ["grep -r 글 폴더", "폴더 속 모든 파일에서 찾기", [["-r", "하위 폴더까지"]]],
      ["xxd -r -p", "16진수를 글로 되돌리기"],
      ["tr 'A-Za-z' 'N-ZA-Mn-za-m'", "rot13 풀기(13칸 밀기)"],
      ["echo -n 글 | base64", "끝 줄바꿈 없이 base64로"],
    ],
  },
  auth: {
    "로그인 점검": [
      ['curl -s -d "id=$n&pw=x" 주소', "for와 함께 아이디만 바꿔 보내기"],
      ["curl -w '%{http_code}' 주소", "상태 코드 보기(본문은 -o로 버림)"],
    ],
  },
  server: {
    "심어 둔 것 찾기": [
      ["grep -rl 글 폴더", "그 글이 든 파일 이름 찾기"],
      ["nmap -sV -p 포트 호스트", "그 포트의 서비스 버전 묻기"],
    ],
  },
  foothold: {
    "남은 문 찾기": [
      ["find 폴더 -perm -o+w", "누구나 고칠 수 있는 것 찾기"],
      ["ls -ld 폴더", "폴더 자체의 권한 보기"],
      ["awk -F: '$3 == 0' 파일", "uid가 0인 계정 찾기"],
    ],
  },
};

export const ko = {
  appName: "Hood",
  nav: {
    home: "홈",
    missions: "미션",
    codex: "개념 도감",
    commands: "명령어",
    settings: "설정",
  },
  navShort: { home: "홈", missions: "미션", codex: "도감", commands: "명령어", settings: "설정" },
  common: {
    loading: "불러오는 중…",
    loadError: "불러오지 못했어요.",
    retry: "다시 시도",
    minutes: (n: number) => `약 ${n}분`,
  },
  home: {
    tagline: "터미널에 직접 명령을 치면서 배우는 해킹",
    /** 악당 말투의 HoodMan 등급(다른 말투는 tones.ts). 순서는 lib/missions.ts의 rank(): 처음, 시작함, 보스 1·2·3개, 전부. */
    hoodman: ["애송이", "애송이", "풋내기", "수습", "조수", "해커"],
    daily: {
      title: "오늘의 한 문제",
      ask: "이 명령을 치면 뭐가 나올까?",
      right: "정답",
      wrong: "오답",
    },
    steps: {
      terminal: {
        title: "터미널을 다룬다",
        text: "마우스 없이 파일을 찾고, 만들고, 옮긴다. 권한 글자를 읽고 남이 못 열게 잠근다.",
      },
      logs: {
        title: "기록에서 흔적을 찾는다",
        text: "접속 기록에서 필요한 칸만 오려 세고 줄 세운다. 가장 많이 두드린 주소가 맨 위로 올라온다.",
      },
      network: {
        title: "내부망에서 서버와 열린 문을 찾는다",
        text: "살아 있는 서버를 찾고 열린 포트에 붙어 무슨 서비스인지 알아낸다.",
      },
      web: {
        title: "웹이 주고받는 것을 읽고 바꾼다",
        text: "브라우저 뒤에서 오가는 요청을 직접 보낸다. 내가 들고 있는 쿠키를 고치면 서버의 대답이 달라진다.",
      },
      sql: {
        title: "입력이 명령이 되는 순간을 알고 막는다",
        text: "입력한 글이 DB 문장에 그대로 붙으면 따옴표 하나로 뜻이 바뀐다. 값을 따로 보내면 막힌다.",
      },
      crypto: {
        title: "숨긴 척한 것을 꺼낸다",
        text: "인코딩, 해시, 암호화를 가른다. 파일과 배포 폴더에 남은 비밀을 찾고 손님이 고치는 토큰을 읽는다.",
      },
      auth: {
        title: "로그인의 빈틈을 찾고 막는다",
        text: "있는 계정을 가려내고, 흔한 비밀번호와 건너뛰는 2단계를 시험한 뒤 어떻게 막는지 본다.",
      },
      server: {
        title: "서버에 심어 둔 것을 찾는다",
        text: "웹 폴더의 웹셸을 골라내고, 서버가 대신 여는 주소와 낡은 부품이 왜 위험한지 따져 본다.",
      },
      foothold: {
        title: "다시 들어올 문을 찾아 보고한다",
        text: "낮은 권한으로 둘러보고, 예약 작업과 몰래 만든 계정, 바뀐 파일을 찾아 증거를 남긴다.",
      },
    },
    safety: "모든 실습은 앱 안의 시뮬레이션이에요. 외부 네트워크와 실제 파일에는 접근하지 않아요.",
    resume: "이어하기",
    allDone: "열린 미션을 모두 마쳤어요.",
  },
  commandPage: {
    note: "따로 표시가 없는 명령은 모든 미션에서 돼요.",
    sheet: {
      search: "명령 검색",
      placeholder: "명령이나 뜻으로 찾기 (예: 삭제, grep)",
      count: (n: number) => `${n}개`,
      none: "맞는 명령이 없어요.",
      output: (n: number) => `출력 ${n}줄`,
    },
    groups: [
      { title: "길 찾기", chapter: "Terminal", rows: commands.terminal["길 찾기"]! },
      { title: "파일", chapter: "Terminal", rows: commands.terminal["파일 다루기"]! },
      {
        title: "글자 찾고 정리하기",
        chapter: "Log",
        rows: [...commands.logs["찾기"]!, ...commands.logs["세고 정리하기"]!],
      },
      { title: "권한과 나", chapter: "Terminal", rows: commands.terminal["권한과 나"]! },
      { title: "잇기와 도움", chapter: "Terminal", rows: commands.terminal["잇기와 도움"]! },
      {
        title: "웹",
        chapter: "Web",
        only: "웹이 있는 미션에서",
        rows: [...commands.web["응답 보기"]!, ...commands.web["요청 바꾸기"]!],
      },
      {
        title: "DB",
        chapter: "SQL",
        only: "DB가 있는 미션에서",
        rows: commands.sqli["DB에 묻기"]!,
      },
      {
        title: "내부망",
        chapter: "Network",
        only: "내부망이 있는 미션에서",
        rows: commands.network["내부망 살피기"]!,
      },
      { title: "숨긴 것 꺼내기", chapter: "Crypto", rows: commands.crypto["숨긴 것 꺼내기"]! },
      {
        title: "로그인 점검",
        chapter: "Auth",
        only: "웹이 있는 미션에서",
        rows: commands.auth["로그인 점검"]!,
      },
      { title: "심어 둔 것 찾기", chapter: "Server", rows: commands.server["심어 둔 것 찾기"]! },
      { title: "남은 문 찾기", chapter: "Foothold", rows: commands.foothold["남은 문 찾기"]! },
    ],
  },
  intro: {
    lines: [
      "후훗, 겁도 없이 내 연구실에 들어온 애송이가 있군.",
      "나는 HoodMan. 설명은 길게 안 한다. 터미널에서 직접 해라.",
      "실습은 전부 가짜 컴퓨터다. 마음껏 망가뜨려 봐라.",
    ],
    start: "첫 미션 시작",
  },
  legal:
    "직접 허락받지 않은 시스템에는 절대 쓰지 마세요. 허락 없이 남의 시스템에 접속을 시도하면 불법이에요.",
  track: {
    soon: "준비 중",
    placementNote: "STAGE를 모두 깨면 열려요.",
    progress: (title: string) => `${title} 챕터 진행`,
    count: (done: number, total: number) => `${done}/${total}`,
    status: {
      solo: "완료",
      assisted: "훈수 받음",
      open: "도전 가능",
      locked: "잠김",
    },
  },
  chapter: {
    label: (n: number) => `CHAPTER ${String(n).padStart(2, "0")}`,
    view: "보기 방식",
    cards: "카드 보기",
    path: "경로 보기",
    next: "다음 관문",
    clear: "CLEAR",
    challenge: "도전",
    upcomingTitle: "Chapter 10",
    upcoming: "업데이트 예정",
    /**
     * 챕터 id별 보스 이름. 정해지지 않은 챕터는 비워 둔다.
     * 아이콘은 이름에서 정해진다(public/<소문자>.svg, <소문자>-cutout.svg).
     */
    boss: {
      terminal: "HOODINAL",
      logs: "HOODLOG",
      network: "NETHOOD",
      web: "WEBHOOD",
      sqli: "SQHOOD",
      crypto: "CRYPTHOOD",
      auth: "HOODAUTH",
      server: "SERVERHOOD",
      foothold: "FOOTHOOD",
    } as Record<string, string>,
  },
  codex: {
    count: (total: number, owned: number) => `${owned}/${total} 수집`,
    countLabel: (total: number, owned: number) => `${total}개 중 ${owned}개 수집`,
    empty: "아직 카드가 없어요. 첫 미션을 끝내면 생겨요.",
    // 숫자를 읽은 끝소리에 받침이 없으면(이·사·오·구) "를".
    unlock: (n: number) =>
      `STAGE ${String(n).padStart(2, "0")}${[2, 4, 5, 9].includes(n % 10) ? "를" : "을"} 깨면 열림`,
    unlockBoss: "보스를 깨면 열림",
    unlockWith: (n: number) =>
      `${n ? `STAGE ${String(n).padStart(2, "0")}` : "보스"}에서 함께 열림`,
    reader: "카드 본문",
    resize: "카드 본문 폭 조절",
    figure: "조각 그림",
    replay: (n: number) => (n ? `STAGE ${String(n).padStart(2, "0")} 다시 풀기` : "보스 다시 풀기"),
    more: "더 보기",
  },
  mission: {
    safety: "앱 안의 시뮬레이션이에요. 외부 네트워크와 실제 파일에는 접근하지 않아요.",
    starting: "실습 환경을 준비하는 중…",
    startError: "실습 환경을 시작하지 못했어요.",
    panel: "미션 안내",
    resize: "미션 안내 폭 조절",
    stage: (n: number) => `STAGE ${String(n).padStart(2, "0")}`,
    boss: "BOSS STAGE",
    gate: (n: number) =>
      `${["첫", "두", "세", "네", "다섯", "여섯", "일곱", "여덟", "아홉", "열"][n - 1] ?? n}번째 관문`,
    terminal: "가상 터미널",
    hangul: [
      "후훗, 해커가 한글이라니. 가소롭군… 한/영 키부터 눌러라.",
      "큭, 셸이 네 모국어까지 알아들을 줄 알았나? 한/영 키다.",
      "크크, 그 주문은 여기서 안 통한다. 영문으로 바꾸고 다시 쳐라.",
    ],
    goals: "목표",
    goalsCount: (done: number, total: number) => `목표 ${done}/${total}`,
    achieved: "달성",
    notAchieved: "아직",
    bossGoals: (n: number) => `목표 ${n}개`,
    bossGoalsNote: "보스전에서는 목표를 이뤄도 체크되지 않아요. 다 했다 싶으면 확인을 누르세요.",
    bossCheck: "확인",
    bossScore: (total: number, met: number) => `목표 ${total}개 중 ${met}개 달성.`,
    bossCheckNote: "목표를 하나라도 못 채웠으면 새 환경에서 처음부터예요.",
    bossCheckError: "확인하지 못했어요.",
    bossAsk: "정말 끝났다고? 틀리면 처음부터다, 애송이.",
    bossAskDo: "채점",
    bossAskCancel: "계속하기",
    bossCleared: "혼자 격파",
    bossResetConfirm: "바꾼 파일이 처음으로 돌아가요. 다시 시작할까요?",
    gameOver: "GAME OVER",
    gameOverLine: "후훗, 증거를 네 손으로 날렸군. 되돌릴 방법은 없다, 애송이.",
    gameOverRetry: "처음부터 다시",
    clearLines: [
      "흥, 운이 좋았군. 애송이.",
      "…이 정도는 해야지.",
      "뭐, 아주 못 쓰겠진 않군.",
      "칭찬을 바라나? 어림없다.",
      "우연도 실력이라면 실력이지.",
      "생각보다 빨랐군. 생각보다는.",
      "크크, 다음 문제에서도 웃나 보자.",
      "그 정도로 우쭐대지 마라.",
      "…봐줄 만은 했다.",
      "내가 잘 가르친 덕이다.",
      "제법이군. …아니, 방금 말은 취소다.",
      "키보드가 고생했군.",
      "흠. 연구실에 더 있어도 좋다.",
      "애송이치고는 쓸 만했다.",
      "…방금 건 못 본 걸로 하겠다.",
      "후훗, 슬슬 가르칠 맛이 나는군.",
      "그래, 그거다. …크흠, 아무것도 아니다.",
      "겨우 한 칸 올라왔을 뿐이다.",
      "나라면 눈 감고도 했다.",
      "흥. 다음은 이렇게 안 될 거다.",
    ],
    resultTitle: (n: number) => `STAGE ${String(n).padStart(2, "0")} 결과`,
    resultTime: "걸린 시간",
    duration: (secs: number) =>
      secs < 60 ? `${secs}초` : `${Math.floor(secs / 60)}분 ${secs % 60}초`,
    resultHints: "쓴 힌트",
    hintCount: (n: number) => (n ? `${n}개` : "노힌트"),
    resultCommands: "내가 친 명령",
    resultAnswer: "모범 답안",
    resultGoal: (goals: string) => `목표 ${goals}`,
    resultHit: "목표 달성",
    resultHitNote: "✓ = 목표를 깬 줄",
    resultNoCommand: "따로 친 명령 없음",
    close: "닫기",
    nextStage: "다음 스테이지",
    hint: "힌트",
    hintLevels: ["방향", "명령", "정답"],
    hintButton: "힌트 보기",
    hintPrev: "이전 힌트",
    hintNext: "다음 힌트",
    commandList: "쓸 수 있는 명령",
    /** 실습 엔진이 지원하는 것만 적는다(commands.test.ts가 엔진과 대조한다). */
    commandHelp: Object.values(commands.terminal).concat(Object.values(commands.logs)).flat(),
    /** Web 챕터 미션에만 있는 명령. */
    webCommandHelp: Object.values(commands.web).flat(),
    /** SQL 챕터 미션에만 있는 명령. 미션에 따라 sqlite3나 curl 중 하나를 쓴다. */
    sqlCommandHelp: Object.values(commands.sqli).flat(),
    /** Network 챕터 미션에만 있는 명령. */
    netCommandHelp: Object.values(commands.network).flat(),
    /** Crypto·Auth 챕터 미션에 더 보이는 명령. 둘 다 curl을 쓰는 미션이 있다. */
    cryptoCommandHelp: Object.values(commands.crypto).concat(Object.values(commands.web)).flat(),
    authCommandHelp: Object.values(commands.auth).concat(Object.values(commands.web)).flat(),
    serverCommandHelp: Object.values(commands.server).concat(Object.values(commands.web)).flat(),
    footholdCommandHelp: Object.values(commands.foothold).flat(),
    hintNote: "힌트를 쓰면 '훈수 받음'으로 남아요. 벌점은 없어요.",
    lostFile: "후훗, 원본을 날렸군. 다시하기를 눌러라, 애송이.",
    hintError: "힌트를 불러오지 못했어요.",
    cards: "개념 카드",
    cardsCount: (n: number) => `${n}장`,
    explain: "방금 한 일과 왜 됐는지",
    newCards: "개념 도감에 추가됨",
    again: "다시 도전",
    reset: "다시하기",
    resetConfirm: "바꾼 파일과 열어 본 힌트가 처음으로 돌아가요. 다시 시작할까요?",
    resetDo: "초기화",
    cancel: "취소",
    resetError: "초기화하지 못했어요.",
    saveError: "완료를 저장하지 못했어요.",
    connectionLost: "실습 환경과 연결이 끊겼어요. 다시 시작해 주세요.",
    restart: "다시 시작",
    inputError: "명령을 처리하지 못했어요.",
    expired: "30분 동안 쓰지 않아 실습 환경이 만료됐어요. 다시 시작해 주세요.",
  },
  reset: {
    button: "전체 초기화",
    hint: "미션 진행 기록, 개념 도감, 설정을 모두 지워요. 되돌릴 수 없어요.",
    confirm1: "미션 진행 기록, 개념 도감, 설정을 모두 지워요. 계속할까요?",
    confirm2: "마지막 확인이에요. 지운 데이터는 되돌릴 수 없어요.",
    cancel: "취소",
    continue: "계속",
    deleteAll: "모두 삭제",
    error: "초기화하지 못했어요.",
  },
  settings: {
    zoomHint: `확대·축소: ${mod} +/-, 초기화: ${mod} 0`,
    saveError: "설정을 저장하지 못했어요.",
    tone: "HoodMan 말투",
    /** 예시는 같은 상황(한참 멈췄을 때)의 대사. */
    tones: {
      hoodman: {
        name: "무뚝뚝한 악당",
        sample: "화면만 노려본다고 답이 나오나? 힌트 버튼은 장식이 아니다.",
      },
      senior: {
        name: "친절한 선배",
        sample:
          "어디서 막혔어? 남은 목표를 위에서부터 보고, 떠오르는 명령이 없으면 힌트 버튼을 눌러 봐.",
      },
      host: {
        name: "게임 진행자",
        sample: "진행이 잠시 멈췄습니다. 힌트 버튼을 누르면 한 단계씩 공개됩니다.",
      },
    },
    data: "내 데이터",
    export: "JSON 내보내기",
    exported: "저장한 파일:",
    exportError: "내보내지 못했어요.",
    import: "JSON 가져오기",
    importConfirm: (name: string) =>
      `${name} 파일의 내용으로 지금의 미션 완료 기록과 설정을 덮어써요. 계속할까요?`,
    importDo: "덮어쓰기",
    imported: "가져왔어요.",
    importInvalid: "Hood에서 내보낸 진행 기록 파일이 아니에요. 기존 기록은 그대로예요.",
    importVersion: "이 앱이 읽을 수 없는 버전의 파일이에요. 기존 기록은 그대로예요.",
    importError: "가져오지 못했어요. 기존 기록은 그대로예요.",
    logDir: "로그 폴더:",
  },
  startup: {
    recovered: "저장 파일이 손상되어 새로 시작했어요. 원래 파일은 지우지 않고 여기에 옮겼어요:",
    newer:
      "저장 파일이 더 새 버전의 Hood에서 만들어졌어요. 앱을 업데이트해 주세요. 파일은 그대로예요:",
    unavailable:
      "저장 파일을 열지 못했어요. 파일은 그대로예요. 다른 Hood 창을 닫고 다시 실행해 주세요:",
    dismiss: "확인",
  },
  about: {
    legend: "안내",
    report: "버그 신고는 GitHub Issues에 남겨 주세요.",
    issuesUrl: "https://github.com/M-Moong/hood/issues",
  },
  routeError: {
    title: "화면을 표시하지 못했어요.",
    reload: "다시 불러오기",
  },
  update: {
    legend: "업데이트",
    check: "업데이트 확인",
    checking: "확인 중…",
    latest: "최신 버전이에요.",
    checkFailed: "확인하지 못했어요. 인터넷 연결을 확인해 주세요.",
    available: (version: string) => `새 버전이 나왔어요: v${version}`,
    install: "설치하고 다시 시작",
    busy: "설치하는 중…",
    failed: "업데이트하지 못했어요. 다시 눌러 주세요.",
    later: "나중에",
  },
  sidebarLabel: "주 메뉴",
  skipToMain: "본문으로 건너뛰기",
} as const;
