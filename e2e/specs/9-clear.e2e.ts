import { $, $$, browser, expect } from "@wdio/globals";
import { Key } from "webdriverio";
import { closeResult, go, run, send, shot, skipPluginWait, term, terminalReady } from "../helpers";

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
    await go("미션");
    await $("button=첫 미션 시작").click();
    await terminalReady();

    await solve();
    await expect(term()).toHaveText(expect.stringContaining("STAGE 01 CLEAR"));
    await sameQuip();
    await shot("clear-terminal");

    await expect($("button=다음 스테이지")).toBeFocused();
    await expect($("dialog")).toHaveText(expect.stringContaining("노힌트"));
    // 목표마다 [내가 친 명령, 모범 답안] 두 칸. 실패한 sl은 빠지고 `$`는 글자에 끼지 않는다.
    const boxes = await browser.execute(() =>
      [...document.querySelectorAll("dialog ol")].map((o) => o.textContent),
    );
    expect(boxes).toEqual(["whoami", "whoami", "ls", "ls", "cat welcome.txt", "cat ~/welcome.txt"]);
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
    await run("whoami && ls");
    await send("cat welcome.txt");
    await $("dialog").waitForExist({ timeout: 10_000 });
    await expect($("button=다음 스테이지")).toBeFocused();
    // 한 줄로 두 목표를 이루면 한 구역으로 묶인다.
    await expect($$("dialog section")).toBeElementsArrayOfSize(2);
    await expect($$("dialog h3")[0]).toHaveText(expect.stringContaining("1·2"));
    await browser.keys([Key.Enter]);
    await expect($("h1")).toHaveText("숨긴 쪽지 찾기");
  });

  it("미션 지도에서 방금 깬 줄에 도장이 찍히고 다음 줄이 풀린다. 다시 오면 없다", async () => {
    await terminalReady();
    for (const cmd of ["cd ~/Downloads", "cat .whisper"]) await run(cmd);
    await send("cd /tmp");
    await closeResult();
    await go("미션");
    await expect($$(".mark-slam")).toBeElementsArrayOfSize(2); // 아이콘과 문구
    await expect($$(".unlock-to")).toBeElementsArrayOfSize(2); // 아이콘과 문구
    // 중간 프레임: 도장이 내려오는 중이고 다음 줄은 아직 잠겨 있다.
    await browser.execute(() =>
      document.getAnimations().forEach((a) => {
        a.pause();
        a.currentTime = 150;
      }),
    );
    await shot("stamp-mid");
    await browser.execute(() => document.getAnimations().forEach((a) => a.finish()));
    await browser.pause(300);
    await shot("stamp-final");
    // 한 번 보여 줬으면 비워진다.
    await go("설정");
    await go("미션");
    await expect($('section[aria-label="Terminal"]')).toBeDisplayed();
    await expect($$(".mark-slam")).toBeElementsArrayOfSize(0);
    await expect($$(".unlock-to")).toBeElementsArrayOfSize(0);
  });
});
