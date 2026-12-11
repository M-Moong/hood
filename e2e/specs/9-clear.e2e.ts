import { $, $$, browser, expect } from "@wdio/globals";
import { Key } from "webdriverio";
import { go, run, send, shot, skipPluginWait, term, terminalReady } from "../helpers";

describe("스테이지 클리어", () => {
  before(skipPluginWait);

  const solve = async () => {
    for (const cmd of ["sl", "whoami", "ls"]) await run(cmd);
    await send("cat welcome.txt");
    await browser.waitUntil(async () => (await term().getText()).includes("HoodMan:"), {
      interval: 50,
    });
  };
  /** 왼쪽 HoodMan 칸의 한마디가 터미널에도 그대로 있다. */
  const sameQuip = async () => {
    const quip = await $('[data-testid="hoodman-success"]').getText();
    await expect(term()).toHaveText(expect.stringContaining(`HoodMan: ${quip}`));
  };

  it("터미널 CLEAR 연출 뒤 결과 창이 뜨고, 버튼으로만 닫힌다", async () => {
    await go("설정");
    await $("button=전체 초기화").click();
    await $("button=계속").click();
    await $("button=모두 삭제").click();
    await expect($("button=전체 초기화")).toBeDisplayed();
    await go("홈");
    await $("button=첫 미션 시작").click();
    await terminalReady();

    await solve();
    await expect(term()).toHaveText(expect.stringContaining("STAGE 01 CLEAR"));
    await sameQuip();
    await shot("clear-terminal");

    await expect($("button=다음 스테이지")).toBeFocused();
    await expect($("dialog")).toHaveText(expect.stringContaining("노힌트"));
    await expect($("dialog")).toHaveText(
      expect.stringContaining("개념 도감에 등록됨: 터미널과 프롬프트"),
    );
    // 실패한 sl은 빠지고, 실제로 쓴 명령만 칩으로 나온다.
    const chips = await $$("dialog code").map((c) => c.getText());
    expect(chips).toEqual(["whoami", "ls", "cat"]);
    await shot("clear-dialog");
    // 버튼 줄: [닫기][다음 스테이지]만, 오른쪽 정렬, 같은 높이.
    const footer = await browser.execute(() =>
      [...document.querySelectorAll("dialog button")]
        .map((b) => ({ text: b.textContent, box: b.getBoundingClientRect() }))
        .sort((a, b) => a.box.x - b.box.x)
        .map(({ text, box }) => ({ text, height: box.height, right: box.right })),
    );
    expect(footer.map((b) => b.text)).toEqual(["닫기", "다음 스테이지"]);
    expect(footer[0]!.height).toBe(footer[1]!.height);

    await browser.keys([Key.Escape]);
    await browser.keys([Key.Escape]);
    // 바깥(backdrop) 클릭은 dialog 요소의 클릭으로 온다.
    await browser.execute(() => document.querySelector("dialog")!.click());
    await browser.pause(300);
    await expect($("dialog")).toBeDisplayed();

    await $("button=닫기").click();
    await expect($("dialog")).not.toExist();
    await expect($("a=다음 미션")).not.toExist();
    await expect($("button=다시 도전")).toBeDisplayed();
    await expect($("h3=개념 도감에 추가됨")).toBeDisplayed();
  });

  it("다시 도전해 클리어하면 Enter로 다음 스테이지에 간다", async () => {
    await $("button=다시 도전").click();
    await browser.waitUntil(async () => !(await term().getText()).includes("CLEAR"));
    await browser.keys(["x"]);
    await terminalReady();
    await solve();
    await expect($("button=다음 스테이지")).toBeFocused();
    await browser.keys([Key.Enter]);
    await expect($("h1")).toHaveText("숨긴 쪽지 찾기");
  });
});
