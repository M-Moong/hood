import { $, expect } from "@wdio/globals";
import { closeResult, go, run, skipPluginWait, terminalReady } from "../helpers";

describe("힌트 3단계", () => {
  before(skipPluginWait);

  it("정답까지 보면 도움받아 완료로 남는다", async () => {
    await go("홈");
    await $("a=이어하기").click();
    await expect($("h1")).toHaveText("숨긴 쪽지 찾기");
    await terminalReady();
    await $("button=힌트 보기").click();
    await $("button=힌트 더 보기").click();
    await $("button=정답 보기").click();
    await expect($('[aria-label="힌트"] pre')).toHaveText("cd ~/Downloads");
    await expect($("button=힌트를 모두 열었어요")).toBeDisabled();
    for (const cmd of ["cd ~/Downloads", "cat .whisper", "cd /tmp"]) await run(cmd);
    await closeResult();
    await expect($("h2=도움받아 완료")).toBeDisplayed();
    await go("미션");
    await expect($('a[href="/missions/terminal-paths"]')).toHaveText(
      expect.stringContaining("도움받아 완료"),
    );
  });
});
