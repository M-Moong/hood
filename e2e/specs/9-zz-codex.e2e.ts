// 9-missing 뒤에 돈다: 진행 기록을 통째로 바꾼다.
import { $, $$, browser, expect } from "@wdio/globals";
import { go, shot, skipPluginWait, zoom } from "../helpers";

const terminal = [
  "first-steps",
  "paths",
  "files",
  "cleanup",
  "read-perms",
  "chmod",
  "pipes",
  "hoodinal",
].map((n) => `terminal-${n}`);
const logs = ["places", "head-tail", "line", "noise", "count", "rank", "timeline", "hoodlog"].map(
  (n) => `log-${n}`,
);

/** 앞의 것부터 차례로 얻은 상태로 바꾸고 도감을 다시 연다. */
async function progress(ids: string[]) {
  const content = JSON.stringify({
    formatVersion: 2,
    exportedAt: 0,
    missions: ids.map((missionId, i) => ({ missionId, at: i + 1, assisted: false })).reverse(),
    settings: { zoom: 100, progressView: "cards" },
  });
  await go("미션");
  await browser.execute(
    (c) =>
      (
        window as unknown as { __TAURI__: { core: { invoke: (n: string, a: object) => unknown } } }
      ).__TAURI__.core.invoke("import_progress", { content: c }),
    content,
  );
  await go("개념 도감");
}

async function resize(width: number, height: number) {
  await browser.setWindowSize(width, height);
  await browser.waitUntil(
    async () => Math.abs((await browser.execute(() => innerWidth)) - width) < 3,
    { timeoutMsg: `창 너비 ${width}로 바뀌지 않음` },
  );
}

/** 가로로 넘친 도감 칸·카드와, 높이가 서로 다른 카드. */
const layout = () =>
  browser.execute(() => {
    // 코드 블록(pre)은 좁으면 가로로 스크롤해도 된다.
    const boxes = [
      ...document.querySelectorAll<HTMLElement>(
        "main aside, main aside *:not(pre, pre *), main ul",
      ),
    ];
    const tiles = [...document.querySelectorAll<HTMLElement>("main section li > *")];
    return {
      wide: boxes
        .filter((el) => el.clientWidth > 0 && el.scrollWidth > el.clientWidth + 1)
        .map((el) => el.outerHTML.slice(0, 80)),
      cut: tiles
        .flatMap((t) => [...t.querySelectorAll<HTMLElement>("code, .line-clamp-2")])
        .filter(
          (el) => el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1,
        )
        .map((el) => el.textContent),
      heights: [...new Set(tiles.map((t) => Math.round(t.getBoundingClientRect().height)))],
      bands: [
        ...new Set(
          [...document.querySelectorAll("main button > span:first-child")].map((s) =>
            Math.round(s.getBoundingClientRect().height),
          ),
        ),
      ],
      page:
        document.querySelector("main")!.scrollHeight - document.querySelector("main")!.clientHeight,
    };
  });

describe("개념 도감", () => {
  before(skipPluginWait);

  after(async () => {
    await zoom("0");
    await resize(1280, 828);
  });

  it("카드가 없으면 첫 미션으로 안내한다", async () => {
    await resize(1280, 828);
    await progress([]);
    await expect($("aside").$("a=첫 미션 시작")).toHaveAttribute(
      "href",
      "/missions/terminal-first-steps",
    );
    await expect($$("main section button")).toBeElementsArrayOfSize(0);
    await shot("codex-empty");
  });

  it("일부를 얻으면 최근 카드가 선택되고 키보드로 다른 카드를 고른다", async () => {
    await progress([...terminal.slice(0, 5), "log-places"]);
    await expect($("aside article > h2")).toHaveText("로그");
    await progress(terminal.slice(0, 5));
    await expect($("aside article > h2")).toHaveText("권한 10글자 읽기");
    await expect($("aside").$("a=STAGE 05 다시 풀기")).toBeExisting();
    await expect($$("div=STAGE 06을 깨면 열림")).toBeElementsArrayOfSize(3);
    await shot("codex-partial");
    const first = (await $$("main section button").getElements())[0]!;
    await browser.execute((el) => (el as unknown as HTMLElement).focus(), first);
    await shot("codex-focus");
    await first.click();
    await expect(first).toHaveAttribute("aria-pressed", "true");
    await expect($("aside article > h2")).toHaveText("터미널과 프롬프트");
  });

  it("전부 얻으면 19장이 같은 높이이고, 어떤 크기·배율에서도 넘치지 않는다", async () => {
    await progress([...terminal, ...logs]);
    await expect($$("main section button")).toBeElementsArrayOfSize(19);
    for (const [width, height, name] of [
      [1100, 628, "codex-1100x600"],
      [1280, 828, "codex-all"],
      [1920, 1108, "codex-1920"],
    ] as const) {
      await resize(width, height);
      const m = await layout();
      expect([name, m.wide, m.cut, m.heights.length, m.bands.length, m.page]).toEqual([
        name,
        [],
        [],
        1,
        1,
        0,
      ]);
      await shot(name);
    }
    for (const [width, height, name] of [
      [1280, 828, "codex-zoom150"],
      [1100, 628, "codex-1100x600-zoom150"],
    ] as const) {
      await resize(width, height);
      for (let i = 0; i < 5; i++) await zoom("+");
      await browser.pause(1200); // 배율 토스트가 사라질 때까지.
      const m = await layout();
      expect([name, m.wide, m.cut, m.heights.length, m.page]).toEqual([name, [], [], 1, 0]);
      await shot(name);
      await zoom("0");
    }
  });

  it("1280x800에서 ls -l 예시는 한 줄에 한 파일이고, 좁으면 코드 블록만 스크롤한다", async () => {
    await resize(1280, 828);
    await browser.pause(1200); // 배율 토스트가 사라질 때까지.
    // [카드 순번, 파일 이름]: 권한 읽기, chmod, /var/log.
    for (const [index, name] of [
      [4, "permission-letters"],
      [5, "chmod-numbers"],
      [10, "log-folder"],
    ] as const) {
      await (await $$("main section button").getElements())[index]!.click();
      const overflow = await browser.execute(() =>
        [...document.querySelectorAll("main aside pre")]
          .filter((pre) => /^-[r-]/m.test(pre.textContent ?? ""))
          .map((pre) => pre.scrollWidth - pre.clientWidth),
      );
      expect(overflow.length).toBeGreaterThan(0);
      expect(Math.max(...overflow)).toBeLessThanOrEqual(0);
      await browser.execute(() =>
        document.querySelector("main aside pre")!.scrollIntoView({ block: "center" }),
      );
      await shot(`codex-ls-${name}`);
    }
    await resize(1100, 628);
    for (let i = 0; i < 5; i++) await zoom("+");
    const scrolled = await browser.execute(() => {
      const pre = [...document.querySelectorAll<HTMLElement>("main aside pre")].find((el) =>
        /^-r/m.test(el.textContent ?? ""),
      )!;
      pre.focus();
      pre.scrollLeft = 40;
      return [document.activeElement === pre, pre.scrollLeft];
    });
    expect(scrolled).toEqual([true, 40]);
    await zoom("0");
  });

  it("같이 쓰던 본문을 나눈 카드는 자기 주제로 시작한다", async () => {
    await resize(1280, 828);
    for (const [index, heading, name] of [
      [3, "파일 하나 지우기", "rm-no-undo"],
      [2, "만들기", "make-and-move"],
      [17, "같은 IP를 두 파일에서 찾기", "log-join"],
    ] as const) {
      const tiles = await $$("main section button").getElements();
      await tiles[index]!.click();
      await expect($("aside").$(`h2=${heading}`)).toBeExisting();
      await shot(`codex-card-${name}`);
    }
  });

  it("19개 카드의 조각 그림마다 강조가 하나이고 화면에 담긴다", async () => {
    await resize(1100, 628);
    await browser.pause(1200); // 배율 토스트가 사라질 때까지.
    const tiles = await $$("main section button").getElements();
    for (let i = 0; i < tiles.length; i++) {
      const tile = tiles[i]!;
      await tile.click();
      await expect(tile).toHaveAttribute("aria-pressed", "true");
      expect(await $$("aside ul[aria-label='조각 그림'] li .border-accent").length).toBe(1);
      expect((await layout()).wide).toEqual([]);
      await shot(`codex-fig-${String(i + 1).padStart(2, "0")}`);
    }
  });
});
