import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { createMemoryRouter, RouterProvider } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { overview } from "@/test/fixtures";
import { Layout } from "./Layout";

vi.mock("@/lib/api");

test("사이드바 맨 아래에 앱 이름과 버전이 보인다", async () => {
  vi.mocked(api.getAppInfo).mockResolvedValue({ name: "Hood", version: "0.1.0" });
  const router = createMemoryRouter([{ path: "/", element: <Layout /> }]);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  const info = await screen.findByTestId("app-info");
  expect(info).toHaveTextContent("Hoodv0.1.0");
  expect(screen.getByRole("navigation").lastElementChild).toBe(info);
});

test("플레이 중 상단 경로는 지도 링크와 STAGE 번호이고 사이드바 미션이 활성이다", async () => {
  vi.mocked(api.getMissions).mockResolvedValue(overview());
  const router = createMemoryRouter(
    [{ element: <Layout />, children: [{ path: "/missions/:id", element: null }] }],
    { initialEntries: ["/missions/b"] },
  );
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  expect(await screen.findByText("STAGE 02")).toBeInTheDocument();
  const links = screen.getAllByRole("link", { name: "미션" });
  expect(links.map((a) => a.getAttribute("href"))).toEqual(["/missions", "/missions"]);
  expect(links[0]).toHaveAttribute("aria-current", "page");
});
