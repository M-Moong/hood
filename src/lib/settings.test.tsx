import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, waitFor } from "@testing-library/react";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { useApplySettings } from "./settings";

vi.mock("@/lib/api");

function Probe() {
  useApplySettings();
  return null;
}

test("Cmd + / − / 0 이 화면 크기를 바꿔 저장한다", async () => {
  vi.mocked(api.getSettings).mockResolvedValue({ fontSize: "medium", progressView: "cards" });
  vi.mocked(api.setSettings).mockResolvedValue(undefined);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <Probe />
    </QueryClientProvider>,
  );
  await waitFor(() => expect(document.documentElement.style.fontSize).toBe("16px"));
  fireEvent.keyDown(window, { key: "=", metaKey: true });
  await waitFor(() => expect(document.documentElement.style.fontSize).toBe("18px"));
  expect(vi.mocked(api.setSettings).mock.calls[0]?.[0]).toEqual({
    fontSize: "large",
    progressView: "cards",
  });
  fireEvent.keyDown(window, { key: "0", metaKey: true });
  await waitFor(() => expect(document.documentElement.style.fontSize).toBe("16px"));
  fireEvent.keyDown(window, { key: "-", metaKey: true });
  await waitFor(() => expect(document.documentElement.style.fontSize).toBe("14px"));
});
