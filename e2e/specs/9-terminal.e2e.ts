import { $, browser, expect } from "@wdio/globals";
import { go, send, shot, skipPluginWait, term, terminalReady } from "../helpers";

// 내장 WebDriver의 `getText`는 행 사이에 줄바꿈을 넣지 않아 행 요소를 직접 읽는다.
const rows = () =>
  browser.execute(() =>
    [...document.querySelectorAll(".xterm-rows > div")].map((row) =>
      row.textContent!.replaceAll("\u00a0", " ").trimEnd(),
    ),
  );
const has = (line: string) =>
  browser.waitUntil(async () => (await rows()).includes(line), {
    timeoutMsg: `"${line}" 줄이 나오지 않음`,
  });

/** Enter 없이 붙여넣기만 한다. */
const paste = (text: string) =>
  browser.execute((t) => {
    const dt = new DataTransfer();
    dt.setData("text/plain", t);
    const input = document.querySelector<HTMLTextAreaElement>(".xterm-helper-textarea")!;
    input.focus();
    input.dispatchEvent(new ClipboardEvent("paste", { clipboardData: dt, bubbles: true }));
  }, text);

/** WebDriver의 수식 키는 웹뷰에 닿지 않아 keydown을 직접 보낸다. */
const ctrl = (key: string) =>
  browser.execute((k) => {
    document.querySelector(".xterm-helper-textarea")!.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: k,
        keyCode: k.toUpperCase().charCodeAt(0),
        ctrlKey: true,
        bubbles: true,
        cancelable: true,
      }),
    );
  }, key);

const wheel = (deltaY: number) =>
  browser.execute((dy) => {
    document
      .querySelector(".xterm-screen")!
      .dispatchEvent(new WheelEvent("wheel", { deltaY: dy, bubbles: true, cancelable: true }));
  }, deltaY);

const names = Array.from({ length: 24 }, (_, i) => `report-${String(i + 1).padStart(2, "0")}.log`);

/** `ls`를 새 화면에서 치고 목록이 차지한 줄을 돌려준다. */
async function list() {
  await send("clear");
  await send("ls");
  await browser.waitUntil(async () => (await rows()).some((l) => l.includes(names[23]!)));
  return (await rows()).filter((l) => l.includes("report-"));
}

describe("터미널: ls 여러 칸·거슬러 보기·여러 줄 붙여넣기", () => {
  before(async () => {
    await skipPluginWait();
    await go("미션");
    // 혼자 돌리면 첫 실행 화면이다.
    const first = $("button=첫 미션 시작");
    if (await first.isExisting()) await first.click();
    // 앞 spec의 진행도가 있으면 지도에 같은 미션 링크가 둘이다.
    else await $$('a[href="/missions/terminal-first-steps"]')[0]!.click();
    await terminalReady();
    await send(`mkdir -p ~/e2eterm; cd ~/e2eterm; touch ${names.join(" ")}`);
  });

  after(() => browser.setWindowSize(1280, 800));

  it("ls는 창 너비에 맞춰 세로 먼저 여러 칸으로 낸다", async () => {
    const counts: number[] = [];
    for (const width of [1100, 1600, 1920]) {
      await browser.setWindowSize(width, 800);
      await browser.pause(500);
      const lines = await list();
      expect(lines[0]!.trim().startsWith(names[0]!)).toBe(true);
      if (lines.length > 1) expect(lines[1]!.trim().startsWith(names[1]!)).toBe(true);
      expect(lines.join(" ").trim().split(/\s+/)).toHaveLength(24);
      counts.push(lines.length);
      await shot(`terminal-ls-${width}`);
    }
    console.log("ls 줄 수", JSON.stringify(counts));
    expect(counts[0]!).toBeLessThan(24);
    expect(counts[2]!).toBeLessThan(counts[0]!);
    await browser.setWindowSize(1280, 800);
    await browser.pause(500);
  });

  it("긴 출력은 처음까지 거슬러 볼 수 있다", async () => {
    await send("clear");
    await send("echo top-marker; seq 1 3000");
    await has("3000");
    await wheel(-1_000_000);
    await has("top-marker");
    await shot("terminal-scrollback");
    await wheel(1_000_000);
    await has("3000");
  });

  it("여러 줄 붙여넣기는 Enter 전에는 실행하지 않고, for 문까지 차례로 실행한다", async () => {
    await send("clear");
    await paste("echo p-$((1+1))\nfor i in a b; do\necho loop-$i\ndone\n");
    await has("done");
    expect(await rows()).not.toContain("p-2");
    await shot("terminal-paste-pending");
    await browser.keys(["Enter"]);
    await has("loop-b");
    const screen = await rows();
    expect(screen.indexOf("p-2")).toBeLessThan(screen.indexOf("loop-a"));
    await shot("terminal-paste-run");
  });

  it("Ctrl+C는 붙여넣은 여러 줄을 버린다", async () => {
    await send("clear");
    await paste("echo drop-$((1+1))\necho drop-$((2+2))");
    await ctrl("c");
    await send("echo kept-$((3+3))");
    await has("kept-6");
    const screen = await rows();
    expect(screen).not.toContain("drop-2");
    expect(screen).not.toContain("drop-4");
  });

  it("붙여넣기 도중 열린 less·nano를 닫으면 남은 줄을 이어 실행한다", async () => {
    for (const [command, footer, close] of [
      ["less ../welcome.txt", "q 나가기", () => paste("q")],
      ["nano note.txt", "^X", () => ctrl("x")],
    ] as const) {
      await send("clear");
      await send(`${command}\necho after-$((4+4))`);
      await browser.waitUntil(async () => (await term().getText()).includes(footer));
      expect(await rows()).not.toContain("after-8");
      await shot(`terminal-paste-${command.split(" ")[0]}`);
      await close();
      await has("after-8");
    }
  });

  it("한글이 든 여러 줄 붙여넣기는 통째로 거절하고 안내한다", async () => {
    await send("clear");
    await paste("echo ok-$((5+5))\necho 안녕");
    await expect($('[role="group"][aria-label="가상 터미널"] [role="status"]')).toHaveText(
      expect.stringMatching(/한\/영 키|영문/),
    );
    await shot("terminal-paste-hangul");
    await send("echo next-$((6+6))");
    await has("next-12");
    expect(await rows()).not.toContain("ok-10");
  });
});
