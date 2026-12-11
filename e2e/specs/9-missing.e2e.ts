import { $, browser, expect } from "@wdio/globals";
import { go, run, shot, skipPluginWait, term, terminalReady } from "../helpers";

/** 버튼이 주 버튼(빨강 바탕)인가. */
const primary = (label: string) =>
  browser.execute(
    (text) =>
      [...document.querySelectorAll("main aside button")]
        .find((b) => b.textContent === text)!
        .classList.contains("bg-accent-solid"),
    label,
  );

describe("원본을 지운 경우", () => {
  before(skipPluginWait);

  it("멘트와 함께 다시하기를 강조하고, 다시하기가 파일을 되살린다", async () => {
    await go("미션");
    await $('a[href="/missions/terminal-first-steps"]').click();
    await terminalReady();
    expect(await primary("다시하기")).toBe(false);
    expect(await primary("힌트 보기")).toBe(false);

    await run("rm welcome.txt");
    const line = $('[data-testid="hoodman-reaction"]');
    await expect(line).toHaveText(expect.stringContaining("원본을 날렸군"));
    expect(await primary("다시하기")).toBe(true);
    expect(await primary("힌트 보기")).toBe(false);
    // 버튼 색 전환이 끝난 뒤 찍는다.
    await browser.pause(400);
    await shot("missing-file");

    await $("button=다시하기").click();
    await $("button=초기화").click();
    await expect(line).not.toExist();
    // 새 터미널의 시작 연출을 키로 건너뛴다.
    await browser.waitUntil(async () => !(await term().getText()).includes("rm welcome.txt"));
    await browser.keys(["x"]);
    await terminalReady();
    expect(await primary("다시하기")).toBe(false);
    await run("ls");
    await expect(term()).toHaveText(expect.stringContaining("welcome.txt"));
  });
});
