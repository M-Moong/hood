import { $, $$, browser, expect } from "@wdio/globals";
import { closeResult, go, run, shot, skipPluginWait, terminalReady } from "../helpers";

describe("힌트 3단계", () => {
  before(skipPluginWait);

  it("정답까지 보면 훈수 받음으로 남는다", async () => {
    await go("홈");
    await $("a=이어하기").click();
    await expect($("h1")).toHaveText("숨긴 쪽지 찾기");
    await terminalReady();
    // 문구는 단계와 상관없이 같다. 앞 힌트가 열린 뒤에 다시 누른다.
    for (const shown of [1, 2, 3]) {
      await $("button=힌트 보기").click();
      await browser.waitUntil(async () => (await $$('[aria-label="힌트"] li').length) === shown);
    }
    await expect($('[aria-label="힌트"] pre')).toHaveText("cd ~/Downloads");
    await expect($("button=힌트 보기")).toBeDisabled();
    for (const cmd of ["cd ~/Downloads", "cat .whisper", "cd /tmp"]) await run(cmd);
    await closeResult();
    await expect($("h2=훈수 받음")).toBeDisplayed();
    await $("h2=훈수 받음").scrollIntoView();
    await shot("grade-hunsu-card");
    await go("미션");
    await expect($('a[href="/missions/terminal-paths"]')).toHaveText(
      expect.stringContaining("훈수 받음"),
    );
    await go("진행도");
    await shot("grade-hunsu-progress");
  });
});
