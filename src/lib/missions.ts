import { useQuery } from "@tanstack/react-query";
import { getMissions, type Completion, type Mission, type Overview, type Track } from "./api";

export const useMissions = () => useQuery({ queryKey: ["missions"], queryFn: getMissions });

export type Status = "solo" | "assisted" | "skipped" | "open" | "locked";

/**
 * 해금 규칙: 일반 미션은 앞 미션을 끝내야 열린다. 확인 미션은 언제나 열려 있고, 통과하면 남은 미션이
 * 모두 "건너뜀"이 된다(다시 해 볼 수는 있다). 진행 수는 일반 미션만 센다.
 */
export function trackState(track: Track, completions: Completion[]) {
  const record = new Map(completions.map((c) => [c.missionId, c]));
  const passed = track.missions.some((m) => m.placement && record.has(m.id));
  const status = new Map<string, Status>();
  let previousDone = true;
  let done = 0;
  let total = 0;
  for (const m of track.missions) {
    const c = record.get(m.id);
    const own: Status | undefined = c && (c.assisted ? "assisted" : "solo");
    if (m.placement) {
      status.set(m.id, own ?? "open");
      continue;
    }
    const s = own ?? (passed ? "skipped" : previousDone ? "open" : "locked");
    status.set(m.id, s);
    previousDone = !!own;
    total += 1;
    if (own || passed) done += 1;
  }
  return { status, done, total };
}

/** 이어서 할 미션: 트랙 순서대로 처음 열려 있는 일반 미션. */
export function nextMission({ tracks, completions }: Overview) {
  for (const track of tracks) {
    const { status } = trackState(track, completions);
    const mission = track.missions.find((m) => !m.placement && status.get(m.id) === "open");
    if (mission) return { track, mission };
  }
  return null;
}

export function findMission(overview: Overview, id: string): Mission | undefined {
  return overview.tracks.flatMap((t) => t.missions).find((m) => m.id === id);
}
