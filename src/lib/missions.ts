import { useQuery } from "@tanstack/react-query";
import { getMissions, type Completion, type Mission, type Overview, type Track } from "./api";

export const useMissions = () => useQuery({ queryKey: ["missions"], queryFn: getMissions });

export type Status = "solo" | "assisted" | "open" | "locked";

/** 해금 규칙: 일반 미션은 앞 미션을, 보스는 일반 미션을 모두 끝내야 열린다. 진행 수는 일반 미션만 센다. */
export function trackState(track: Track, completions: Completion[]) {
  const record = new Map(completions.map((c) => [c.missionId, c]));
  const status = new Map<string, Status>();
  let previousDone = true;
  let done = 0;
  let total = 0;
  const cleared = track.missions.every((m) => m.placement || record.has(m.id));
  for (const m of track.missions) {
    const c = record.get(m.id);
    const own: Status | undefined = c && (c.assisted ? "assisted" : "solo");
    if (m.placement) {
      status.set(m.id, own ?? (cleared ? "open" : "locked"));
      continue;
    }
    status.set(m.id, own ?? (previousDone ? "open" : "locked"));
    previousDone = !!own;
    total += 1;
    if (own) done += 1;
  }
  return { status, done, total };
}

/** 이어서 할 미션: 트랙 순서대로 처음 열려 있는 미션. */
export function nextMission({ tracks, completions }: Overview) {
  for (const track of tracks) {
    const { status } = trackState(track, completions);
    const mission = track.missions.find((m) => status.get(m.id) === "open");
    if (mission) return { track, mission };
  }
  return null;
}

export function findMission(overview: Overview, id: string): Mission | undefined {
  return overview.tracks.flatMap((t) => t.missions).find((m) => m.id === id);
}

/** 트랙 안 순서(1부터). 보스와 없는 미션은 0. */
export function stageNumber({ tracks }: Overview, id: string) {
  const i = tracks
    .map((t) => t.missions.filter((m) => !m.placement).findIndex((m) => m.id === id))
    .find((i) => i >= 0);
  return (i ?? -1) + 1;
}

/** 홈의 HoodMan 평가 단계: 0 처음, 1 시작함, 2~4 보스 1~3개, 5 보스 전부. */
export function rank({ tracks, completions }: Overview) {
  const done = new Set(completions.map((c) => c.missionId));
  const bosses = tracks.flatMap((t) => t.missions).filter((m) => m.placement);
  const beaten = bosses.filter((m) => done.has(m.id)).length;
  if (bosses.length > 0 && beaten === bosses.length) return 5;
  if (beaten > 0) return Math.min(1 + beaten, 4);
  return done.size > 0 ? 1 : 0;
}
