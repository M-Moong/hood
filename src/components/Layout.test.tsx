import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { createMemoryRouter, RouterProvider } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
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
