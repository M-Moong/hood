import { $, browser, expect } from "@wdio/globals";
import { go, run, shot, skipPluginWait, term, terminalReady } from "../helpers";

const toast = () => $('[role="group"][aria-label="가상 터미널"] [role="status"]');
const lastLine = async () => (await term().getText()).trimEnd().split("\n").pop()!;

// WebDriver는 IME를 켤 수 없어 입력기가 내는 이벤트를 흉내 낸다.
const ime = (flow: "composition" | "input") =>
  browser.execute((kind) => {
    const t = document.querySelector<HTMLTextAreaElement>(".xterm-helper-textarea")!;
    t.focus();
    const input = (inputType: string, data: string) => {
      t.value = data;
      t.dispatchEvent(new InputEvent("input", { inputType, data, bubbles: true, composed: true }));
    };
    const key = () =>
      t.dispatchEvent(new KeyboardEvent("keydown", { keyCode: 229, bubbles: true }));
    if (kind === "composition") {
      key();
      t.dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
      t.dispatchEvent(new CompositionEvent("compositionupdate", { data: "ㅎ", bubbles: true }));
      input("insertCompositionText", "한");
      t.dispatchEvent(new CompositionEvent("compositionend", { data: "한", bubbles: true }));
    } else {
      // macOS 웹뷰: composition 없이 input이 keydown보다 먼저 온다.
      input("insertText", "ㅎ");
      key();
      input("insertReplacementText", "하");
      key();
    }
  }, flow);

describe("터미널 한글 입력", () => {
  before(async () => {
    await skipPluginWait();
    await go("미션");
    await $('a[href="/missions/terminal-first-steps"]').click();
    await terminalReady();
  });

  for (const flow of ["composition", "input"] as const) {
    it(`${flow} 흐름: 토스트 하나만 뜨고 명령 줄은 비어 있다`, async () => {
      const screen = await term().getText();
      await ime(flow);
      await ime(flow);
      await expect(toast()).toHaveText(expect.stringMatching(/한\/영 키|영문/));
      expect(await toast().$$("p").length).toBe(1);
      expect(await lastLine()).toMatch(/\$$/);
      // 빈 프롬프트가 더 찍히지 않는다.
      expect(await term().getText()).toBe(screen);
      await shot(`hangul-${flow}`);
      await toast().$("p").waitForExist({ reverse: true, timeout: 5_000 });
    });
  }

  it("한글 붙여넣기도 같은 처리이고, 영문은 그대로 실행된다", async () => {
    await browser.execute(() => {
      const dt = new DataTransfer();
      dt.setData("text/plain", "echo 안녕");
      document
        .querySelector(".xterm-helper-textarea")!
        .dispatchEvent(new ClipboardEvent("paste", { clipboardData: dt, bubbles: true }));
    });
    await expect(toast()).toHaveText(expect.stringMatching(/한\/영 키|영문/));
    expect(await lastLine()).toMatch(/\$$/);
    await run("pwd");
    await expect(term()).toHaveText(expect.stringContaining("/home/student"));
  });
});
