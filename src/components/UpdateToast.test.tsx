import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { UpdateToast } from "./UpdateToast";

vi.mock("@/lib/api");

test("새 버전을 알리고, 누르면 설치하며, 나중에를 누르면 닫는다", async () => {
  vi.mocked(api.checkUpdate).mockResolvedValue("0.2.0");
  vi.mocked(api.installUpdate).mockRejectedValue("update");
  render(
    <QueryClientProvider client={new QueryClient()}>
      <UpdateToast hidden={false} />
    </QueryClientProvider>,
  );
  expect(await screen.findByRole("status")).toHaveTextContent("v0.2.0");
  fireEvent.click(screen.getByRole("button", { name: "설치하고 다시 시작" }));
  expect(await screen.findByText(/업데이트하지 못했어요/)).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "나중에" }));
  expect(screen.queryByRole("status")).not.toBeInTheDocument();
});
