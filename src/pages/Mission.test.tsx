import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, fireEvent, render, screen } from "@testing-library/react";
import { createMemoryRouter, RouterProvider } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { overview } from "@/test/fixtures";
import { Mission } from "./Mission";

vi.mock("@/lib/api");
// xterm은 jsdom에서 그릴 수 없다. 한 줄을 보내는 버튼으로 바꾼다.
vi.mock("@/components/Terminal", () => ({
  Terminal: ({ run }: { run: (line: string) => Promise<unknown> }) => (
    <button onClick={() => void run("cmd")}>입력</button>
  ),
}));

const reply = (extra: Partial<api.MissionReply> = {}): api.MissionReply => ({
  output: "",
  clear: false,
  prompt: "$ ",
  done: [false, false],
  failed: false,
  mistake: null,
  result: null,
  ...extra,
});

async function open() {
  const router = createMemoryRouter([{ path: "/missions/:missionId", element: <Mission /> }], {
    initialEntries: ["/missions/a"],
  });
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  await screen.findByRole("heading", { name: "미션 a" });
}

it("제목 위에 트랙 안 순서를 붙인다", async () => {
  await open();
  expect(screen.getByText("STAGE 01")).toBeInTheDocument();
});

const send = async (r: api.MissionReply) => {
  vi.mocked(api.missionInput).mockResolvedValueOnce(r);
  await act(async () => fireEvent.click(screen.getByRole("button", { name: "입력" })));
};
const reaction = () => screen.queryByTestId("hoodman-reaction");

beforeEach(() => {
  vi.mocked(api.getMissions).mockResolvedValue(overview());
  vi.mocked(api.getSettings).mockResolvedValue({ fontSize: "medium", progressView: "cards" });
  vi.mocked(api.stopMission).mockResolvedValue(undefined);
  vi.mocked(api.startMission).mockResolvedValue({
    session: "s1",
    missionId: "a",
    briefing: "해 봐라",
    goals: [
      { id: "x", text: "첫 목표" },
      { id: "y", text: "둘째 목표" },
    ],
    done: [false, false],
    prompt: "$ ",
    nudge: "힌트 볼까?",
    resumed: false,
    log: [],
    hints: [],
  });
});
afterEach(() => vi.useRealTimers());

test("흔한 실수에만 반응하고, 오류 3번째에 힌트를 권한다", async () => {
  await open();
  await send(reply());
  expect(reaction()).toBeNull();
  await send(reply({ failed: true, mistake: "오타다" }));
  expect(reaction()).toHaveTextContent("오타다");
  await send(reply({ failed: true }));
  expect(reaction()).toHaveTextContent("오타다");
  await send(reply({ failed: true }));
  expect(reaction()).toHaveTextContent("힌트 볼까?");
  // 목표를 달성하면 반응이 사라지고 다시 센다.
  await send(reply({ done: [true, false] }));
  expect(reaction()).toBeNull();
  await send(reply({ done: [true, false], failed: true }));
  expect(reaction()).toBeNull();
});

test("60초 동안 진행이 없으면 힌트를 권한다", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  await open();
  await act(() => vi.advanceTimersByTimeAsync(59_000));
  expect(reaction()).toBeNull();
  await act(() => vi.advanceTimersByTimeAsync(2_000));
  expect(reaction()).toHaveTextContent("힌트 볼까?");
});

test("힌트는 3단계까지 열리고, 완료하면 해설과 새 카드를 보여 준다", async () => {
  await open();
  const levels = ["방향 글", "명령 글", "ls -a"];
  for (const [i, text] of levels.entries()) {
    vi.mocked(api.missionHint).mockResolvedValueOnce({ goal: 0, level: i + 1, text });
    const label = ["힌트 보기", "힌트 더 보기", "정답 보기"][i]!;
    await act(async () => fireEvent.click(screen.getByRole("button", { name: label })));
    expect(screen.getByText(text)).toBeInTheDocument();
  }
  expect(screen.getByRole("button", { name: "힌트를 모두 열었어요" })).toBeDisabled();

  await send(
    reply({
      done: [true, true],
      result: { assisted: true, line: "흥.", explain: ["하나", "둘", "셋"], saveFailed: false },
    }),
  );
  expect(screen.getByRole("heading", { name: "도움받아 완료" })).toBeInTheDocument();
  expect(screen.getByTestId("hoodman-success")).toHaveTextContent("흥.");
  expect(screen.getByRole("heading", { name: "카드 a" })).toBeInTheDocument();
  expect(screen.getByRole("link", { name: "다음 미션" })).toBeInTheDocument();
});

test("안내 패널을 접고 펼친다", async () => {
  await open();
  fireEvent.click(screen.getByRole("button", { name: "안내 접기" }));
  expect(screen.getByRole("button", { name: "안내 펼치기" })).toHaveAttribute(
    "aria-expanded",
    "false",
  );
});
