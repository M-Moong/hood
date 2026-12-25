// HoodMan 말투별 화면 대사. 미션 대사는 content/tones/가 맡는다.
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
}

export const voices: Record<Tone, Voice> = {
  hoodman: {
    intro: ko.intro.lines,
    hangul: ko.mission.hangul,
    clearLines: ko.mission.clearLines,
    lostFile: ko.mission.lostFile,
    gameOverLine: ko.mission.gameOverLine,
    bossAsk: ko.mission.bossAsk,
  },
  senior: {
    intro: [
      "어서 와, 내 연구실은 처음이지?",
      "나는 HoodMan이야. 설명은 짧게 할게. 터미널에서 직접 해 보면 돼.",
      "실습은 전부 가짜 컴퓨터야. 마음껏 망가뜨려도 괜찮아.",
    ],
    hangul: [
      "어, 한글로 쳐졌네. 한/영 키부터 눌러 줘.",
      "셸은 한글을 못 알아들어. 한/영 키를 눌러 볼래?",
      "여기서는 한글이 안 통해. 영문으로 바꾸고 다시 쳐 보자.",
    ],
    clearLines: [
      "잘했어!",
      "좋아, 그렇게 하면 돼.",
      "깔끔하게 풀었네.",
      "하나 더 익혔다.",
      "방금 감 잡은 것 같은데?",
      "생각보다 빨리 풀었네.",
      "좋아, 다음 것도 같이 가 보자.",
      "차근차근 잘 가고 있어.",
      "수고했어.",
      "손에 익어 가는 게 보여.",
      "제법인데?",
      "타자 치느라 고생했어.",
      "이 연구실에 잘 적응하고 있네.",
      "이 정도면 충분히 잘한 거야.",
      "방금 거, 좋았어.",
      "알려 줄 맛이 나네.",
      "그래, 바로 그거야.",
      "한 칸 올라왔다. 잘했어.",
      "혼자서도 곧잘 하네.",
      "좋아, 다음 것도 할 수 있어.",
    ],
    lostFile: "앗, 원본이 사라졌어. 다시하기를 눌러 줘.",
    gameOverLine: "이런, 증거가 사라졌어. 되돌릴 방법은 없어.",
    bossAsk: "정말 다 한 거야? 틀리면 처음부터야.",
  },
  host: {
    intro: [
      "도전자 입장! 여기는 HoodMan의 연구실.",
      "진행은 HoodMan. 설명은 짧게, 승부는 터미널에서!",
      "실습 무대는 전부 가짜 컴퓨터. 마음껏 부숴도 됩니다!",
    ],
    hangul: [
      "한글 감지! 한/영 키부터 누르세요.",
      "셸은 한글 판독 불가! 한/영 키입니다.",
      "그 주문은 무효! 영문으로 바꾸고 재도전.",
    ],
    clearLines: [
      "스테이지 돌파!",
      "성공입니다!",
      "깔끔한 마무리!",
      "한 판 가져갑니다!",
      "목표 전부 달성!",
      "빠른 진행, 좋습니다!",
      "다음 판이 기다립니다.",
      "기세가 올라갑니다!",
      "안정적인 플레이!",
      "손놀림이 살아납니다!",
      "멋진 장면이 나왔습니다!",
      "키보드 선방!",
      "연구실 적응 완료!",
      "점점 노련해집니다.",
      "이번 판, 확실합니다!",
      "관중석이 술렁입니다!",
      "바로 그 한 수!",
      "한 칸 전진!",
      "흐름을 잡았습니다!",
      "다음 승부도 기대됩니다!",
    ],
    lostFile: "원본 유실! 다시하기를 눌러 주세요.",
    gameOverLine: "증거 소멸! 되돌릴 방법은 없습니다.",
    bossAsk: "최종 제출입니까? 틀리면 처음부터!",
  },
};
