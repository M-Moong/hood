// HoodMan 말투별 화면 대사. 미션 대사는 content/tones/가, 기준은 docs/tone.md가 맡는다.
import type { Settings } from "@/lib/api";
import { ko } from "./ko";

export type Tone = NonNullable<Settings["tone"]>;

interface Voice {
  intro: readonly string[];
  hangul: readonly string[];
  clearLines: readonly string[];
  lostFile: string;
  gameOverLine: string;
  bossAsk: string;
  /** 홈의 평가. 순서는 lib/missions.ts의 rank(). */
  rank: readonly string[];
}

export const voices: Record<Tone, Voice> = {
  hoodman: {
    intro: ko.intro.lines,
    hangul: ko.mission.hangul,
    clearLines: ko.mission.clearLines,
    lostFile: ko.mission.lostFile,
    gameOverLine: ko.mission.gameOverLine,
    bossAsk: ko.mission.bossAsk,
    rank: ko.home.hoodman,
  },
  senior: {
    intro: [
      "왔어? 옆자리에서 같이 봐 줄게.",
      "설명은 길게 안 할게. 터미널에 직접 쳐 보는 게 제일 빨라.",
      "실습은 전부 가짜 컴퓨터라서, 틀려도 망가져도 괜찮아.",
    ],
    hangul: [
      "한글로 입력됐어. 셸은 영문만 알아들으니까 한/영 키를 눌러 봐.",
      "한/영 키가 한글 상태야. 바꾸고 같은 명령을 다시 쳐 봐.",
      "명령이 한글로 들어갔어. 입력 상태부터 영문으로 바꾸자.",
    ],
    clearLines: [
      "됐어. 방금 친 순서를 기억해 둬.",
      "맞게 했어.",
      "통과야. 해설까지 읽어 두면 오래 남아.",
      "잘 풀었어.",
      "그 방법이면 돼.",
      "끝. 아래 해설도 읽고 가.",
      "좋아, 다음 것도 이어서 해 보자.",
      "목표를 다 채웠어.",
      "수고했어.",
      "손에 익고 있네.",
      "이건 자주 쓰니까 기억해 둬.",
      "해냈네. 개념 카드도 챙겨 가.",
      "제대로 됐어.",
      "막혔던 데가 있었으면 해설에서 확인해 봐.",
      "깔끔하게 끝났네.",
      "하나 넘었어.",
      "같은 방법이 뒤에서 또 나와.",
      "오케이, 확인됐어.",
      "다음 문제로 가도 되겠어.",
      "여기까지 잘 왔어.",
    ],
    lostFile: "원본이 없어졌어. 이대로는 목표를 못 채우니까 다시하기를 눌러.",
    gameOverLine:
      "증거가 어디에도 안 남아서 여기서 끝이야. 다음 판에는 손대기 전에 사본부터 떠 두자.",
    bossAsk: "확인하면 바로 채점이야. 하나라도 틀리면 처음부터니까 목표를 한 번 더 보고 눌러.",
    rank: [
      "첫 미션부터 같이 해 보자.",
      "첫발은 뗐어.",
      "보스 하나를 넘었어.",
      "보스 둘. 기본은 잡혔어.",
      "이제 혼자서도 잘 해.",
      "보스를 전부 넘었어. 수고했어.",
    ],
  },
  host: {
    intro: [
      "도전자 입장입니다! 무대는 HoodMan의 연구실.",
      "규칙은 하나, 터미널에 직접 명령을 입력합니다.",
      "실습은 전부 가짜 컴퓨터에서 합니다. 파일을 지워도 안전합니다.",
    ],
    hangul: [
      "한글 입력이 감지됐습니다. 한/영 키를 눌러 주십시오.",
      "셸은 영문만 알아듣습니다. 입력 상태를 바꿔 주십시오.",
      "이 입력은 인정되지 않습니다. 영문으로 바꿔 다시 입력하십시오.",
    ],
    clearLines: [
      "스테이지 통과입니다!",
      "목표 전부 달성!",
      "성공입니다!",
      "도전자, 한 판 가져갑니다.",
      "무난하게 통과합니다.",
      "깔끔한 마무리입니다.",
      "다음 승부로 넘어갑니다.",
      "결과 발표, 성공입니다.",
      "도전자, 전진합니다.",
      "이번 판은 성공입니다.",
      "판정단이 통과를 선언합니다.",
      "조건을 모두 맞췄습니다.",
      "기록판에 한 줄이 올라갑니다.",
      "새 기술을 선보였습니다.",
      "결승선 통과!",
      "안정적인 진행입니다.",
      "좋은 장면이 나왔습니다.",
      "한 칸 전진입니다.",
      "승부가 갈렸습니다.",
      "다음 경기에서 뵙겠습니다.",
    ],
    lostFile: "원본이 사라졌습니다. 다시하기로 새 판을 시작하십시오.",
    gameOverLine: "증거가 사라져 경기 종료입니다. 되돌릴 수 없습니다.",
    bossAsk: "최종 제출입니까? 하나라도 틀리면 처음부터입니다.",
    rank: [
      "신규 도전자, 입장 대기 중.",
      "도전자, 예선 진행 중.",
      "도전자, 본선 진출.",
      "도전자, 준결승 진출.",
      "도전자, 결승 진출.",
      "전 종목 석권!",
    ],
  },
};
