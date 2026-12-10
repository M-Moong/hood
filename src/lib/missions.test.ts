import { overview } from "@/test/fixtures";
import { nextMission, trackState } from "./missions";

const state = (done: [string, boolean?][]) => {
  const o = overview(done);
  const s = trackState(o.tracks[0]!, o.completions);
  return { ...s, status: Object.fromEntries(s.status), next: nextMission(o)?.mission.id };
};

test("처음에는 첫 미션과 확인 미션만 열려 있다", () => {
  expect(state([])).toMatchObject({
    status: { p: "open", a: "open", b: "locked" },
    done: 0,
    total: 2,
    next: "a",
  });
});

test("순서대로 해금하고 혼자·도움받아를 구분한다", () => {
  expect(state([["a", true]])).toMatchObject({
    status: { a: "assisted", b: "open" },
    done: 1,
    next: "b",
  });
});

test("확인 미션을 통과하면 트랙 전체를 건너뛴다", () => {
  expect(state([["p"]])).toMatchObject({
    status: { p: "solo", a: "skipped", b: "skipped" },
    done: 2,
    total: 2,
    next: undefined,
  });
});
