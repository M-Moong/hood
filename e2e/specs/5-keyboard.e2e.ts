import { $, browser, expect } from "@wdio/globals";
import { Key } from "webdriverio";
import { go, run, skipPluginWait, term, terminalReady } from "../helpers";

const focused = () => browser.execute(() => document.activeElement?.textContent?.trim() ?? "");

/** Tab을 눌러 글자가 `text`로 시작하는 요소에 포커스가 올 때까지 간다. */
async function tabTo(text: string) {
  for (let i = 0; i < 30; i++) {
    await browser.keys([Key.Tab]);
    if ((await focused()).startsWith(text)) return;
  }
  throw new Error(`Tab으로 "${text}"에 닿지 못함`);
}

describe("키보드만으로 조작", () => {
  before(skipPluginWait);

  it("건너뛰기 링크·터미널 탈출(Shift+Tab)·확인 칸 Esc가 동작한다", async () => {
    await $("body").click();
    await tabTo("본문으로 건너뛰기");
    await browser.keys([Key.Enter]);
    await browser.waitUntil(
      async () => (await browser.execute(() => document.activeElement?.id)) === "main",
      { timeoutMsg: "Enter 뒤 본문에 포커스가 오지 않음" },
    );

    await go("미션");
    await $('a[href="/missions/terminal-first-steps"]').click();
    await terminalReady();

    // Tab은 파일 이름을 완성하고 포커스는 터미널에 남는다.
    const inTerminal = () => browser.execute(() => !!document.activeElement?.closest(".xterm"));
    await run("whoami");
    await browser.execute(() => {
      const dt = new DataTransfer();
      dt.setData("text/plain", "cat wel");
      document
        .querySelector(".xterm-helper-textarea")!
        .dispatchEvent(new ClipboardEvent("paste", { clipboardData: dt, bubbles: true }));
    });
    await browser.keys([Key.Tab]);
    await browser.waitUntil(async () => (await term().getText()).includes("welcome.txt"), {
      timeoutMsg: "Tab이 파일 이름을 완성하지 않음",
    });
    expect(await inTerminal()).toBe(true);
    // Esc로 터미널 밖으로 나간다.
    await browser.keys([Key.Escape]);
    expect(await inTerminal()).toBe(false);
    await browser.execute(() =>
      document.querySelector<HTMLElement>(".xterm-helper-textarea")!.focus(),
    );

    // 터미널에 포커스가 있는 상태에서 Shift+Tab으로 나온다.
    for (let i = 0; i < 5 && !(await focused()).startsWith("다시하기"); i++)
      await browser.keys([Key.Shift, Key.Tab]);
    await browser.keys([Key.Enter]);
    expect(await focused()).toBe("취소");
    await browser.keys([Key.Escape]);
    await browser.waitUntil(async () => (await focused()) === "다시하기");
    await expect($("button=초기화")).not.toExist();
  });
});
