import { expect, it } from "vitest";
import { voices } from "./tones";

it("말투마다 대사 수가 같고 게임 진행자는 느낌표가 한 대사에 하나까지다", () => {
  const { hoodman, senior, host } = voices;
  for (const voice of [senior, host])
    for (const key of ["intro", "hangul", "clearLines"] as const)
      expect(voice[key]).toHaveLength(hoodman[key].length);
  for (const line of Object.values(host).flat()) expect(line.split("!").length).toBeLessThan(3);
});
