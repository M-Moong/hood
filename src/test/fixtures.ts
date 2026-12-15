import type { Completion, Mission, Overview } from "@/lib/api";

const mission = (id: string, extra: Partial<Mission> = {}): Mission => ({
  id,
  title: `미션 ${id}`,
  minutes: 5,
  placement: false,
  cards: [
    {
      id: `card-${id}`,
      title: `카드 ${id}`,
      body: "본문",
      command: `cmd ${id}`,
      figure: [
        { text: "rw-", label: "소유자", accent: true },
        { text: "r--", label: "그룹", accent: false },
      ],
      more: "## 레슨 본문",
    },
  ],
  ...extra,
});

/** 일반 미션 `a`→`b`와 보스 `p`가 있는 트랙 하나, 준비 중 트랙 하나. */
export const overview = (done: [string, boolean?][] = [], introSeen = true): Overview => ({
  tracks: [
    {
      id: "terminal",
      title: "Terminal",
      description: "설명",
      missions: [mission("a"), mission("b"), mission("p", { placement: true })],
    },
    { id: "logs", title: "Log", description: "설명", missions: [] },
  ],
  completions: done.map(([missionId, assisted = false]): Completion => ({
    missionId,
    at: 1,
    assisted,
  })),
  introSeen,
});
