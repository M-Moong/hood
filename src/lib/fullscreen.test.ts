import { openScreen } from "./fullscreen";

function terminal(rows = 4) {
  let out = "";
  return { cols: 20, rows, write: (s: string) => void (out += s), read: () => out };
}
const none = async () => null;

test("less는 대체 화면에서 열고 q로 돌아온다", () => {
  const term = terminal();
  const done = vi.fn();
  const app = openScreen(
    term,
    { kind: "less", name: "a", text: "a\n", numbers: false, chop: false },
    none,
    done,
  )!;
  expect(term.read()).toContain("\x1b[?1049h");
  app.key("q");
  app.key("q");
  expect(term.read().endsWith("\x1b[?1049l")).toBe(true);
  expect(done).toHaveBeenCalledTimes(1);
});

test("more는 화면보다 짧으면 바로 끝나고, 길면 --More--에서 멈춘다", () => {
  const short = vi.fn();
  expect(openScreen(terminal(), { kind: "more", text: "a\nb\n" }, none, short)).toBeNull();
  expect(short).toHaveBeenCalled();

  const term = terminal();
  const done = vi.fn();
  const app = openScreen(term, { kind: "more", text: "1\n2\n3\n4\n5\n6\n7\n8\n" }, none, done)!;
  expect(term.read()).toContain("--More--(37%)");
  app.key("\r");
  expect(term.read()).toContain("--More--(50%)");
  app.key(" ");
  expect(term.read()).toContain("--More--(87%)");
  app.key(" ");
  expect(done).toHaveBeenCalled();
  expect(term.read()).not.toContain("\x1b[?1049h");

  const quit = vi.fn();
  openScreen(terminal(), { kind: "more", text: "1\n2\n3\n4\n5\n" }, none, quit)!.key("q");
  expect(quit).toHaveBeenCalled();
});

test("nano 저장 중의 키는 버리고, 저장 결과를 받아 나간다. 붙여넣기의 줄바꿈은 새 줄이다", async () => {
  const term = terminal(10);
  const done = vi.fn();
  let finish!: (error: string | null) => void;
  const save = vi.fn(() => new Promise<string | null>((r) => (finish = r)));
  const app = openScreen(term, { kind: "nano", name: "f", text: "", message: "" }, save, done)!;
  app.key("a\r\nb");
  app.key("\x18");
  app.key("y");
  app.key("\r");
  app.key("zzz");
  expect(save).toHaveBeenCalledExactlyOnceWith("f", "a\nb\n");
  expect(done).not.toHaveBeenCalled();
  finish(null);
  await Promise.resolve();
  expect(done).toHaveBeenCalled();
});
