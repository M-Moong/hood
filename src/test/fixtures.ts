import type { Completion, Mission, Overview } from "@/lib/api";

const mission = (id: string, extra: Partial<Mission> = {}): Mission => ({
  id,
  title: `미션 ${id}`,
  minutes: 5,
  placement: false,
  cards: [{ id: `card-${id}`, title: `카드 ${id}`, body: "본문", more: "## 레슨 본문" }],
  ...extra,
});

/** 확인 미션 `p`와 일반 미션 `a`→`b`가 있는 트랙 하나, 준비 중 트랙 하나. */
export const overview = (done: [string, boolean?][] = [], introSeen = true): Overview => ({
  tracks: [
    {
      id: "terminal",
      title: "터미널",
      description: "설명",
      missions: [mission("p", { placement: true }), mission("a"), mission("b")],
    },
    { id: "logs", title: "로그 읽기", description: "설명", missions: [] },
  ],
  completions: done.map(([missionId, assisted = false]): Completion => ({
    missionId,
    at: 1,
    assisted,
  })),
  introSeen,
});
