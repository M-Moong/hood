import { $, browser, expect } from "@wdio/globals";
import { Key } from "webdriverio";
import { go, run, shot, skipPluginWait, term, terminalReady } from "../helpers";

const open = async () => {
  await go("미션");
  await $('a[href="/missions/terminal-chmod"]').click();
};
const text = () => term().getText();
const waitFor = (part: string) =>
  browser.waitUntil(async () => (await term().isExisting()) && (await text()).includes(part), {
    timeout: 10_000,
    interval: 50,
  });

describe("시작 연출과 이어하기", () => {
  before(skipPluginWait);

  it("새 미션은 연출을 보여 주고, 아무 키로 건너뛴다", async () => {
    await open();
    await waitFor("loading mission");
    expect(await text()).not.toContain("student@");
    await shot("intro-middle");
    await browser.keys(["x"]);
    await waitFor("student@");
    expect(await text()).toContain("STAGE 0");
    // 건너뛰는 키는 명령 줄에 남지 않는다.
    expect((await text()).trimEnd()).toMatch(/\$$/);
    await shot("intro-end");
  });

  it("다시 들어오면 연출 없이 내역이 남고, 처음부터 다시 하면 지워진다", async () => {
    await run("mkdir keepme");
    await run("ls");
    await go("홈");
    await open();
    await terminalReady();
    expect(await text()).toContain("mkdir keepme");
    expect(await text()).not.toContain("connecting");
    await shot("resume");
    await run("ls");
    await expect(term()).toHaveText(expect.stringContaining("keepme"));

    await $("button=처음부터 다시").click();
    await $("button=초기화").click();
    await waitFor("connecting");
    await browser.keys([Key.Enter]);
    await waitFor("student@");
    expect(await text()).not.toContain("keepme");
  });
});
