import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { $, $$, expect } from "@wdio/globals";
import { appPid, go, killApp, percent, skipPluginWait } from "../helpers";

const screens = ["Dashboard", "Learning Center", "Practice Lab", "Progress", "Settings"];
// 버전의 원본은 루트 Cargo.toml 하나다.
const version = /^version = "(.+)"$/m.exec(
  readFileSync(path.resolve(import.meta.dirname, "../../Cargo.toml"), "utf8"),
)![1];

describe("첫 실행", () => {
  before(skipPluginWait);

  it("사이드바로 5개 화면을 오간다", async () => {
    for (const label of screens) await go(label);
  });

  it("Dashboard에 앱 이름과 버전을 표시한다", async () => {
    await go("Dashboard");
    await expect($('[data-testid="app-info"]')).toHaveText(`Hood v${version}`);
  });

  it("Learning Center에서 레슨 하나를 완료한다", async () => {
    expect(await percent()).toMatch(/^0% \d+개 중 0개 완료$/);
    await go("Learning Center");
    await $$('a[href^="/learning/course/"]')[0]!.click();
    await $$("ol a")[0]!.click();
    await $("button=학습 완료").click();
    await expect($('[role="status"]')).toHaveText("완료한 레슨입니다");
    expect(await percent()).toMatch(/^[1-9]\d*% \d+개 중 1개 완료$/);
  });

  // 서비스가 앱을 한 번만 띄우므로 프로세스를 끈다. 다음 spec 시작 때 서비스가 같은 데이터 폴더로 다시 띄운다.
  after(() => {
    writeFileSync(path.join(process.env.HOOD_E2E_DATA_DIR!, "pid"), appPid());
    killApp();
  });
});
