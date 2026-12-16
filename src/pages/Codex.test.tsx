import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { createMemoryRouter, RouterProvider } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { ko } from "@/i18n/ko";
import { overview } from "@/test/fixtures";
import { Codex } from "./Codex";

vi.mock("@/lib/api");

async function open(data: api.Overview) {
  vi.mocked(api.getMissions).mockResolvedValue(data);
  const router = createMemoryRouter([{ path: "/", element: <Codex /> }]);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  return within(await screen.findByRole("complementary", { name: "카드 본문" }));
}

test("얻은 카드는 버튼, 못 얻은 카드는 제목을 숨기고 여는 방법을 알린다", async () => {
  await open(overview([["a", true]]));
  expect(screen.getByRole("button", { name: /카드 a cmd a STAGE 01/ })).toBeInTheDocument();
  expect(screen.getByText("1/3 수집")).toHaveAttribute("aria-hidden", "true");
  expect(screen.getByText("3개 중 1개 수집")).toBeInTheDocument();
  expect(screen.getByText("STAGE 02를 깨면 열림")).toBeInTheDocument();
  expect(screen.getByText("보스를 깨면 열림")).toBeInTheDocument();
  expect(screen.queryByText("카드 b")).not.toBeInTheDocument();
});

test("가장 최근에 얻은 카드가 선택되고, 고르면 본문이 바뀐다", async () => {
  const data = overview([["a"], ["b"]]);
  data.completions[1]!.at = 2;
  const reader = await open(data);
  expect(reader.getByRole("heading", { name: "카드 b" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: /카드 b/ })).toHaveAttribute("aria-pressed", "true");

  fireEvent.click(screen.getByRole("button", { name: /카드 a/ }));
  const now = within(screen.getByRole("complementary", { name: "카드 본문" }));
  expect(now.getByRole("heading", { name: "카드 a" })).toBeInTheDocument();
  expect(now.getAllByRole("listitem")[0]).toHaveTextContent("rw- 소유자");
  // 긴 본문은 버튼 없이 이어서 보인다.
  expect(now.getByText("레슨 본문")).toBeInTheDocument();
  expect(now.queryByRole("button", { name: "더 보기" })).not.toBeInTheDocument();
  expect(now.getByRole("link", { name: "STAGE 01 다시 풀기" })).toHaveAttribute(
    "href",
    "/missions/a",
  );
});

test("카드가 없으면 본문 자리에서 첫 미션으로 안내한다", async () => {
  const reader = await open(overview());
  expect(reader.getByRole("link", { name: "첫 미션 시작" })).toHaveAttribute("href", "/missions/a");
  expect(screen.queryByRole("button")).not.toBeInTheDocument();
});

test("본문 폭은 키보드로 조절하고 미션 화면과 따로 기억한다", async () => {
  localStorage.clear();
  await open(overview([["a", true]]));
  const handle = screen.getByRole("separator", { name: "카드 본문 폭 조절" });
  fireEvent.keyDown(handle, { key: "ArrowLeft" });
  expect(localStorage.getItem("hood.codexPanelWidth")).toBe("272"); // jsdom은 폭 0: 최솟값 17rem.
  expect(localStorage.getItem("hood.missionPanelWidth")).toBeNull();
  localStorage.clear();
});

test("스테이지 번호에 맞는 조사", () => {
  expect([1, 2, 3, 4, 5, 6, 7].map((n) => ko.codex.unlock(n).slice(8, 9))).toEqual([
    "을",
    "를",
    "을",
    "를",
    "를",
    "을",
    "을",
  ]);
});

test("한 미션에서 여러 장이 열리면 둘째 잠긴 카드는 함께 열린다고 알린다", async () => {
  const data = overview([["a", true], ["b"]]);
  data.completions = data.completions.filter((c) => c.missionId !== "b");
  const b = data.tracks.flatMap((t) => t.missions).find((m) => m.id === "b")!;
  b.cards.push({ ...b.cards[0]!, id: "b2" });
  await open(data);
  expect(screen.getAllByText("STAGE 02를 깨면 열림")).toHaveLength(1);
  expect(screen.getByText("STAGE 02에서 함께 열림")).toBeInTheDocument();
});
