import { render } from "@testing-library/react";
import { Terminal, type TerminalReply } from "./Terminal";

// jsdom에는 xterm이 화면을 열 때 쓰는 것들이 없다.
beforeAll(() => {
  window.matchMedia ??= () =>
    ({
      matches: false,
      addListener() {},
      removeListener() {},
      addEventListener() {},
      removeEventListener() {},
    }) as never;
  window.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
  };
});

test("붙여넣은 줄은 차례로 실행하고, less가 열리면 닫은 뒤에 이어 간다", async () => {
  const sent: string[] = [];
  const run = vi.fn(async (line: string): Promise<TerminalReply> => {
    sent.push(line);
    const screens =
      line === "less a"
        ? [{ kind: "less" as const, name: "a", text: "x\n", numbers: false, chop: false }]
        : [];
    return { output: "", clear: false, screens };
  });
  const { container } = render(
    <Terminal label="t" stage={1} title="t" resumed log={[]} prompt="$ " fontSize={14} run={run} />,
  );
  const input = container.querySelector("textarea")!;
  const paste = (text: string) => {
    const event = new Event("paste", { bubbles: true, cancelable: true });
    Object.assign(event, { clipboardData: { getData: () => text } });
    input.dispatchEvent(event);
  };
  const settle = () => new Promise((done) => setTimeout(done, 50));

  paste("pwd\nless a\nwhoami\nls");
  await settle();
  expect(sent).toEqual(["pwd", "less a"]);
  // 떠 있는 less에 q를 보내면 남은 줄이 이어지고, 마지막 줄은 실행하지 않는다.
  paste("q");
  await settle();
  expect(sent).toEqual(["pwd", "less a", "whoami"]);
  paste("\n");
  await settle();
  expect(sent).toEqual(["pwd", "less a", "whoami", "ls"]);
});
