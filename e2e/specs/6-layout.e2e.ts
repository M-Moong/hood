import { $, browser, expect } from "@wdio/globals";
import { go, rootFontSize, run, shot, skipPluginWait, term, terminalReady, zoom } from "../helpers";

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
      // 코드 블록(pre)은 줄을 바꾸지 않으므로 좁으면 스크롤해도 된다.
      .filter((el) => !el.closest(".xterm, .sr-only, pre"))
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
      [1100, 628, "home-1100x600"],
    ] as const) {
      await resize(width, height);
      await go("미션");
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

  it("같은 줄 챕터 카드는 설명 줄 수와 상관없이 진행 막대와 첫 스테이지가 같은 높이에서 시작한다", async () => {
    for (const [w, h, name] of [
      [1280, 800, "chapter-align-1280x800"],
      [1100, 628, "chapter-align-1100x600"],
    ] as const) {
      await resize(w, h);
      await go("미션");
      const tops = await browser.execute(() =>
        [...document.querySelectorAll<HTMLElement>("section[aria-label]")]
          .filter((c) => c.querySelector("progress"))
          .map((c) => {
            // 긴 목록은 현재 스테이지로 스크롤된 채 열린다. 시작 높이는 맨 위에서 잰다.
            c.querySelector("ol")!.scrollTop = 0;
            return {
              row: Math.round(c.getBoundingClientRect().top),
              bar: c.querySelector("progress")!.getBoundingClientRect().top,
              stage: c.querySelector("ol li")!.getBoundingClientRect().top,
            };
          }),
      );
      const row = tops.filter((t) => t.row === tops[0]!.row);
      expect(row.length).toBeGreaterThanOrEqual(2);
      for (const t of row) {
        expect(t.bar).toBeCloseTo(row[0]!.bar, 0);
        expect(t.stage).toBeCloseTo(row[0]!.stage, 0);
      }
      await shot(name);
    }
    for (let i = 0; i < 5; i++) await zoom("+"); // 10%씩, 150%까지
    await browser.pause(300);
    await shot("chapter-align-1100x600-zoom150");
    await zoom("0");
  });

  it("창 높이가 남으면 열린 챕터 카드가 본문 영역 바닥까지 차고 보스 블록이 카드 바닥에 붙는다", async () => {
    for (const [w, h, name] of [
      [1280, 800, "chapter-full-1280x800"],
      [1920, 1080, "chapter-full-1920x1080"],
      [1100, 628, "chapter-full-1100x600"],
    ] as const) {
      await resize(w, h);
      await go("미션");
      const m = await browser.execute(() =>
        [...document.querySelectorAll<HTMLElement>("section[aria-label]")]
          .filter((c) => c.querySelector("progress"))
          .map((c) => {
            const card = c.getBoundingClientRect();
            const body = c.parentElement!.parentElement!.getBoundingClientRect();
            const boss = c.querySelector("ol")!.nextElementSibling!.getBoundingClientRect();
            const desc = c.querySelector("h2")!.parentElement!.nextElementSibling!;
            const gap =
              c.querySelector("progress")!.getBoundingClientRect().top -
              desc.getBoundingClientRect().bottom;
            return {
              gap,
              desc: desc.getBoundingClientRect().height,
              card: card.bottom,
              body: body.bottom,
              boss: boss.bottom,
              h: card.height,
            };
          }),
      );
      // 진행 막대는 설명 바로 아래(겹치지도, 벌어지지도 않는다). 같은 줄 카드끼리 막대 높이를 맞추므로 설명이 더 짧은 카드는 그 줄 수 차이만큼 더 벌어진다.
      const tallest = Math.max(...m.map((c) => c.desc));
      for (const c of m) {
        expect(c.gap).toBeGreaterThan(0);
        expect(c.gap - (tallest - c.desc)).toBeLessThan(16);
      }
      // 바닥 정렬은 여유가 큰 창에서 본다.
      if (h >= 1000) {
        for (const c of m) {
          expect(c.card).toBeCloseTo(c.body, 0);
          // 카드 테두리 1px + 안쪽 여백 12px 안쪽에 붙는다.
          expect(c.boss).toBeCloseTo(c.card - 13, 0);
        }
      }
      await shot(name);
    }
  });

  it("어떤 배율·창 크기에서도 모든 스테이지에 스크롤로 닿고 보스가 목록과 겹치지 않는다", async () => {
    for (const [w, h] of [
      [900, 700],
      [1100, 628],
      [1280, 800],
      [1920, 1080],
    ] as const) {
      await resize(w, h);
      await go("미션");
      for (const key of ["-", ...Array<"+">(13).fill("+")] as ("-" | "+")[]) {
        await zoom(key); // 90%에서 시작해 10%씩 올라 최대 200%까지
        await browser.pause(150);
        const bad = await browser.execute(() =>
          [...document.querySelectorAll<HTMLElement>("section[aria-label]")]
            .filter((c) => c.querySelector("progress"))
            .flatMap((c) => {
              const ol = c.querySelector("ol")!;
              const card = c.getBoundingClientRect();
              const view = ol.getBoundingClientRect();
              const boss = ol.nextElementSibling!.getBoundingClientRect();
              const problems: string[] = [];
              if (boss.height <= 0 || boss.bottom > card.bottom + 1)
                problems.push("보스가 카드 밖");
              if (boss.top < view.bottom - 1) problems.push("보스가 목록과 겹침");
              if (ol.scrollHeight > ol.clientHeight + 1) {
                if (getComputedStyle(ol).overflowY !== "auto") problems.push("스크롤 불가");
                // 넘치면 막대가 보여야 아래에 더 있다는 걸 안다(macOS 기본 막대는 숨는다).
                if (ol.offsetWidth - ol.clientWidth < 4) problems.push("스크롤 막대 없음");
              }
              const before = ol.scrollTop;
              for (const [i, li] of [...ol.querySelectorAll("li")].entries()) {
                ol.scrollTop = li.offsetTop;
                const r = li.getBoundingClientRect();
                if (r.top < view.top - 1 || r.bottom > view.bottom + 1)
                  problems.push(`STAGE ${i + 1}에 닿지 않음`);
              }
              ol.scrollTop = before;
              return problems.map((p) => `${c.getAttribute("aria-label")}: ${p}`);
            }),
        );
        expect(bad).toEqual([]);
      }
      await zoom("0");
    }
  });

  it("100% 배율에서는 최소 창에서도 본문을 스크롤하지 않고 보스 문이 보인다", async () => {
    for (const [w, h, name] of [
      [1100, 628, "boss-visible-1100x600"],
      [1280, 828, "boss-visible-1280x800"],
      [1920, 1108, "boss-visible-1920x1080"],
    ] as const) {
      await resize(w, h);
      await go("설정");
      await go("미션");
      const cards = await browser.execute(() =>
        [...document.querySelectorAll<HTMLElement>("section[aria-label]")]
          .filter((c) => c.querySelector("progress"))
          .map((c) => {
            const ol = c.querySelector("ol")!;
            const boss = ol.nextElementSibling!.getBoundingClientRect();
            return {
              name: c.getAttribute("aria-label"),
              below: Math.max(0, Math.ceil(boss.bottom - innerHeight)),
              rows: Math.floor(ol.clientHeight / ol.querySelector("li")!.offsetHeight),
            };
          }),
      );
      expect(cards.length).toBeGreaterThanOrEqual(5);
      expect(cards.filter((c) => c.below > 0 || c.rows < 2)).toEqual([]);
      await $(".zoom-toast").waitForExist({ reverse: true, timeout: 3000 });
      await shot(name);
    }
  });

  it("챕터 카드는 같은 폭으로 한 줄에 놓이고, 넘치면 카드 줄만 가로로 스크롤된다", async () => {
    await resize(1100, 628);
    // 다시 열어야 처음 위치를 잰다.
    await go("설정");
    await go("미션");
    const m = await browser.execute(() => {
      const row = document.querySelector<HTMLElement>(".chapter-row")!;
      const cards = [...row.querySelector("[data-cards]")!.children].map((c) =>
        c.getBoundingClientRect(),
      );
      const view = row.getBoundingClientRect();
      const main = row.querySelector("[data-main]")!.getBoundingClientRect();
      const page = document.querySelector("main")!;
      return {
        widths: cards.map((c) => Math.round(c.width)),
        tops: cards.map((c) => Math.round(c.top)),
        row: row.scrollWidth - row.clientWidth,
        page: page.scrollWidth - page.clientWidth,
        left: row.scrollLeft,
        offset:
          row.querySelector<HTMLElement>("[data-main]")!.offsetLeft -
          parseFloat(getComputedStyle(row).scrollPaddingLeft),
        rows: [...row.querySelectorAll("ol li")].map((li) =>
          Math.round(li.getBoundingClientRect().height),
        ),
        mainVisible: main.left >= view.left - 1 && main.right <= view.right + 1,
      };
    });
    expect(new Set(m.widths)).toEqual(new Set([288]));
    expect(new Set(m.tops).size).toBe(1);
    expect(m.row).toBeGreaterThan(0);
    expect(m.page).toBe(0);
    expect(m.mainVisible).toBe(true);
    expect(new Set(m.rows)).toEqual(new Set([57]));
    // 진행 중인 챕터에서 시작한다(끝에 가까우면 끝까지만 밀린다).
    expect(m.offset).toBeGreaterThan(0);
    expect(m.left).toBeCloseTo(Math.min(m.offset, m.row), 0);
    await shot("chapter-row-1100x600");
  });

  it("보기 전환 토글은 고른 쪽을 저장한다", async () => {
    await resize(1100, 628);
    await go("미션");
    const row = () => $('[role="radiogroup"]').parentElement();
    const card = $('input[aria-label="카드 보기"]');
    const path = $('input[aria-label="경로 보기"]');
    const pick = async (label: string, input: typeof card, name: string) => {
      await $(`label[title="${label}"]`).click();
      await expect(input).toBeSelected();
      await browser.pause(300); // 손잡이 이동
      await row().saveScreenshot(`screenshots/view-toggle-${name}.png`);
    };
    await pick("경로 보기", path, "path");
    await pick("카드 보기", card, "cards");
    await browser.execute(() =>
      document.querySelector<HTMLElement>('input[aria-label="카드 보기"]')!.focus(),
    );
    await row().saveScreenshot("screenshots/view-toggle-focus.png");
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
      [1100, 628, "mission-min"], // 최소 창 1100×600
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

  it("미션 안내 칸은 접기 버튼 없이 항상 보이고 경계선을 끝까지 끌어도 접히지 않는다", async () => {
    for (const [w, h] of [
      [1280, 800],
      [1100, 628],
    ] as const) {
      await resize(w, h);
      await expect($("button*=안내 접기")).not.toBeExisting();
      await expect($("button*=안내 펼치기")).not.toBeExisting();
      await expect($("main aside")).toBeDisplayedInViewport();
      await shot(`nofold-${w}x${h}`);
    }
    await resize(1280, 800);
    await browser.execute(() => {
      const handle = document.querySelector<HTMLElement>('[role="separator"]')!;
      const x = handle.getBoundingClientRect().x;
      const fire = (el: EventTarget, type: string, clientX: number) =>
        el.dispatchEvent(new PointerEvent(type, { clientX, button: 0, bubbles: true }));
      fire(handle, "pointerdown", x);
      fire(window, "pointermove", 0);
      fire(window, "pointerup", 0);
    });
    const w = await browser.execute(
      () => document.querySelector<HTMLElement>("main aside")!.offsetWidth,
    );
    expect(w).toBeGreaterThanOrEqual(270);
    await expect($("main aside")).toBeDisplayedInViewport();
  });

  it("경계선을 끌어 미션 칸 폭을 바꾸고 다시 열어도 기억한다", async () => {
    await resize(1280, 800);
    const width = () =>
      browser.execute(() => document.querySelector<HTMLElement>("main aside")!.offsetWidth);
    const before = await width();
    expect(Math.abs(before - 512)).toBeLessThan(3); // 32rem: ls -l 한 줄이 보이는 폭.
    // 내장 WebDriver의 pointer 액션은 끌기를 만들지 못해 PointerEvent를 직접 보낸다.
    await browser.execute(() => {
      const handle = document.querySelector<HTMLElement>('[role="separator"]')!;
      const x = handle.getBoundingClientRect().x;
      const fire = (el: EventTarget, type: string, clientX: number) =>
        el.dispatchEvent(new PointerEvent(type, { clientX, button: 0, bubbles: true }));
      fire(handle, "pointerdown", x);
      fire(window, "pointermove", x + 40);
      fire(window, "pointerup", x + 40);
    });
    const after = await width();
    expect(after - before).toBeGreaterThan(20);

    await go("설정");
    await go("미션");
    await $('a[href="/missions/terminal-files"]').click();
    await terminalReady();
    expect(await width()).toBe(after);
    // 웹뷰 저장소는 임시 데이터 폴더 밖이라 직접 지운다.
    await browser.execute(() => localStorage.removeItem("hood.missionPanelWidth"));
  });

  it("미션 칸이 가장 좁아도 힌트·다시하기는 한 줄이고 캡션은 오른쪽 아래다", async () => {
    await resize(1280, 800);
    await go("설정");
    await go("미션");
    await $('a[href="/missions/terminal-files"]').click();
    await terminalReady();
    await shot("mission-panel");
    await browser.execute(() => localStorage.setItem("hood.missionPanelWidth", "1"));
    await go("설정");
    await go("미션");
    await $('a[href="/missions/terminal-files"]').click();
    await terminalReady();
    // 힌트를 다 열어 비활성이 된 상태까지 잰다.
    for (const opened of [1, 2, 3]) {
      if (opened > 0)
        await expect($('[aria-label="힌트"] li span')).toHaveText(
          expect.stringContaining(`${opened}/3`),
        );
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
      if (opened < 3) await $("button=힌트 보기").click();
    }
    await browser.execute(() => localStorage.removeItem("hood.missionPanelWidth"));
  });

  it("Cmd +로 가장 크게(200%) 해도 깨지지 않고, Cmd -는 50%에서 멈춘다", async () => {
    await resize(1024, 768);
    for (let i = 0; i < 12; i++) await zoom("+");
    await browser.waitUntil(async () => (await rootFontSize()) === 32);
    await browser.pause(300);
    const m = await measure();
    expect(m.wide).toEqual([]);
    expect(m.height).toBeGreaterThan(150);
    expect(m.font).toBeGreaterThanOrEqual(20);
    await shot("mission-1024-zoom");
    for (let i = 0; i < 20; i++) await zoom("-");
    await browser.waitUntil(async () => (await rootFontSize()) === 8);
    await zoom("0");
    await browser.waitUntil(async () => (await rootFontSize()) === 16);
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

  it("배율 토스트는 1초쯤 뒤 사라지고, 설정에는 안내 한 줄만 있다", async () => {
    await resize(1280, 800);
    await go("설정");
    await expect($("p=확대·축소: Cmd +/-, 초기화: Cmd 0")).toBeDisplayed();
    await expect($('input[type="radio"]')).not.toExist();
    await $(".zoom-toast").waitForExist({ reverse: true, timeout: 3000 }); // 앞 테스트의 토스트
    await shot("settings-zoom");
    await zoom("+");
    const toast = $(".zoom-toast");
    await expect(toast).toHaveText("110%");
    // 페이드 중간이 아니라 또렷한 프레임을 남긴다.
    await browser.execute(() =>
      document.getAnimations().forEach((a) => {
        a.pause();
        a.currentTime = 500;
      }),
    );
    await shot("zoom-toast");
    await toast.waitForExist({ reverse: true, timeout: 3000 });
    await zoom("0");
  });

  it("배율을 50~200%로 바꿔도 챕터 카드 줄은 세로로 넘치지 않는다", async () => {
    for (const [w, h] of [
      [900, 700],
      [1280, 800],
      [1920, 1080],
    ] as const) {
      await resize(w, h);
      await go("미션");
      for (let i = 0; i < 10; i++) await zoom("-"); // 50%
      for (let z = 50; z <= 200; z += 10) {
        await browser.pause(150);
        const over = await browser.execute(() => {
          const r = document.querySelector<HTMLElement>(".chapter-row")!;
          r.scrollTop = 5; // 포커스 이동 같은 코드 스크롤도 되돌린다
          // 카드 바닥이 줄의 안쪽 바닥(패딩 위)을 넘는 만큼. 패딩 자리에 걸치는 CLEAR 도장은 세지 않는다.
          const room =
            r.getBoundingClientRect().bottom - parseFloat(getComputedStyle(r).paddingBottom);
          const cards = [...r.querySelectorAll("section")].map(
            (c) => c.getBoundingClientRect().bottom,
          );
          return [Math.max(...cards) - room, getComputedStyle(r).overflowY] as const;
        });
        await browser.pause(100);
        expect(over[1]).toBe("hidden");
        expect(await browser.execute(() => document.querySelector(".chapter-row")!.scrollTop)).toBe(
          0,
        );
        // 1px은 소수 px 반올림 오차다. 칸이 모자라면 카드 줄이 아니라 본문이 스크롤한다.
        expect(over[0]).toBeLessThanOrEqual(1);
        await zoom("+");
      }
      await zoom("0");
    }
  });

  it("카드 줄 위에서 세로 휠은 가로 이동으로 바뀌고(페이지 스크롤을 막는다), 가로 쓸기·Shift+휠은 그대로 둔다", async () => {
    await resize(1100, 700);
    await go("미션");
    // 포커스 없는 창은 애니메이션이 느려 위치·줄 끝은 vitest와 pnpm ui에서 본다. 여기서는 가로채는지만 본다.
    const prevented = (init: WheelEventInit) =>
      browser.execute(async (i) => {
        const r = document.querySelector<HTMLElement>(".chapter-row")!;
        await new Promise((ok) => setTimeout(ok, 1500)); // 앞 휠의 이동·snap 복귀가 끝나길 기다린다
        r.scrollLeft = 0;
        const e = new WheelEvent("wheel", { bubbles: true, cancelable: true, ...i });
        r.dispatchEvent(e);
        return e.defaultPrevented;
      }, init);
    expect(await prevented({ deltaY: 250 })).toBe(true);
    expect(await prevented({ deltaX: 250 })).toBe(false);
    expect(await prevented({ deltaY: 250, shiftKey: true })).toBe(false);
  });
});
