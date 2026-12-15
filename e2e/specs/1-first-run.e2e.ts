import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { $, browser, expect } from "@wdio/globals";
import {
  appPid,
  closeResult,
  go,
  killApp,
  run,
  shot,
  skipPluginWait,
  terminalReady,
  zoom,
} from "../helpers";

// 버전의 원본은 루트 Cargo.toml 하나다.
const version = /^version = "(.+)"$/m.exec(
  readFileSync(path.resolve(import.meta.dirname, "../../Cargo.toml"), "utf8"),
)![1];

describe("첫 실행", () => {
  before(skipPluginWait);

  it("첫 화면인 미션에 HoodMan 소개와 앱 버전이 보인다", async () => {
    await expect($("button=첫 미션 시작")).toBeDisplayed();
    await expect($('[data-testid="app-info"]')).toHaveText(`Hoodv${version}`);
    await shot("home-first-run");
  });

  it("바로 첫 미션을 시작해 힌트 없이 성공한다", async () => {
    await $("button=첫 미션 시작").click();
    await expect($("h1")).toHaveText("나는 누구인가");
    await terminalReady();

    const toggle = $("button*=개념 카드");
    const card = $("h3=터미널과 프롬프트");
    const more = $("button=더 보기");
    await toggle.scrollIntoView();
    await expect(card).not.toBeDisplayed();
    await shot("concept-card-a-closed");
    await toggle.click();
    await expect(card).toBeDisplayed();
    await more.click();
    await expect(more).toHaveAttribute("aria-expanded", "true");
    await more.click();
    await browser.pause(300); // 전환(200ms)이 끝난 화면을 남긴다.
    await toggle.scrollIntoView();
    await shot("concept-card-a-open");
    await toggle.click();
    await expect(card).not.toBeDisplayed();

    await run("sl");
    await expect($('[data-testid="hoodman-reaction"]')).toHaveText(
      expect.stringContaining("손가락이 꼬였군"),
    );
    for (const cmd of ["whoami", "ls", "cat welcome.txt"]) await run(cmd);
    await expect($("h2=완료")).toBeDisplayed();
    await closeResult();
    await shot("mission-success");
    await $("h2=완료").scrollIntoView();
    await shot("grade-done-card");
    await go("미션");
    await shot("grade-done-progress");
  });

  it("개념 도감에 카드가 추가된다", async () => {
    await go("개념 도감");
    await expect($("aside article > h2")).toHaveText("터미널과 프롬프트");
    await expect($("aside").$("a=STAGE 01 다시 풀기")).toBeExisting();
  });

  it("다음 미션에 입력해 두고 앱을 끈다(2번에서 복원 확인)", async () => {
    await go("미션");
    await $("a=이어하기").click();
    await terminalReady();
    await run("echo resume-check");
    await zoom("+"); // 2번에서 재시작 뒤에도 남는지 확인한다.
    await expect($('[role="status"].fixed')).toHaveText("110%");
    await browser.pause(300); // 저장이 끝나기를 기다린다.
  });

  // 서비스가 앱을 한 번만 띄우므로 프로세스를 끈다. 다음 spec 시작 때 서비스가 같은 데이터 폴더로 다시 띄운다.
  after(() => {
    writeFileSync(path.join(process.env.HOOD_E2E_DATA_DIR!, "pid"), appPid());
    killApp();
  });
});
