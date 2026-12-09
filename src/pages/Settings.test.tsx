import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { Settings } from "./Settings";

vi.mock("@/lib/api");

test("글꼴 크기만 설정한다. 테마 항목은 없다(다크 전용)", async () => {
  vi.mocked(api.getSettings).mockResolvedValue({ fontSize: "medium" });
  render(
    <QueryClientProvider client={new QueryClient()}>
      <Settings />
    </QueryClientProvider>,
  );
  expect(await screen.findByRole("group", { name: "글꼴 크기" })).toBeInTheDocument();
  expect(screen.getAllByRole("group")).toHaveLength(1);
  expect(screen.queryByText("테마")).not.toBeInTheDocument();
});
