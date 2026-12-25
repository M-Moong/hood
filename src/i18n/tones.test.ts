import { expect, it } from "vitest";
import { ko } from "./ko";
import { voices } from "./tones";

const lines = (tone: keyof typeof voices) => Object.values(voices[tone]).flat() as string[];

it("말투마다 대사 수가 같고 게임 진행자는 느낌표가 한 대사에 하나까지다", () => {
  const { hoodman, senior, host } = voices;
  for (const voice of [senior, host])
    for (const key of ["intro", "hangul", "clearLines", "rank"] as const)
      expect(voice[key]).toHaveLength(hoodman[key].length);
  for (const line of lines("host")) expect(line.split("!").length).toBeLessThan(3);
});

it("선배와 진행자는 악당의 말을 쓰지 않고, 선배는 부르는 말이 없다 (docs/tone.md)", () => {
  const villain = /애송이|후훗|크크|큭|호오|흥[.,…]|마왕/;
  for (const line of lines("senior"))
    expect(line).not.toMatch(new RegExp(`${villain.source}|도전자`));
  for (const line of lines("host")) expect(line).not.toMatch(villain);
});

it("설정의 말투 예시는 그 말투의 글이고, 화면 대사에도 `/`·한/영 같은 사실이 남는다", () => {
  expect(ko.settings.tones.senior.sample).not.toMatch(/애송이|흥[.,…]/);
  for (const tone of ["hoodman", "senior", "host"] as const)
    for (const line of voices[tone].hangul) expect(line).toMatch(/한\/영|영문/);
});
