import { $, browser, expect } from "@wdio/globals";
import { go, run, shot, skipPluginWait, term, terminalReady } from "../helpers";

async function resize(width: number, height: number) {
  await browser.setWindowSize(width, height);
  await browser.waitUntil(
    async () => Math.abs((await browser.execute(() => innerWidth)) - width) < 3,
    { timeoutMsg: `창 너비 ${width}로 바뀌지 않음` },
  );
  // xterm이 새 크기에 맞춰 다시 그린다.
  await browser.pause(300);
}

/** 가로 스크롤이 생긴 요소(xterm 내부는 제외)와 터미널 높이·글꼴. */
const measure = () =>
  browser.execute(() => {
    const wide = [...document.querySelectorAll<HTMLElement>("body *")]
      .filter((el) => !el.closest(".xterm, .sr-only"))
      .filter((el) => {
        const x = getComputedStyle(el).overflowX;
        return (x === "auto" || x === "scroll") && el.scrollWidth > el.clientWidth + 1;
      })
      .map((el) => el.outerHTML.slice(0, 80));
    const doc = document.documentElement;
    if (doc.scrollWidth > doc.clientWidth + 1) wide.push("document");
    const screen = document.querySelector<HTMLElement>(".xterm-screen")!;
    const box = screen.getBoundingClientRect();
    const rows = document.querySelector<HTMLElement>(".xterm-rows")!;
    return {
      wide,
      height: box.height,
      bottom: box.bottom - innerHeight,
      font: parseFloat(getComputedStyle(rows).fontSize),
    };
  });

describe("반응형·한글 폭·화면 검수", () => {
  before(skipPluginWait);

  it("사이드바 아이콘·라벨·로고·버전이 레일 가로 정중앙에 있다", async () => {
    for (const [width, height, name] of [
      [1920, 1108, "home-1920"],
      [1100, 748, "home-min"],
    ] as const) {
      await resize(width, height);
      await go("홈");
      const offsets = await browser.execute(() => {
        const center = (el: Element) => {
          const r = el.getBoundingClientRect();
          return r.x + r.width / 2;
        };
        const nav = document.querySelector("nav")!;
        return [...nav.querySelectorAll("img, svg, a, a span, p")].map(
          (el) => center(el) - center(nav),
        );
      });
      expect(offsets).toHaveLength(17);
      for (const d of offsets) expect(Math.abs(d)).toBeLessThanOrEqual(1);
      console.log(name, "sidebar offsets", JSON.stringify(offsets));
      await shot(name);
    }
    await $("nav").saveScreenshot("screenshots/sidebar.png");
  });

  it("미션 화면은 어떤 크기에서도 가로 스크롤이 없고 터미널이 보인다", async () => {
    await go("미션");
    await $('a[href="/missions/terminal-files"]').click();
    await terminalReady();
    await run("mkdir Documents/reports");
    await $("button=힌트 보기").click();

    for (const [width, height, name] of [
      [1920, 1108, "mission-1920"], // 높이는 macOS 제목 표시줄 28 포함
      [1440, 900, "mission-1440"],
      [1100, 748, "mission-min"], // 최소 창 1100×720
      [1024, 768, "mission-1024"],
      [760, 720, "mission-760"],
      [640, 480, "mission-640"],
    ] as const) {
      await resize(width, height);
      const m = await measure();
      expect(m.wide).toEqual([]);
      expect(m.height).toBeGreaterThan(150);
      expect(m.bottom).toBeLessThan(1);
      expect(m.font).toBeGreaterThanOrEqual(15);
      if (height >= 600) await expect($("li*=memo.txt")).toBeDisplayedInViewport();
      await shot(name);
    }
  });

  it("경계선을 끌어 미션 칸 폭을 바꾸고 다시 열어도 기억한다", async () => {
    await resize(1280, 800);
    const width = () =>
      browser.execute(() => document.querySelector<HTMLElement>("main aside")!.offsetWidth);
    const before = await width();
    expect(Math.abs(before - 460)).toBeLessThan(3);
    // 내장 WebDriver의 pointer 액션은 끌기를 만들지 못해 PointerEvent를 직접 보낸다.
    await browser.execute(() => {
      const handle = document.querySelector<HTMLElement>('[role="separator"]')!;
      const x = handle.getBoundingClientRect().x;
      const fire = (el: EventTarget, type: string, clientX: number) =>
        el.dispatchEvent(new PointerEvent(type, { clientX, button: 0, bubbles: true }));
      fire(handle, "pointerdown", x);
      fire(window, "pointermove", x + 120);
      fire(window, "pointerup", x + 120);
    });
    const after = await width();
    expect(after - before).toBeGreaterThan(100);

    await go("홈");
    await go("미션");
    await $('a[href="/missions/terminal-files"]').click();
    await terminalReady();
    expect(await width()).toBe(after);
    // 웹뷰 저장소는 임시 데이터 폴더 밖이라 직접 지운다.
    await browser.execute(() => localStorage.removeItem("hood.missionPanelWidth"));
  });

  it("미션 칸이 가장 좁아도 힌트·다시하기는 한 줄이고 캡션은 오른쪽 아래다", async () => {
    await resize(1280, 800);
    await go("홈");
    await go("미션");
    await $('a[href="/missions/terminal-files"]').click();
    await terminalReady();
    await shot("mission-panel");
    await browser.execute(() => localStorage.setItem("hood.missionPanelWidth", "1"));
    await go("홈");
    await go("미션");
    await $('a[href="/missions/terminal-files"]').click();
    await terminalReady();
    // 가장 긴 두 라벨 상태("힌트 더 보기", "힌트 모두 열림")를 모두 잰다.
    for (const next of ["힌트 더 보기", "정답 보기", "힌트 모두 열림"]) {
      await expect($(`button=${next}`)).toBeExisting();
      const row = await browser.execute(() => {
        const aside = document.querySelector<HTMLElement>("main aside")!;
        const reset = [...aside.querySelectorAll("button")].find(
          (b) => b.textContent === "다시하기",
        )!;
        const [hint] = reset.parentElement!.querySelectorAll("button");
        const caption = aside.lastElementChild!.getBoundingClientRect();
        const box = aside.getBoundingClientRect();
        return {
          sameLine: hint!.offsetTop === reset.offsetTop,
          sameHeight: hint!.offsetHeight === reset.offsetHeight,
          overflow: reset.getBoundingClientRect().right - box.right,
          captionGap: box.bottom - caption.bottom,
        };
      });
      expect(row.sameLine && row.sameHeight).toBe(true);
      expect(row.overflow).toBeLessThanOrEqual(0);
      expect(Math.abs(row.captionGap)).toBeLessThan(2);
      if (next !== "힌트 모두 열림") await $(`button=${next}`).click();
    }
    await browser.execute(() => localStorage.removeItem("hood.missionPanelWidth"));
  });

  it("Cmd +로 가장 크게 해도 깨지지 않는다", async () => {
    await resize(1024, 768);
    const zoom = (key: string) =>
      browser.execute((k) => {
        window.dispatchEvent(new KeyboardEvent("keydown", { key: k, metaKey: true }));
      }, key);
    for (let i = 0; i < 3; i++) {
      await zoom("+");
      await browser.pause(200);
    }
    const m = await measure();
    expect(m.wide).toEqual([]);
    expect(m.height).toBeGreaterThan(150);
    expect(m.font).toBeGreaterThanOrEqual(20);
    await shot("mission-1024-zoom");
    await zoom("0");
  });

  it("한글이 2칸 폭을 거의 채워 글자 사이가 벌어지지 않는다", async () => {
    await resize(1200, 800);
    await run("help | head -n 1"); // 짧은 한글 출력. 긴 출력은 화면이 밀려 프롬프트 수가 안 늘고, 한글 입력은 막혀 있다.
    await expect(term()).toHaveText(expect.stringContaining("실습"));
    // xterm DOM 렌더러는 한글 글리프가 2칸보다 좁으면 그만큼을 letter-spacing으로 채운다.
    const gap = await browser.execute(() => {
      const span = [...document.querySelectorAll(".xterm-rows span")].find((s) =>
        s.textContent?.includes("실습"),
      );
      return parseFloat((span as HTMLElement).style.letterSpacing || "0");
    });
    expect(gap).toBeLessThan(1.5);
  });
});
