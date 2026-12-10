import { $, expect } from "@wdio/globals";
import { go, run, shot, skipPluginWait, terminalReady, trackCount } from "../helpers";

describe("전체 초기화 후 확인 미션", () => {
  before(skipPluginWait);

  it("전체 초기화(2단계 확인)하면 첫 실행 화면으로 돌아간다", async () => {
    await go("설정");
    await $("button=전체 초기화").click();
    await $("button=계속").click();
    await $("button=모두 삭제").click();
    await expect($("button=전체 초기화")).toBeDisplayed();
    await go("진행도");
    expect(await trackCount("터미널")).toBe("0/6");
    await go("홈");
    await expect($("button=첫 미션 시작")).toBeDisplayed();
  });

  it("확인 미션을 통과하면 트랙을 건너뛴다", async () => {
    await $("button=이미 안다면: 확인 미션").click();
    await terminalReady();
    await shot("intro-end-boss");
    for (const cmd of [
      "ls -a",
      "cat .hoodman-note",
      "mkdir Documents/reports",
      "mv Downloads/report.txt Documents/reports/",
      "rm Downloads/old-notes.txt",
      "chmod 600 Documents/secret.txt",
    ])
      await run(cmd);
    await expect($("h2=혼자 완료")).toBeDisplayed();
    await go("미션");
    expect(await trackCount("터미널")).toBe("6/6");
    await expect($('a[href="/missions/terminal-first-steps"]')).toHaveText(
      expect.stringContaining("건너뜀"),
    );
  });
});
