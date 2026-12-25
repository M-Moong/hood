import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, fireEvent, render, screen } from "@testing-library/react";
import { createMemoryRouter, RouterProvider } from "react-router";
import { vi } from "vitest";
import { ko } from "@/i18n/ko";
import { voices } from "@/i18n/tones";
import * as api from "@/lib/api";
import { useJustCleared } from "@/lib/justCleared";
import { overview } from "@/test/fixtures";
import { Mission } from "./Mission";

vi.mock("@/lib/api");
// xterm은 jsdom에서 그릴 수 없다. 한 줄을 보내는 버튼으로 바꾼다.
vi.mock("@/components/Terminal", () => ({
  Terminal: ({ run }: { run: (line: string) => Promise<{ cleared?: { done: () => void } }> }) => (
    <button onClick={() => void run("cmd").then((r) => r.cleared?.done())}>입력</button>
  ),
}));

// jsdom에는 showModal이 없다.
HTMLDialogElement.prototype.showModal = function () {
  this.open = true;
};

const reply = (extra: Partial<api.MissionReply> = {}): api.MissionReply => ({
  output: "",
  clear: false,
  screens: [],
  prompt: "$ ",
  done: [false, false],
  failed: false,
  mistake: null,
  missing: false,
  result: null,
  gameOver: false,
  reason: null,
  ...extra,
});

async function open(id = "a") {
  const router = createMemoryRouter(
    [
      { path: "/missions", element: <p>지도</p> },
      { path: "/missions/:missionId", element: <Mission /> },
    ],
    {
      initialEntries: [`/missions/${id}`],
    },
  );
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  await screen.findByRole("heading", { name: `미션 ${id}` });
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

const started: api.MissionStarted = {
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
  placement: false,
  resumed: false,
  log: [],
  hints: [],
  missing: false,
};

beforeEach(() => {
  vi.mocked(api.getMissions).mockResolvedValue(overview());
  vi.mocked(api.getSettings).mockResolvedValue({ zoom: 100, progressView: "cards" });
  vi.mocked(api.stopMission).mockResolvedValue(undefined);
  vi.mocked(api.startMission).mockResolvedValue(started);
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

test("필요한 파일을 잃으면 한 번 말하고 되찾으면 거둔다", async () => {
  await open();
  await send(reply({ missing: true }));
  expect(reaction()).toHaveTextContent("원본을 날렸군");
  await send(reply({ missing: true, mistake: "오타다" }));
  await send(reply({ missing: true, failed: true }));
  expect(reaction()).toHaveTextContent("오타다");
  await send(reply());
  expect(reaction()).toBeNull();
});

test("고른 말투로 화면 대사를 말한다", async () => {
  vi.mocked(api.getSettings).mockResolvedValue({
    zoom: 100,
    progressView: "cards",
    tone: "senior",
  });
  await open();
  await send(reply({ missing: true }));
  expect(reaction()).toHaveTextContent(voices.senior.lostFile);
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
  expect(screen.getByText(ko.mission.hintNote)).toBeInTheDocument();
  const levels = ["방향 글", "명령 글", "ls -a"];
  for (const [i, text] of levels.entries()) {
    vi.mocked(api.missionHint).mockResolvedValueOnce({ goal: 0, level: i + 1, text });
    await act(async () => fireEvent.click(screen.getByRole("button", { name: "힌트 보기" })));
    expect(screen.getByText(text)).toBeInTheDocument();
  }
  expect(screen.getByRole("button", { name: "힌트 보기" })).toBeDisabled();
  expect(screen.queryByText(ko.mission.hintNote)).toBeNull();

  await send(
    reply({
      done: [true, true],
      result: {
        assisted: true,
        secs: 75,
        sections: [
          { goals: [0], commands: ["ls -a", "cat x"], answer: ["ls"] },
          { goals: [1], commands: [], answer: ["cat"] },
        ],
        line: "흥.",
        explain: ["하나", "둘", "셋"],
        saveFailed: false,
      },
    }),
  );
  expect(screen.getByRole("heading", { name: "훈수 받음" })).toBeInTheDocument();
  expect(ko.mission.clearLines).toContain(screen.getByTestId("hoodman-success").textContent);
  expect(screen.getByRole("heading", { name: "카드 a" })).toBeInTheDocument();
  expect(screen.queryByRole("link", { name: "다음 미션" })).toBeNull();

  const dialog = screen.getByRole("dialog", { name: "STAGE 01 결과" });
  expect(dialog).toHaveTextContent("1분 15초");
  expect(dialog).toHaveTextContent("3개");
  // 목표마다 "내가 친 명령"과 "모범 답안"이 따로 읽히고, `$`는 글자에 끼지 않는다.
  const box = (goal: number, title: string) =>
    screen.getByRole("list", { name: `목표 ${goal} ${title}` });
  expect(box(1, "내가 친 명령")).toHaveTextContent(/^ls -acat x$/);
  expect(box(1, "모범 답안")).toHaveTextContent(/^ls$/);
  expect(box(2, "내가 친 명령")).toHaveTextContent("따로 친 명령 없음");
  expect(box(2, "모범 답안")).toHaveTextContent(/^cat$/);
  // 목표를 깬 줄(마지막 줄)에만 ✓.
  const hit = screen.getByRole("img", { name: "목표 달성" });
  expect(hit.closest("li")).toHaveTextContent("cat x");
  expect(useJustCleared.getState().id).toBe("a");
  fireEvent.keyDown(dialog, { key: "Escape" });
  expect(dialog).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "닫기" }));
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("다음 스테이지는 다른 챕터의 열린 미션으로 넘어가지 않는다", async () => {
  const data = overview([
    ["a", false],
    ["b", false],
    ["p", false],
  ]);
  data.tracks.unshift({
    ...data.tracks[0]!,
    missions: [{ ...data.tracks[0]!.missions[0]!, id: "z" }],
  });
  vi.mocked(api.getMissions).mockResolvedValue(data);
  await open();
  await send(
    reply({
      done: [true, true],
      result: {
        assisted: false,
        secs: 1,
        sections: [],
        line: "흥.",
        explain: ["하나", "둘", "셋"],
        saveFailed: false,
      },
    }),
  );
  expect(screen.getByRole("button", { name: "닫기" })).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "다음 스테이지" })).toBeNull();
});

test("안내 패널은 접기 버튼 없이 항상 보인다", async () => {
  await open();
  expect(screen.queryByRole("button", { name: /안내 (접기|펼치기)/ })).toBeNull();
  expect(screen.getByRole("complementary", { name: "미션 안내" })).toBeVisible();
});

const boss = { ...started, missionId: "p", nudge: "", placement: true };
const click = (name: string) =>
  act(async () => fireEvent.click(screen.getByRole("button", { name })));

test("보스: 힌트 없이 확인으로만 채점한다. 실패하면 멘트, 성공하면 혼자 격파", async () => {
  vi.mocked(api.startMission).mockResolvedValue(boss);
  await open("p");
  expect(screen.queryByRole("button", { name: "힌트 보기" })).toBeNull();
  expect(screen.queryByText("개념 카드")).toBeNull();
  expect(screen.getByRole("heading", { name: "목표 2개" })).toBeInTheDocument();
  for (let i = 0; i < 3; i++) await send(reply({ failed: true }));
  expect(reaction()).toBeNull();

  vi.mocked(api.checkMission).mockResolvedValueOnce({
    type: "failed",
    line: "애송이.",
    met: 1,
    restarted: boss,
  });
  await click("확인");
  await click("계속하기");
  expect(screen.queryByRole("dialog")).toBeNull();
  await click("확인");
  fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(api.checkMission).not.toHaveBeenCalled();

  await click("확인");
  await click("채점");
  expect(reaction()).toHaveTextContent("목표 2개 중 1개 달성. 애송이.");

  vi.mocked(api.checkMission).mockResolvedValueOnce({
    type: "cleared",
    result: {
      assisted: false,
      secs: 1,
      sections: [],
      line: "흥.",
      explain: ["하나", "둘", "셋"],
      saveFailed: false,
    },
  });
  await click("확인");
  await click("채점");
  expect(screen.getByText("CLEAR")).toBeInTheDocument();
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(await screen.findByText("지도", {}, { timeout: 3000 })).toBeInTheDocument();
});

test("보스: 되돌릴 수 없는 실수는 게임오버, 처음부터 다시 한다", async () => {
  vi.mocked(api.startMission).mockResolvedValue(boss);
  vi.mocked(api.resetMission).mockResolvedValue(boss);
  await open("p");
  await send(reply({ gameOver: true, reason: "menu.txt 파일이 비었어요." }));
  expect(screen.getByText("menu.txt 파일이 비었어요.")).toBeInTheDocument();
  expect(screen.getByRole("heading", { name: "GAME OVER" })).toHaveFocus();
  expect(screen.queryByRole("button", { name: "입력" })).toBeNull();
  await click("처음부터 다시");
  expect(screen.getByRole("button", { name: "확인" })).toBeInTheDocument();
});

test("힌트를 누를 때 세션이 만료됐으면 알리고 다시 시작한다", async () => {
  await open();
  vi.mocked(api.missionHint).mockRejectedValueOnce("unknown_session");
  fireEvent.click(screen.getByRole("button", { name: ko.mission.hintButton }));
  expect(await screen.findByRole("alert")).toHaveTextContent(ko.mission.expired);
  vi.mocked(api.startMission).mockClear();
  fireEvent.click(screen.getByRole("button", { name: ko.mission.restart }));
  await screen.findByRole("button", { name: "입력" });
  expect(api.startMission).toHaveBeenCalledOnce();
  expect(screen.queryByRole("alert")).toBeNull();
});

it("목표와 실수 안내의 백틱은 코드로, 힌트 정답의 셸 백틱은 글자 그대로 보인다", async () => {
  vi.mocked(api.startMission).mockResolvedValue({
    ...started,
    goals: [{ id: "x", text: "`id` 치기" }, started.goals[1]!],
    hints: [{ goal: 0, level: 3, text: "echo `id`" }],
  });
  await open();
  expect(screen.getByText("id", { selector: "code" })).toBeInTheDocument();
  expect(screen.getByText("echo `id`")).toBeInTheDocument();
  await send(reply({ mistake: "`cat`으로 봐라" }));
  expect(reaction()).toHaveTextContent(/^cat으로 봐라$/);
});
