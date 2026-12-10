import { introSteps } from "./intro";

const play = (cols: number, title: string) => {
  const steps = introSteps(cols, title, "$ ");
  return {
    ms: steps.reduce((sum, [d]) => sum + d, 0),
    text: steps.map(([, t]) => t).join(""),
  };
};

it("2~3초 안에 접속 줄, 로고, 제목, 프롬프트가 남는다", () => {
  for (const title of ["확인", "첫번째 관문 · 나는 누구인가".repeat(2)]) {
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
