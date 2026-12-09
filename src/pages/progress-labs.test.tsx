import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, within } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { Dashboard } from "./Dashboard";
import { Progress } from "./Progress";

vi.mock("@/lib/api");

const lab = (id: string, title: string, completedAt: number | null): api.LabSummary => ({
  id,
  title,
  summary: "",
  minutes: 10,
  goals: 3,
  completed: completedAt !== null,
  completedAt,
});

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(api.getAppInfo).mockResolvedValue({ name: "Hood", version: "0.1.0" });
  vi.mocked(api.getLearning).mockResolvedValue({
    courses: [
      {
        id: "c",
        title: "과정",
        description: "",
        lessons: [
          { id: "a", title: "첫 레슨", minutes: 1 },
          { id: "b", title: "둘째 레슨", minutes: 1 },
        ],
      },
    ],
    completions: [{ lessonId: "a", at: Date.UTC(2026, 11, 1) }],
    recent: [],
  });
});

function show(ui: React.ReactNode) {
  render(
    <QueryClientProvider
      client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
    >
      <MemoryRouter>{ui}</MemoryRouter>
    </QueryClientProvider>,
  );
}

test("Progress는 완료한 레슨과 실습을 이름·시각과 함께 최신순으로 보여 준다", async () => {
  vi.mocked(api.listLabs).mockResolvedValue([
    lab("x", "터미널 실습", Date.UTC(2026, 11, 5)),
    lab("y", "아직 안 한 실습", null),
    lab("z", "먼저 한 실습", Date.UTC(2026, 10, 20)),
  ]);
  show(<Progress />);
  const items = await screen.findAllByRole("listitem");
  expect(items.map((li) => li.textContent?.replace(/\d{4}.*$/, "").trim())).toEqual([
    "실습터미널 실습",
    "레슨첫 레슨",
    "실습먼저 한 실습",
  ]);
  const time = within(items[0]!).getByText(/2026/);
  expect(time).toHaveAttribute("datetime", new Date(Date.UTC(2026, 11, 5)).toISOString());
  expect(screen.queryByText("아직 안 한 실습")).toBeNull();
});

test("Progress: 완료한 것이 없으면 안내 문구를 보여 준다", async () => {
  vi.mocked(api.getLearning).mockResolvedValue({ courses: [], completions: [], recent: [] });
  vi.mocked(api.listLabs).mockResolvedValue([lab("y", "실습", null)]);
  show(<Progress />);
  expect(await screen.findByText("아직 완료한 레슨이 없습니다.")).toBeInTheDocument();
});

test("Dashboard 전체 진행률은 레슨과 실습을 함께 센다", async () => {
  vi.mocked(api.listLabs).mockResolvedValue([lab("x", "실습 1", 5), lab("y", "실습 2", null)]);
  show(<Dashboard />);
  // 레슨 2개 중 1개 + 실습 2개 중 1개 = 4개 중 2개
  expect(await screen.findByText("4개 중 2개 완료")).toBeInTheDocument();
  expect(screen.getByText(/50%/)).toBeInTheDocument();
  expect(screen.getByRole("progressbar", { name: "전체 진행률" })).toHaveAttribute("max", "4");
});

test("Dashboard: 실습을 불러오지 못하면 오류와 다시 시도를 보여 준다", async () => {
  vi.mocked(api.listLabs).mockRejectedValue("storage");
  show(<Dashboard />);
  expect(await screen.findByRole("alert")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "다시 시도" })).toBeInTheDocument();
});
