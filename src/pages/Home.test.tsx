import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { createMemoryRouter, RouterProvider } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { overview } from "@/test/fixtures";
import { Home } from "./Home";

vi.mock("@/lib/api");

function open(path: string) {
  const router = createMemoryRouter(
    [
      { path: "/", element: <Home /> },
      { path: "/missions/:id", element: <p>미션 화면</p> },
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
