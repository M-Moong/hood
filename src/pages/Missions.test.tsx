import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { createMemoryRouter, MemoryRouter, RouterProvider } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { useJustCleared } from "@/lib/justCleared";
import { overview } from "@/test/fixtures";
import { Missions } from "./Missions";

vi.mock("@/lib/api");

function open(done: [string, boolean?][] = []) {
  vi.mocked(api.getMissions).mockResolvedValue(overview(done));
  vi.mocked(api.getSettings).mockResolvedValue({ zoom: 100, progressView: "cards" });
  vi.mocked(api.setSettings).mockResolvedValue();
  render(
    <QueryClientProvider client={new QueryClient()}>
      <MemoryRouter>
        <Missions />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

test("기본은 카드 보기이고, 경로 보기를 고르면 설정에 저장한다", async () => {
  open();
  const path = await screen.findByRole("radio", { name: "경로 보기" });
  await vi.waitFor(() => expect(path).toBeEnabled());
  expect(screen.getByRole("radio", { name: "카드 보기" })).toBeChecked();
  fireEvent.click(path);
  expect(await screen.findByRole("link", { name: "이어하기" })).toHaveAttribute(
    "href",
    "/missions/a",
  );
  expect(vi.mocked(api.setSettings).mock.calls[0]?.[0]).toEqual({
    zoom: 100,
    progressView: "path",
  });
});

test("보스 문은 스테이지를 다 깬 뒤 처음 볼 때만 열리고 도전 버튼이 나온다", async () => {
  localStorage.clear();
  open([["a"], ["b"]]);
  const boss = await screen.findByRole("link", { name: /HOODINAL.*도전/ });
  expect(localStorage.getItem("hood.door.p")).toBe("1");
  // 문이 열리는 동안은 잠긴 모습이 위에 겹쳐 사라지고, 끝나면 같은 링크만 남는다.
  expect(boss).toHaveClass("door-in");
  expect(document.querySelector(".door-out")).not.toBeNull();
  await vi.waitFor(() => expect(document.querySelector(".door-out")).toBeNull(), { timeout: 2000 });
  expect(screen.getByRole("link", { name: /HOODINAL.*도전/ })).toBe(boss);
});

test("격파한 보스에는 CLEAR를 찍고, 준비 중 챕터는 링크가 없다", async () => {
  localStorage.clear();
  open([["p"]]);
  expect((await screen.findAllByText("CLEAR"))[0]!.closest(".stamp-slam")).not.toBeNull();
  cleanup();
  open([["p"]]);
  expect((await screen.findByText("CLEAR")).closest(".stamp-slam")).toBeNull();
  expect(screen.getByRole("region", { name: "Log" })).toHaveTextContent("준비 중");
  const upcoming = screen.getByRole("region", { name: "Chapter 10" });
  expect(upcoming).toHaveTextContent("업데이트 예정");
  expect(upcoming.querySelector("a, button")).toBeNull();
});

test("방금 깬 스테이지는 도장, 다음 스테이지는 자물쇠 풀림을 한 번만 보여 준다", async () => {
  localStorage.clear();
  useJustCleared.setState({ id: "a", first: true });
  open([["a"]]);
  expect((await screen.findByText("완료")).closest(".mark-slam")).not.toBeNull();
  expect(screen.getByText("도전 가능").closest(".unlock-to")).not.toBeNull();
  expect(useJustCleared.getState().id).toBeNull();
  cleanup();
  open([["a"]]);
  expect((await screen.findByText("완료")).closest(".mark-slam")).toBeNull();
});

test("잠긴 미션과 보스는 링크가 아니고, 보스 해금 조건은 툴팁이다", async () => {
  localStorage.clear();
  open();
  expect(await screen.findByRole("link", { name: /STAGE 01 *미션 a/ })).toBeInTheDocument();
  expect(screen.queryByRole("link", { name: /미션 b/ })).not.toBeInTheDocument();
  expect(screen.getByRole("group", { name: /BOSS STAGE/ })).toHaveAttribute(
    "title",
    "STAGE를 모두 깨면 열려요.",
  );
});

test("첫 실행: 소개에서 첫 미션을 시작한다", async () => {
  vi.mocked(api.getMissions).mockResolvedValue(overview([], false));
  vi.mocked(api.markIntroSeen).mockResolvedValue(undefined);
  const router = createMemoryRouter([
    { path: "/", element: <Missions /> },
    { path: "/missions/:id", element: <p>미션 화면</p> },
  ]);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  fireEvent.click(await screen.findByRole("button", { name: "첫 미션 시작" }));
  expect(await screen.findByText("미션 화면")).toBeInTheDocument();
  expect(router.state.location.pathname).toBe("/missions/a");
  expect(api.markIntroSeen).toHaveBeenCalled();
});

test("이어하기 줄은 다음 스테이지, 보스 차례면 보스, 모두 끝내면 안내를 보여 준다", async () => {
  localStorage.clear();
  open([["a"]]);
  expect(await screen.findByRole("link", { name: "이어하기" })).toHaveAttribute(
    "href",
    "/missions/b",
  );
  expect(screen.getByText(/STAGE 02, 약/)).toBeInTheDocument();
  cleanup();
  open([["a"], ["b"]]);
  expect(await screen.findByRole("heading", { name: "HOODINAL" })).toBeInTheDocument();
  expect(screen.getByText(/BOSS STAGE, 약/)).toBeInTheDocument();
  cleanup();
  open([["a"], ["b"], ["p"]]);
  expect(await screen.findByText(/모두 마쳤어요/)).toBeInTheDocument();
  expect(screen.queryByRole("link", { name: "이어하기" })).not.toBeInTheDocument();
});

describe("카드 줄 세로 휠", () => {
  const wheel = (el: Element, init: WheelEventInit) => {
    const e = new WheelEvent("wheel", { bubbles: true, cancelable: true, ...init });
    el.dispatchEvent(e);
    return e;
  };
  async function row(left = 0) {
    open();
    await screen.findByRole("radio", { name: "경로 보기" });
    const r = document.querySelector<HTMLElement>(".chapter-row")!;
    Object.defineProperty(r, "scrollWidth", { value: 2000, configurable: true });
    Object.defineProperty(r, "clientWidth", { value: 1000, configurable: true });
    r.scrollLeft = left;
    return r;
  }

  test("세로 휠은 좌우로 움직이고 페이지 스크롤은 막는다", async () => {
    const r = await row();
    const e = wheel(r, { deltaY: 120 });
    expect(e.defaultPrevented).toBe(true);
    await vi.waitFor(() => expect(r.scrollLeft).toBe(120)); // 프레임마다 목표로 다가간다
    expect(r.style.scrollSnapType).toBe(""); // 도착하면 snap을 되살린다
  });

  test("가로 쓸기·Shift+휠은 건드리지 않고, 줄 끝에서는 페이지 스크롤을 막지 않는다", async () => {
    const r = await row();
    expect(wheel(r, { deltaX: 80, deltaY: 10 }).defaultPrevented).toBe(false);
    expect(wheel(r, { deltaY: 100, shiftKey: true }).defaultPrevented).toBe(false);
    expect(wheel(r, { deltaY: -100 }).defaultPrevented).toBe(false); // 왼쪽 끝
    const end = await row(1000);
    expect(wheel(end, { deltaY: 100 }).defaultPrevented).toBe(false); // 오른쪽 끝
  });

  test("스테이지 목록이 세로로 스크롤할 수 있으면 목록이 먼저다", async () => {
    const r = await row();
    const ol = r.querySelector("ol")!;
    Object.defineProperty(ol, "scrollHeight", { value: 500, configurable: true });
    Object.defineProperty(ol, "clientHeight", { value: 200, configurable: true });
    expect(wheel(ol, { deltaY: 50 }).defaultPrevented).toBe(false);
  });
});
