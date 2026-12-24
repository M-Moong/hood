import { overview } from "@/test/fixtures";
import { nextMission, rank, trackState } from "./missions";

const state = (done: [string, boolean?][]) => {
  const o = overview(done);
  const s = trackState(o.tracks[0]!, o.completions);
  return { ...s, status: Object.fromEntries(s.status), next: nextMission(o)?.mission.id };
};

test("처음에는 첫 미션만 열려 있고 보스는 잠겨 있다", () => {
  expect(state([])).toMatchObject({
    status: { a: "open", b: "locked", p: "locked" },
    done: 0,
    total: 2,
    next: "a",
  });
});

test("순서대로 해금하고 완료·훈수 받음을 구분한다", () => {
  expect(state([["a", true]])).toMatchObject({
    status: { a: "assisted", b: "open", p: "locked" },
    done: 1,
    next: "b",
  });
});

test("일반 미션을 모두 끝내야 보스가 열리고, 이어하기가 보스를 가리킨다", () => {
  expect(state([["a"], ["b", true]])).toMatchObject({ status: { p: "open" }, next: "p" });
  expect(state([["a"], ["b"], ["p"]])).toMatchObject({
    status: { p: "solo" },
    done: 2,
    total: 2,
    next: undefined,
  });
});

test("보스를 깬 뒤 스테이지가 늘어도 보스 기록과 칭호는 남고, 새 스테이지만 열린다", () => {
  // `b`가 업데이트로 새로 생긴 스테이지라고 치면: 예전에 `a`와 보스만 깬 기록.
  const o = overview([["a"], ["p"]]);
  const s = trackState(o.tracks[0]!, o.completions);
  expect(Object.fromEntries(s.status)).toEqual({ a: "solo", b: "open", p: "solo" });
  expect([s.done, s.total]).toEqual([1, 2]);
  expect(rank(o)).toBe(rank(overview([["a"], ["b"], ["p"]])));
});
