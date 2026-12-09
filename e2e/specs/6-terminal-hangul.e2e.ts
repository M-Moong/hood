import { mkdirSync } from "node:fs";
import path from "node:path";
import { $, browser, expect } from "@wdio/globals";
import { go, skipPluginWait } from "../helpers";

describe("터미널 한글 폭", () => {
  before(skipPluginWait);

  it("한글이 2칸 폭을 거의 채워 글자 사이가 벌어지지 않는다", async () => {
    await go("Practice Lab");
    await $("a*=터미널 기초").click();
    await $(".xterm-rows").waitForExist({ timeout: 10_000 });
    await browser.waitUntil(async () => (await $(".xterm-rows").getText()).includes("왔군"));
    // xterm DOM 렌더러는 한글 글리프가 2칸보다 좁으면 그만큼을 letter-spacing으로 채운다.
    const gap = await browser.execute(() => {
      const span = [...document.querySelectorAll(".xterm-rows span")].find((s) =>
        s.textContent?.includes("왔군"),
      );
      return parseFloat((span as HTMLElement).style.letterSpacing);
    });
    expect(gap).toBeLessThan(1.5);
    const dir = path.resolve(import.meta.dirname, "..", "screenshots");
    mkdirSync(dir, { recursive: true });
    await browser.saveScreenshot(path.join(dir, "hangul-after.png"));
  });
});
