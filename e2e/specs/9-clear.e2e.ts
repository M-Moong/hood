import { $, browser, expect } from "@wdio/globals";
import { Key } from "webdriverio";
import { go, run, send, shot, skipPluginWait, term, terminalReady } from "../helpers";

describe("스테이지 클리어", () => {
  before(skipPluginWait);

  it("터미널 CLEAR 연출 뒤 결과 창이 뜨고, Enter로 다음 스테이지에 간다", async () => {
    await go("설정");
    await $("button=전체 초기화").click();
    await $("button=계속").click();
    await $("button=모두 삭제").click();
    await expect($("button=전체 초기화")).toBeDisplayed();
    await go("홈");
    await $("button=첫 미션 시작").click();
    await terminalReady();

    for (const cmd of ["whoami", "ls"]) await run(cmd);
    await send("cat welcome.txt");
    await browser.waitUntil(async () => (await term().getText()).includes("HoodMan:"), {
      interval: 50,
    });
    await expect(term()).toHaveText(expect.stringContaining("STAGE 01 CLEAR"));
    await shot("clear-terminal");

    await expect($("button=다음 스테이지")).toBeFocused();
    await expect($("dialog")).toHaveText(expect.stringContaining("노힌트"));
    await expect($("dialog")).toHaveText(expect.stringContaining("개념 도감에 등록됨"));
    await shot("clear-dialog");
    await browser.keys([Key.Enter]);
    await expect($("h1")).toHaveText("숨긴 쪽지 찾기");
  });
});
