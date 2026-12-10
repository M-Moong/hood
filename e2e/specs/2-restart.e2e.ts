import { readFileSync } from "node:fs";
import path from "node:path";
import { $, expect } from "@wdio/globals";
import { appPid, go, shot, skipPluginWait, trackCount } from "../helpers";

describe("같은 데이터 폴더로 다시 실행", () => {
  before(skipPluginWait);

  it("새 프로세스로 떴다", () => {
    const before = readFileSync(path.join(process.env.HOOD_E2E_DATA_DIR!, "pid"), "utf8");
    expect(appPid()).not.toBe(before);
  });

  it("홈의 이어하기가 다음 미션을 가리키고 진행이 남아 있다", async () => {
    await go("홈");
    await expect($("a=이어하기")).toHaveAttribute("href", "/missions/terminal-paths");
    expect(await trackCount("터미널")).toBe("1/6");
    await shot("home");
    await go("개념 도감");
    await expect($("h3=터미널과 프롬프트")).toBeDisplayed();
    await shot("codex");
  });
});
