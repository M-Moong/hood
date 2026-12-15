import { readFileSync } from "node:fs";
import path from "node:path";
import { $, browser, expect } from "@wdio/globals";
import { Key } from "webdriverio";
import {
  appPid,
  go,
  rootFontSize,
  shot,
  skipPluginWait,
  term,
  terminalReady,
  trackCount,
  zoom,
} from "../helpers";

describe("같은 데이터 폴더로 다시 실행", () => {
  before(skipPluginWait);

  it("새 프로세스로 떴다", () => {
    const before = readFileSync(path.join(process.env.HOOD_E2E_DATA_DIR!, "pid"), "utf8");
    expect(appPid()).not.toBe(before);
  });

  it("화면 배율이 남아 있고 Cmd 0으로 100%가 된다", async () => {
    await browser.waitUntil(async () => Math.abs((await rootFontSize()) - 17.6) < 0.1);
    await zoom("0");
    await browser.waitUntil(async () => (await rootFontSize()) === 16);
  });

  it("이어하기가 다음 미션을 가리키고 진행이 남아 있다", async () => {
    await go("미션");
    await expect($("a=이어하기")).toHaveAttribute("href", "/missions/terminal-paths");
    expect(await trackCount("Terminal")).toBe("1/7");
    await shot("home-progress");
    await go("개념 도감");
    await expect($("aside article > h2")).toHaveText("터미널과 프롬프트");
    await shot("codex");
  });

  it("이어하기 하면 터미널 내역과 명령 기록이 남아 있다", async () => {
    await go("미션");
    await $("a=이어하기").click();
    await terminalReady();
    await expect(term()).toHaveText(expect.stringContaining("echo resume-check"));
    await expect(term()).not.toHaveText(expect.stringContaining("connecting"));
    await shot("resume-after-restart");
    await browser.keys([Key.ArrowUp]);
    await expect(term()).toHaveText(
      expect.stringMatching(/\$\s+echo resume-check[\s\S]*\$\s+echo resume-check/),
    );
    await browser.keys([Key.Ctrl, "c"]);
  });
});
