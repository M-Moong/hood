import { readFileSync } from "node:fs";
import path from "node:path";
import { $, expect } from "@wdio/globals";
import { appPid, go, percent, skipPluginWait } from "../helpers";

describe("같은 데이터 폴더로 다시 실행", () => {
  before(skipPluginWait);

  it("새 프로세스로 떴다", () => {
    const before = readFileSync(path.join(process.env.HOOD_E2E_DATA_DIR!, "pid"), "utf8");
    expect(appPid()).not.toBe(before);
  });

  it("진행률이 남아 있다", async () => {
    expect(await percent()).toMatch(/^[1-9]\d*% \d+개 중 1개 완료$/);
  });

  it("Progress에서 전체 초기화(2단계 확인)하면 0%가 된다", async () => {
    await go("Progress");
    await $("button=전체 초기화").click();
    await $("button=계속").click();
    await $("button=모두 삭제").click();
    await expect($("button=전체 초기화")).toBeDisplayed();
    expect(await percent()).toMatch(/^0% \d+개 중 0개 완료$/);
  });
});
