import { $, $$, browser, expect } from "@wdio/globals";
import { Key } from "webdriverio";
import { go, skipPluginWait } from "../helpers";

const term = () => $(".xterm-rows");
const prompts = async () => ((await term().getText()).match(/student@/g) ?? []).length;

/**
 * 명령 한 줄을 입력하고 프롬프트가 다시 나올 때까지 기다린다(처리 중 입력은 버려진다).
 * WebDriver의 키 입력은 macOS 웹뷰에서 공백·대문자가 xterm에 닿지 않아, 글자는 붙여넣기로 넣고 Enter만 키로 보낸다.
 */
async function run(line: string) {
  const before = await prompts();
  await browser.execute((text) => {
    const dt = new DataTransfer();
    dt.setData("text/plain", text);
    const paste = new ClipboardEvent("paste", {
      clipboardData: dt,
      bubbles: true,
      cancelable: true,
    });
    document.querySelector(".xterm-helper-textarea")!.dispatchEvent(paste);
  }, line);
  await browser.keys([Key.Enter]);
  await browser.waitUntil(async () => (await prompts()) > before, {
    timeoutMsg: `"${line}" 뒤에 프롬프트가 나오지 않음`,
  });
}

async function open(title: string) {
  await go("Practice Lab");
  await $(`a*=${title}`).click();
  await term().waitForExist({ timeout: 10_000 });
  await browser.waitUntil(async () => (await prompts()) > 0);
}

const done = (n: number, total: number) => expect($("h2*=목표")).toHaveText(`목표 (${n}/${total})`);

describe("Practice Lab", () => {
  before(skipPluginWait);

  it("터미널 기초 실습의 목표를 모두 달성한다", async () => {
    await open("터미널 기초");
    await done(0, 5);
    for (const cmd of [
      "ls -a",
      "cat .hoodman-note",
      "cd Downloads",
      "mkdir ~/Documents/reports",
      "mv report.txt ~/Documents/reports/",
      "chmod 600 ~/Documents/secret.txt",
    ])
      await run(cmd);
    await done(5, 5);
    await expect($("p*=모든 목표를 달성했습니다")).toBeDisplayed();
  });

  it("초기화(확인 후)하면 파일시스템이 처음으로 돌아간다", async () => {
    await $("button=처음부터 다시").click();
    await $("button=초기화").click();
    await done(0, 5);
    await browser.waitUntil(async () => (await prompts()) === 1);
    await run("ls Downloads");
    await expect(term()).toHaveText(expect.stringContaining("report.txt"));
    await run("ls Documents");
    expect(await term().getText()).not.toContain("reports");
  });

  it("auth.log 실습을 끝까지 푼다", async () => {
    await open("auth.log");
    await done(0, 4);
    for (const cmd of [
      "head -n 5 /var/log/auth.log",
      "grep Failed /var/log/auth.log | wc -l",
      "echo 203.0.113.77 > answer.txt",
      "echo deploy > account.txt",
    ])
      await run(cmd);
    await done(4, 4);
  });

  it("두 실습이 목록과 Progress에 완료로 표시된다", async () => {
    await go("Practice Lab");
    await expect($$("span=완료")).toBeElementsArrayOfSize(2);
    await go("Progress");
    const history = await $$("ul li").map((li) => li.getText());
    expect(history.filter((t) => /터미널 기초|auth\.log/.test(t))).toHaveLength(2);
  });
});
