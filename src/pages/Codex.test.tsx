import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { overview } from "@/test/fixtures";
import { Codex } from "./Codex";

vi.mock("@/lib/api");

test("개념 도감은 직접 끝낸 미션의 카드만 보여 주고 레슨 본문을 더 보기에 둔다", async () => {
  vi.mocked(api.getMissions).mockResolvedValue(overview([["a", true]]));
  render(
    <QueryClientProvider client={new QueryClient()}>
      <MemoryRouter>
        <Codex />
      </MemoryRouter>
    </QueryClientProvider>,
  );
  expect(await screen.findByRole("heading", { name: "카드 a" })).toBeInTheDocument();
  expect(screen.queryByText("카드 b")).not.toBeInTheDocument();
  expect(screen.getByText("더 보기")).toBeInTheDocument();
  expect(screen.getByText("아직 얻지 못한 카드 2장")).toBeInTheDocument();
});
