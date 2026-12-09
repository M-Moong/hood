import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { LoginBrowser } from "./LoginBrowser";

vi.mock("@/lib/api");

const web: api.WebStarted = {
  address: "hood.lab/login",
  vulnerableCode: "query = 'a' + username",
  safeCode: "query = ? + ?",
  outro: "불법입니다",
};
const reply = (over: Partial<api.WebReply> = {}): api.WebReply => ({
  safe: false,
  exchange: null,
  log: [],
  done: [false],
  completed: false,
  saveFailed: false,
  ...over,
});

function show() {
  const onReply = vi.fn();
  const onLost = vi.fn();
  render(<LoginBrowser session="s1" web={web} onReply={onReply} onLost={onLost} />);
  return { onReply, onLost };
}

const type = (label: string, value: string) =>
  fireEvent.change(screen.getByLabelText(label), { target: { value } });
const click = (name: string) => fireEvent.click(screen.getByRole("button", { name }));

beforeEach(() => vi.resetAllMocks());

test("주소창은 표시만 하고 입력할 수 없다", () => {
  show();
  expect(screen.getByTestId("address-bar")).toHaveTextContent("hood.lab/login");
  expect(screen.queryByRole("textbox", { name: /주소/ })).toBeNull();
  expect(screen.getAllByRole("textbox")).toHaveLength(2);
});

test("로그인하면 요청을 보내고 응답 화면·요청/응답을 보여 준다", async () => {
  const { onReply } = show();
  vi.mocked(api.labWeb).mockResolvedValueOnce(
    reply({
      done: [true],
      exchange: {
        request: "POST /login\n\nusername=admin%27+--",
        status: 200,
        response: "HTTP/1.1 200 OK\n\nadmin 님으로 로그인했어요.",
        page: "admin 님으로 로그인했어요.",
        ok: true,
      },
    }),
  );
  type("아이디", "admin' --");
  type("비밀번호", "x");
  click("로그인");
  expect(await screen.findByRole("status")).toHaveTextContent("admin 님으로 로그인했어요.");
  expect(api.labWeb).toHaveBeenCalledWith("s1", {
    type: "login",
    username: "admin' --",
    password: "x",
  });
  expect(screen.getByLabelText("요청")).toHaveTextContent("username=admin%27+--");
  expect(screen.getByLabelText("응답")).toHaveTextContent("HTTP/1.1 200 OK");
  expect(onReply).toHaveBeenCalledWith(expect.objectContaining({ done: [true] }));
});

test("서버 쿼리 로그는 열 때 서버에 알리고 최신 내용을 보여 준다", async () => {
  show();
  vi.mocked(api.labWeb).mockResolvedValueOnce(reply({ log: ["#1 [취약한 코드]\n쿼리: SELECT 1"] }));
  expect(screen.queryByText(/쿼리: SELECT 1/)).toBeNull();
  click("서버 쿼리 로그 열기");
  expect(await screen.findByText(/쿼리: SELECT 1/)).toBeInTheDocument();
  expect(api.labWeb).toHaveBeenCalledWith("s1", { type: "view_log" });
  expect(screen.getByRole("button", { name: "서버 쿼리 로그 닫기" })).toHaveAttribute(
    "aria-expanded",
    "true",
  );
  click("서버 쿼리 로그 닫기");
  expect(screen.queryByText(/쿼리: SELECT 1/)).toBeNull();
});

test("요청이 없을 때 로그를 열면 안내한다", async () => {
  show();
  vi.mocked(api.labWeb).mockResolvedValueOnce(reply());
  click("서버 쿼리 로그 열기");
  expect(await screen.findByText("아직 요청이 없어요. 먼저 로그인해 보세요.")).toBeInTheDocument();
});

test("취약/안전 코드 토글은 서버 모드를 바꾸고 해당 코드를 보여 준다", async () => {
  show();
  expect(screen.getByLabelText("취약한 코드")).toHaveTextContent("query = 'a' + username");
  expect(screen.getByText("지금 서버는 취약한 코드로 돌아가요.")).toBeInTheDocument();

  vi.mocked(api.labWeb).mockResolvedValueOnce(reply({ safe: true }));
  click("안전한 코드");
  expect(await screen.findByLabelText("안전한 코드", { selector: "pre" })).toHaveTextContent(
    "query = ? + ?",
  );
  expect(api.labWeb).toHaveBeenCalledWith("s1", { type: "mode", safe: true });
  expect(screen.getByRole("button", { name: "안전한 코드" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  expect(screen.getByText("지금 서버는 안전한 코드로 돌아가요.")).toBeInTheDocument();
});

test("요청에 실패하면 연결 끊김을 알린다", async () => {
  const { onLost } = show();
  vi.mocked(api.labWeb).mockRejectedValueOnce("unknown_session");
  click("로그인");
  await waitFor(() => expect(onLost).toHaveBeenCalled());
  expect(screen.getByRole("button", { name: "로그인" })).toBeEnabled();
});
