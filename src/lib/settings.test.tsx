import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { useApplySettings } from "./settings";

vi.mock("@/lib/api");

function Probe() {
  return <output>{useApplySettings()?.zoom}</output>;
}

test("Cmd + / − / 0 이 10%씩 50~200%에서 바꿔 저장한다", async () => {
  vi.mocked(api.getSettings).mockResolvedValue({ zoom: 100, progressView: "cards" });
  vi.mocked(api.setSettings).mockResolvedValue(undefined);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <Probe />
    </QueryClientProvider>,
  );
  const root = document.documentElement.style;
  const toast = screen.getByRole("status");
  await waitFor(() => expect(root.fontSize).toBe("16px"));
  const press = (key: string, times = 1) => {
    for (let i = 0; i < times; i++) fireEvent.keyDown(window, { key, metaKey: true });
  };
  press("=");
  await waitFor(() => expect(toast).toHaveTextContent("110"));
  expect(vi.mocked(api.setSettings).mock.calls[0]?.[0]).toEqual({
    zoom: 110,
    progressView: "cards",
  });
  press("+", 20);
  await waitFor(() => expect(root.fontSize).toBe("32px"));
  press("-", 20);
  await waitFor(() => expect(root.fontSize).toBe("8px"));
  press("0");
  await waitFor(() => expect(root.fontSize).toBe("16px"));
});
