import { hoodmanBanner, introSteps, paintPrompt } from "./terminalIntro";

// eslint-disable-next-line no-control-regex
const strip = (s: string) => s.replace(/\x1b\[[0-9;?]*[a-zA-Z]/g, "");

test("좁은 터미널(60칸 미만)은 한 줄 인사만", () => {
  const out = hoodmanBanner(59, "긴 인사", "짧은 인사");
  expect(strip(out)).toBe("짧은 인사\r\n");
});

test("넓으면 그림이 나오고 눈과 Hood만 진홍색", () => {
  const out = hoodmanBanner(80, "인사", "짧");
  expect(out).toContain("\x1b[38;2;229;56;59m◉");
  expect(out).toContain("\x1b[38;2;229;56;59mHood");
  expect(strip(out).split("\r\n")[2]).toMatch(/◉ {3}◉.*인사$/);
});

test("60~71칸은 인사가 그림 아래", () => {
  const lines = strip(hoodmanBanner(65, "인사", "짧")).split("\r\n");
  expect(lines[2]).not.toContain("인사");
  expect(lines.at(-2)).toBe("인사");
});

test("연출 전체 대기가 2초 이내", () => {
  const total = introSteps(["a", "b", "c"], "x", "y").reduce((t, s) => t + s.delay, 0);
  expect(total).toBeLessThanOrEqual(2000);
});

test("프롬프트 색칠: 글자는 그대로", () => {
  expect(strip(paintPrompt("student@hood:~/a$ "))).toBe("student@hood:~/a$ ");
  expect(paintPrompt("> ")).toBe("> ");
});
