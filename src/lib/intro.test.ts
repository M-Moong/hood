import { introSteps } from "./intro";
import { cells } from "./lineEditor";

const play = (cols: number, title: string, stage = 1) => {
  const steps = introSteps(cols, stage, title, "$ ");
  return {
    ms: steps.reduce((sum, [d]) => sum + d, 0),
    text: steps.map(([, t]) => t).join(""),
  };
};

it("2~3초 안에 접속 줄, 로고, 제목, 프롬프트가 남는다", () => {
  for (const title of ["확인", "확인 미션 — 찾고 잠그기".repeat(2)]) {
    const { ms, text } = play(80, title);
    expect(ms).toBeGreaterThanOrEqual(2000);
    expect(ms).toBeLessThanOrEqual(3000);
    expect(text).toContain("connecting to hood... [ok]");
    expect(text).toContain("██╗");
    expect(text).toContain(title);
    expect(text.endsWith("$ \x1b[?25h")).toBe(true);
  }
});

it("좁으면 작은 로고를 쓴다", () => {
  const { text } = play(30, "제목");
  expect(text).toContain("[ HOOD ]");
  expect(text).not.toContain("█");
});

it("스테이지 박스의 모든 줄은 폭이 같고, 확인 미션은 BOSS STAGE다", () => {
  for (const [stage, label] of [
    [1, "STAGE 01"],
    [0, "BOSS STAGE"],
  ] as const) {
    // eslint-disable-next-line no-control-regex
    const plain = play(80, "나는 누구인가", stage).text.replace(/\x1b\[[?0-9;]*[a-z]/g, "");
    const box = plain.split("\r\n").filter((l) => /^[┌│└]/.test(l));
    expect(box).toHaveLength(4);
    expect(box[1]).toContain(label);
    expect(new Set(box.map(cells)).size).toBe(1);
  }
});
