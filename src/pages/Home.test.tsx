import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { createMemoryRouter, RouterProvider } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { overview } from "@/test/fixtures";
import { Codex } from "./Codex";
import { Home } from "./Home";

vi.mock("@/lib/api");

function open(path: string) {
  const router = createMemoryRouter(
    [
      { path: "/", element: <Home /> },
      { path: "/missions/:id", element: <p>미션 화면</p> },
      { path: "/codex", element: <Codex /> },
    ],
    { initialEntries: [path] },
  );
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  return router;
}

beforeEach(() => {
  vi.mocked(api.markIntroSeen).mockResolvedValue(undefined);
});

test("첫 실행: 소개에서 첫 미션을 시작한다", async () => {
  vi.mocked(api.getMissions).mockResolvedValue(overview([], false));
  const router = open("/");
  fireEvent.click(await screen.findByRole("button", { name: "첫 미션 시작" }));
  expect(await screen.findByText("미션 화면")).toBeInTheDocument();
  expect(router.state.location.pathname).toBe("/missions/a");
  expect(api.markIntroSeen).toHaveBeenCalled();
});

test("두 번째 실행부터는 이어하기가 다음 미션을 가리킨다", async () => {
  vi.mocked(api.getMissions).mockResolvedValue(overview([["a"]]));
  open("/");
  expect(await screen.findByRole("link", { name: "이어하기" })).toHaveAttribute(
    "href",
    "/missions/b",
  );
  expect(screen.getByText("준비 중")).toBeInTheDocument();
});

test("개념 도감은 직접 끝낸 미션의 카드만 보여 주고 레슨 본문을 더 보기에 둔다", async () => {
  vi.mocked(api.getMissions).mockResolvedValue(overview([["a", true]]));
  open("/codex");
  expect(await screen.findByRole("heading", { name: "카드 a" })).toBeInTheDocument();
  expect(screen.queryByText("카드 b")).not.toBeInTheDocument();
  expect(screen.getByText("더 보기")).toBeInTheDocument();
  expect(screen.getByText("아직 얻지 못한 카드 2장")).toBeInTheDocument();
});
