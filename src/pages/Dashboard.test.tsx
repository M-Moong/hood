import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { vi } from "vitest";
import { Dashboard } from "./Dashboard";

vi.mock("@/lib/api", () => ({
  getAppInfo: () => Promise.resolve({ name: "Hood", version: "0.1.0" }),
  getLearning: () => Promise.resolve({ courses: [], completions: [], recent: [] }),
  listLabs: () => Promise.resolve([]),
}));

test("Dashboard가 app_info 결과를 표시한다", async () => {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <MemoryRouter>
        <Dashboard />
      </MemoryRouter>
    </QueryClientProvider>,
  );
  expect(await screen.findByTestId("app-info")).toHaveTextContent("Hood v0.1.0");
});
