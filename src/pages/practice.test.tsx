import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { StrictMode } from "react";
import { createMemoryRouter, RouterProvider } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { Lab } from "./Lab";
import { Practice } from "./Practice";

vi.mock("@/lib/api");
// xterm.js는 실제 브라우저가 필요하므로 가짜 터미널로 바꾼다. 입력 편집은 lineEditor 테스트가 맡는다.
vi.mock("@/components/Terminal", () => ({
  Terminal: ({ run, prompt }: { run: (line: string) => Promise<unknown>; prompt: string }) => (
    <div data-testid="terminal">
      <span>{prompt}</span>
      <button onClick={() => void run("ls")}>명령 실행</button>
    </div>
  ),
}));

const started: api.LabStarted = {
  session: "s1",
  labId: "demo",
  title: "데모 실습",
  intro: "**안내** 문장",
  goals: [
    { id: "a", text: "첫 목표" },
    { id: "b", text: "둘째 목표" },
  ],
  done: [false, false],
  hintsTotal: 2,
  prompt: "student@hood:~$ ",
  web: null,
};
const reply = (over: Partial<api.LabReply>): api.LabReply => ({
  output: "",
  clear: false,
  prompt: "student@hood:~$ ",
  done: [false, false],
  completed: false,
  saveFailed: false,
  ...over,
});

function show(ui = <Lab />, strict = false) {
  const router = createMemoryRouter(
    [
      { path: "/practice", element: <Practice /> },
      { path: "/practice/:labId", element: ui },
    ],
    { initialEntries: ["/practice/demo"] },
  );
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const tree = (
    <QueryClientProvider client={client}>
      <RouterProvider router={router} />
    </QueryClientProvider>
  );
  return render(strict ? <StrictMode>{tree}</StrictMode> : tree);
}

const click = (name: string) => fireEvent.click(screen.getByRole("button", { name }));

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(api.startLab).mockResolvedValue(started);
});

test("실습 목록은 완료한 실습을 표시하고 각 실습으로 연결한다", async () => {
  vi.mocked(api.listLabs).mockResolvedValue([
    {
      id: "a",
      title: "첫 실습",
      summary: "요약 A",
      minutes: 10,
      goals: 5,
      completed: true,
      completedAt: 1,
    },
    {
      id: "b",
      title: "둘째 실습",
      summary: "요약 B",
      minutes: 15,
      goals: 4,
      completed: false,
      completedAt: null,
    },
  ]);
  const router = createMemoryRouter([{ path: "/", element: <Practice /> }]);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  const first = await screen.findByRole("link", { name: /첫 실습/ });
  expect(first).toHaveAttribute("href", "/practice/a");
  expect(within(first).getByText("완료")).toBeInTheDocument();
  expect(first).toHaveTextContent("목표 5개");
  expect(within(screen.getByRole("link", { name: /둘째 실습/ })).queryByText("완료")).toBeNull();
});

test("실습을 시작해 목표를 보여 주고, 화면을 떠나면 세션을 종료한다", async () => {
  const { unmount } = show();
  expect(await screen.findByRole("heading", { name: "데모 실습" })).toBeInTheDocument();
  expect(api.startLab).toHaveBeenCalledWith("demo");
  expect(screen.getByText("안내")).toBeInTheDocument();
  expect(screen.getByTestId("terminal")).toHaveTextContent("student@hood:~$");
  expect(screen.getByRole("heading", { name: "목표 (0/2)" })).toBeInTheDocument();
  expect(screen.getByText("첫 목표")).toBeInTheDocument();
  unmount();
  expect(api.stopLab).toHaveBeenCalledWith("s1");
});

test("StrictMode처럼 두 번 시작해도 앞 세션은 정리하고 하나만 남긴다", async () => {
  vi.mocked(api.startLab)
    .mockResolvedValueOnce({ ...started, session: "s1" })
    .mockResolvedValueOnce({ ...started, session: "s2" });
  const { unmount } = show(<Lab />, true);
  await screen.findByRole("heading", { name: "데모 실습" });
  expect(api.stopLab).toHaveBeenCalledWith("s1");
  expect(api.stopLab).not.toHaveBeenCalledWith("s2");
  unmount();
  expect(api.stopLab).toHaveBeenCalledWith("s2");
});

test("명령 결과로 목표가 달성 표시되고, 모두 달성하면 완료를 알린다", async () => {
  show();
  await screen.findByRole("heading", { name: "데모 실습" });

  vi.mocked(api.labInput).mockResolvedValueOnce(reply({ done: [true, false] }));
  click("명령 실행");
  await waitFor(() =>
    expect(screen.getByRole("heading", { name: "목표 (1/2)" })).toBeInTheDocument(),
  );
  expect(api.labInput).toHaveBeenCalledWith("s1", "ls");
  expect(screen.getByText(/첫 목표/)).toHaveTextContent("(달성)");
  expect(screen.getByText(/둘째 목표/)).toHaveTextContent("(아직)");
  expect(screen.queryByText(/모든 목표를 달성했습니다/)).toBeNull();

  vi.mocked(api.labInput).mockResolvedValueOnce(reply({ done: [true, true], completed: true }));
  click("명령 실행");
  expect(await screen.findByText(/모든 목표를 달성했습니다/)).toBeInTheDocument();
  expect(screen.queryByRole("alert")).toBeNull();
});

test("완료했는데 저장하지 못하면 알린다", async () => {
  show();
  await screen.findByRole("heading", { name: "데모 실습" });
  vi.mocked(api.labInput).mockResolvedValueOnce(
    reply({ done: [true, true], completed: true, saveFailed: true }),
  );
  click("명령 실행");
  expect(await screen.findByRole("alert")).toHaveTextContent("완료를 저장하지 못했습니다");
});

test("힌트는 한 단계씩 열리고 모두 열면 버튼이 꺼진다", async () => {
  show();
  await screen.findByRole("heading", { name: "데모 실습" });
  vi.mocked(api.labHint)
    .mockResolvedValueOnce({ hint: "첫 힌트", shown: 1, total: 2 })
    .mockResolvedValueOnce({ hint: "둘째 힌트", shown: 2, total: 2 });
  expect(screen.queryByText("첫 힌트")).toBeNull();

  click("힌트 보기 (0/2)");
  expect(await screen.findByText("첫 힌트")).toBeInTheDocument();
  expect(screen.queryByText("둘째 힌트")).toBeNull();
  // 첫 요청이 끝나 버튼이 다시 켜질 때까지 기다린다(요청 중에는 비활성).
  await waitFor(() =>
    expect(screen.getByRole("button", { name: "힌트 보기 (1/2)" })).toBeEnabled(),
  );
  click("힌트 보기 (1/2)");
  expect(await screen.findByText("둘째 힌트")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "힌트를 모두 열었습니다" })).toBeDisabled();
  expect(api.labHint).toHaveBeenCalledWith("s1");
});

test("초기화는 확인한 뒤에만 실행하고, 목표와 힌트도 처음으로 돌린다", async () => {
  show();
  await screen.findByRole("heading", { name: "데모 실습" });
  vi.mocked(api.labInput).mockResolvedValueOnce(reply({ done: [true, false] }));
  vi.mocked(api.labHint).mockResolvedValueOnce({ hint: "첫 힌트", shown: 1, total: 2 });
  click("명령 실행");
  click("힌트 보기 (0/2)");
  await screen.findByText("첫 힌트");

  click("처음부터 다시");
  expect(screen.getByRole("button", { name: "취소" })).toHaveFocus();
  click("취소");
  expect(api.resetLab).not.toHaveBeenCalled();
  expect(screen.getByText("첫 힌트")).toBeInTheDocument();

  vi.mocked(api.resetLab).mockResolvedValue(started);
  click("처음부터 다시");
  click("초기화");
  await waitFor(() => expect(api.resetLab).toHaveBeenCalledWith("s1"));
  await waitFor(() => expect(screen.queryByText("첫 힌트")).toBeNull());
  expect(screen.getByRole("heading", { name: "목표 (0/2)" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "처음부터 다시" })).toBeInTheDocument();
});

test("웹 실습은 터미널 대신 가짜 브라우저를 보여 주고, 완료하면 안내를 보인다", async () => {
  vi.mocked(api.startLab).mockResolvedValue({
    ...started,
    prompt: "",
    web: {
      address: "hood.lab/login",
      vulnerableCode: "v",
      safeCode: "s",
      outro: "실제 서비스는 불법",
    },
  });
  show();
  await screen.findByRole("heading", { name: "데모 실습" });
  expect(screen.queryByTestId("terminal")).toBeNull();
  expect(screen.getByTestId("address-bar")).toHaveTextContent("hood.lab/login");
  expect(screen.queryByText("실제 서비스는 불법")).toBeNull();

  vi.mocked(api.labWeb).mockResolvedValueOnce({
    safe: false,
    exchange: null,
    log: [],
    done: [true, true],
    completed: true,
    saveFailed: false,
  });
  click("로그인");
  expect(await screen.findByText("실제 서비스는 불법")).toBeInTheDocument();
  expect(screen.getByRole("heading", { name: "목표 (2/2)" })).toBeInTheDocument();
  expect(screen.getByText(/모든 목표를 달성했습니다/)).toBeInTheDocument();
});

test("세션이 끊기면 안내하고 다시 시작할 수 있다", async () => {
  show();
  await screen.findByRole("heading", { name: "데모 실습" });
  vi.mocked(api.labInput).mockRejectedValueOnce("unknown_session");
  click("명령 실행");
  expect(await screen.findByRole("alert")).toHaveTextContent("연결이 끊겼습니다");
  vi.mocked(api.startLab).mockResolvedValue({ ...started, session: "s2" });
  click("다시 시작");
  await waitFor(() => expect(api.startLab).toHaveBeenCalledTimes(2));
  expect(api.stopLab).toHaveBeenCalledWith("s1");
  await screen.findByRole("heading", { name: "목표 (0/2)" });
  expect(screen.queryByRole("alert")).toBeNull();
});

test("시작하지 못하면 오류와 다시 시도 버튼을 보여 준다", async () => {
  vi.mocked(api.startLab).mockRejectedValueOnce("lab_failed");
  show();
  expect(await screen.findByRole("alert")).toHaveTextContent("시작하지 못했습니다");
  click("다시 시도");
  await screen.findByRole("heading", { name: "데모 실습" });
  expect(api.startLab).toHaveBeenCalledTimes(2);
});
