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

test("붙여넣은 줄은 Enter 전에는 실행하지 않고, less가 열리면 닫은 뒤에 이어 간다", async () => {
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
  // xterm이 bracketed paste 모드를 켜고 화면이 준비될 때까지 기다린다.
  const settle = () => new Promise((done) => setTimeout(done, 50));
  const paste = (text: string) => {
    const event = new Event("paste", { bubbles: true, cancelable: true });
    Object.assign(event, { clipboardData: { getData: () => text } });
    input.dispatchEvent(event);
  };
  const press = (key: string, keyCode: number) =>
    input.dispatchEvent(new KeyboardEvent("keydown", { key, keyCode, bubbles: true }));
  await settle();

  paste("pwd\nless a\nwhoami\n");
  await settle();
  expect(sent).toEqual([]);
  press("Enter", 13);
  await settle();
  expect(sent).toEqual(["pwd", "less a"]);
  // 떠 있는 less에 q를 보내면 남은 줄이 이어진다. 끝의 줄바꿈은 빈 줄로 실행하지 않는다.
  paste("q");
  await settle();
  expect(sent).toEqual(["pwd", "less a", "whoami"]);
});
