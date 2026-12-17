import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { ko } from "@/i18n/ko";
import { rank } from "@/lib/missions";
import { overview } from "@/test/fixtures";
import daily from "./daily.json";
import { Home } from "./Home";

vi.mock("@/lib/api");

const open = () => {
  vi.mocked(api.getMissions).mockResolvedValue(overview());
  return render(
    <QueryClientProvider client={new QueryClient()}>
      <Home />
    </QueryClientProvider>,
  );
};

afterEach(() => {
  vi.useRealTimers();
  localStorage.clear();
});

test.each([
  [[], 0],
  [["m"], 1],
  [["m", "p1"], 2],
  [["p1", "p2"], 3],
  [["p1", "p2", "p3"], 4],
  [["p1", "p2", "p3", "p4"], 5],
])("완료 %j 이면 HoodMan의 평가는 %i단계", (done, expected) => {
  const track = overview().tracks[0]!;
  const boss = track.missions.find((m) => m.placement)!;
  const missions = ["p1", "p2", "p3", "p4"].map((id) => ({ ...boss, id }));
  const completions = done.map((missionId) => ({ missionId, at: 1, assisted: false }));
  expect(rank({ tracks: [{ ...track, missions }], completions, introSeen: true })).toBe(expected);
});

test("진행도를 읽으면 그 단계의 한마디가 나온다", async () => {
  open();
  expect(await screen.findByText(ko.home.hoodman[0]!)).toBeInTheDocument();
});

test("고른 답은 그날 다시 켜도 남고, 다음 날에는 새 문제다", () => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 11, 17, 23, 50));
  let view = open();
  const day = Date.UTC(2026, 11, 17) / 864e5;
  const q = daily.questions[day % 30]!;
  const wrong = q.choices[(q.answer + 1) % 3]!;
  fireEvent.click(screen.getByText(wrong, { selector: "button code", normalizer: (s) => s }));
  expect(screen.getByRole("status")).toHaveTextContent(`틀렸다${q.why}`);
  // 한 번 고른 답은 바뀌지 않는다.
  fireEvent.click(
    screen.getByText(q.choices[q.answer]!, { selector: "button code", normalizer: (s) => s }),
  );
  expect(screen.getByRole("status")).toHaveTextContent(`틀렸다${q.why}`);

  view.unmount();
  view = open();
  expect(screen.getByRole("status")).toHaveTextContent(q.why);

  view.unmount();
  vi.setSystemTime(new Date(2026, 11, 18, 0, 10));
  open();
  expect(screen.getByRole("status")).toBeEmptyDOMElement();
});
