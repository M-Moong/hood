// 9-missing 뒤에 돈다: 진행 기록을 통째로 바꾼다.
import { $, $$, browser, expect } from "@wdio/globals";
import { go, send, shot, skipPluginWait, terminalReady, zoom } from "../helpers";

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
      columns: getComputedStyle(
        document.querySelector("main section ul")!,
      ).gridTemplateColumns.split(" ").length,
      heights: [...new Set(tiles.map((t) => Math.round(t.getBoundingClientRect().height)))],
      bands: [
        ...new Set(
          [...document.querySelectorAll("main button > span:first-child")].map((s) =>
            Math.round(s.getBoundingClientRect().height),
          ),
        ),
      ],
      total:
        document.querySelector<HTMLElement>("main aside")!.parentElement!.parentElement!
          .offsetWidth,
      page:
        document.querySelector("main")!.scrollHeight - document.querySelector("main")!.clientHeight,
    };
  });

/** ls -l을 실행해, 권한 줄마다 파일 이름까지 한 행에 들어 있는지(이어진 조각 행이 없는지) 본다. */
async function lsOneRowPerFile() {
  await send("ls -l ~/share");
  // 확대하면 터미널이 낮아 프롬프트가 화면 밖으로 밀리므로, 프롬프트 수 대신 파일 줄을 기다린다.
  const rows = () =>
    browser.execute(() =>
      [...document.querySelectorAll(".xterm-rows > div")]
        .map((r) => r.textContent ?? "")
        .filter((r) => /^[-d][rwx-]{9} /.test(r)),
    );
  await browser.waitUntil(async () => (await rows()).length > 0, { timeoutMsg: "ls -l 출력 없음" });
  for (const r of await rows()) expect(r).toMatch(/\d\d:\d\d \S+\s*$/);
}

/** 미션 화면 개념 카드의 ls -l 코드 블록 넘침·막대 높이, 짧은 인라인 코드가 두 줄로 갈라졌는지, 터미널 열 수. */
const missionLs = () =>
  browser.execute(() => {
    const pre = [...document.querySelectorAll<HTMLElement>("aside[aria-label] pre")].find((p) =>
      /^-rw/m.test(p.textContent ?? ""),
    )!;
    const screen = document.querySelector<HTMLElement>(".xterm-screen")!;
    const rows = document.querySelector<HTMLElement>(".xterm-rows")!;
    const ctx = document.createElement("canvas").getContext("2d")!;
    ctx.font = `${getComputedStyle(rows).fontSize} ${getComputedStyle(rows).fontFamily}`;
    return {
      overflow: pre.scrollWidth - pre.clientWidth,
      bar: pre.offsetHeight - pre.clientHeight,
      cols: Math.floor(screen.offsetWidth / ctx.measureText("W").width),
      shortCodeTall: [
        ...document.querySelectorAll<HTMLElement>("aside[aria-label] :not(pre) > code"),
      ]
        .filter(
          (c) =>
            (c.textContent ?? "").length <= 12 &&
            c.offsetHeight > 2.4 * parseFloat(getComputedStyle(c).fontSize),
        )
        .map((c) => c.textContent),
    };
  });

describe("개념 도감", () => {
  before(async () => {
    await skipPluginWait();
    // 웹뷰 저장소는 실행 사이에 남는다. 앞서 실패한 실행의 폭이 섞이지 않게 지운다.
    await browser.execute(() => localStorage.removeItem("hood.codexPanelWidth"));
  });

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
    await expect($$("div=STAGE 06을 깨면 열림")).toBeElementsArrayOfSize(5);
    await expect($$("div=STAGE 06에서 함께 열림")).toBeElementsArrayOfSize(2);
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
      [1100, 628, "codex-wide-1100x600"],
      [1280, 828, "codex-wide-1280x800"],
      [1920, 1108, "codex-wide-1920x1080"],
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
      expect(m.columns).toBeGreaterThanOrEqual(2);
      // 기본 폭: 도감 영역의 절반, 최소 33rem, 최대 52rem.
      expect(
        await browser.execute(() => {
          const p = document.querySelector("main aside")!.parentElement!;
          return [
            localStorage.getItem("hood.codexPanelWidth"),
            p.offsetWidth,
            p.parentElement!.offsetWidth,
          ];
        }),
      ).toEqual([null, Math.min(Math.max(Math.round(m.total / 2), 528), 832), m.total]);
      await shot(name);
    }
    for (const [width, height, name] of [
      [1280, 828, "codex-wide-zoom150"],
      [1100, 628, "codex-wide-1100x600-zoom150"],
    ] as const) {
      await resize(width, height);
      for (let i = 0; i < 5; i++) await zoom("+");
      await browser.pause(1200); // 배율 토스트가 사라질 때까지.
      const m = await layout();
      expect([name, m.wide, m.cut, m.heights.length, m.page]).toEqual([name, [], [], 1, 0]);
      // 본문 칸이 33rem 아래로 못 좁아져 확대하면 카드 열이 한 줄까지 줄 수 있다.
      expect(m.columns).toBeGreaterThanOrEqual(1);
      await shot(name);
      await zoom("0");
    }
  });

  it("경계선을 끌거나 키보드로 본문 폭을 바꾸고, 다시 들어와도 남는다", async () => {
    await resize(1280, 828);
    await browser.pause(1200); // 배율 토스트가 사라질 때까지.
    const width = () =>
      browser.execute(() => document.querySelector<HTMLElement>("main aside")!.offsetWidth);
    const half = await width();
    await browser.execute(() => {
      const handle = document.querySelector<HTMLElement>('main [role="separator"]')!;
      const x = handle.getBoundingClientRect().x;
      const fire = (el: EventTarget, type: string, clientX: number) =>
        el.dispatchEvent(new PointerEvent(type, { clientX, button: 0, bubbles: true }));
      fire(handle, "pointerdown", x);
      fire(window, "pointermove", x + 80);
      fire(window, "pointerup", x + 80);
    });
    const dragged = await width();
    expect(half - dragged).toBeGreaterThan(60);
    await browser.keys(["ArrowLeft"]);
    expect((await width()) - dragged).toBe(16);
    await browser.keys(["End"]);
    expect((await layout()).columns).toBe(2);
    await browser.keys(["Home"]);
    const smallest = await width();
    expect(smallest).toBe(528); // 33rem: ls -l 한 줄(60자)이 접히지 않는 최소 폭.

    await go("설정");
    await go("개념 도감");
    expect(await width()).toBe(smallest);
    expect(await browser.execute(() => localStorage.getItem("hood.missionPanelWidth"))).toBeNull();
    await browser.execute(() => localStorage.removeItem("hood.codexPanelWidth"));
    await go("설정");
    await go("개념 도감");
  });

  it("ls -l 예시는 한 줄에 한 파일이고, 줄을 바꾸지 않으며, 좁으면 코드 블록만 스크롤한다", async () => {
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
      expect(
        await browser.execute(() =>
          [...document.querySelectorAll("main aside pre")].map(
            (p) => getComputedStyle(p).whiteSpace,
          ),
        ),
      ).not.toContain("pre-wrap");
      await browser.execute(() =>
        document.querySelector("main aside pre")!.scrollIntoView({ block: "center" }),
      );
      await shot(`codex-ls-${name}`);
    }
    // 경계선을 가장 좁게 끌어도(Home) 1100x600에서 ls -l 한 줄은 접히지 않는다.
    await resize(1100, 628);
    await browser.execute(() =>
      document.querySelector<HTMLElement>('main [role="separator"]')!.focus(),
    );
    await browser.keys(["Home"]);
    for (const index of [4, 5, 10]) {
      await (await $$("main section button").getElements())[index]!.click();
      const overflow = await browser.execute(() =>
        [...document.querySelectorAll("main aside pre")]
          .filter((pre) => /^-[r-]/m.test(pre.textContent ?? ""))
          .map((pre) => pre.scrollWidth - pre.clientWidth),
      );
      expect(Math.max(...overflow)).toBeLessThanOrEqual(0);
      if (index === 4) await shot("nowrap2-codex-1100x600-min");
    }
    await browser.execute(() => localStorage.removeItem("hood.codexPanelWidth"));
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

  it("미션 화면: 안내 칸 코드 블록은 줄을 바꾸지 않고, 실습 터미널은 ls -l 한 줄이 접히지 않는다", async () => {
    await browser.execute(() => localStorage.removeItem("hood.missionPanelWidth"));
    for (const [width, height, name] of [
      [1100, 628, "1100x600"],
      [1280, 828, "1280x800"],
      [1920, 1108, "1920x1080"],
    ] as const) {
      await resize(width, height);
      await go("개념 도감");
      await (await $$("main section button").getElements())[4]!.click();
      await $("aside").$("a=STAGE 05 다시 풀기").click();
      await terminalReady();
      await $("button*=개념 카드").click();
      await $("button=더 보기").click();
      await browser.pause(400); // 펼침 전환.
      await browser.execute(() =>
        document.querySelector("aside[aria-label] pre")!.scrollIntoView({ block: "center" }),
      );
      await shot(`nowrap2-mission-cards-${name}`);
      expect(
        await browser.execute(() =>
          [...document.querySelectorAll("aside[aria-label] pre")].map(
            (p) => getComputedStyle(p).whiteSpace,
          ),
        ),
      ).not.toContain("pre-wrap");
      const m = await missionLs();
      // 1280·1920: ls -l 줄이 스크롤 없이 다 보이고 터미널은 60열 이상. 1100: 터미널 60열이 먼저라 블록이 스크롤되며 막대가 보인다.
      expect(m.cols).toBeGreaterThanOrEqual(60);
      expect(m.shortCodeTall).toEqual([]);
      if (width >= 1280) expect(m.overflow).toBeLessThanOrEqual(0);
      else {
        expect(m.overflow).toBeGreaterThan(0);
        expect(m.bar).toBeGreaterThan(4);
      }
      await lsOneRowPerFile();
      await shot(`nowrap2-terminal-ls-${name}`);
      await go("개념 도감");
    }
    await resize(1100, 628);
    for (let i = 0; i < 5; i++) await zoom("+");
    await (await $$("main section button").getElements())[4]!.click();
    await $("aside").$("a=STAGE 05 다시 풀기").click();
    await terminalReady();
    await browser.pause(1200);
    await lsOneRowPerFile();
    await shot("nowrap2-terminal-ls-1100x600-zoom150");
    await zoom("0");
  });
});
