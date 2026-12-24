import { Terminal } from "@xterm/xterm";
import { nanoKey, nanoSaved, nanoView, openNano, type Nano, type NanoResult } from "./nano";

const size = { cols: 80, rows: 10 };
const open = () => openNano("one\ntwo 한글\nthree\n", "memo.txt", "Read 3 lines");

function press(keys: string[], start: Nano = open(), s = size) {
  let result: NanoResult = { state: start };
  for (const k of keys) result = nanoKey(result.state, k, s);
  return result;
}
const text = (keys: string[]) => press(keys).state.lines.join("|");
const at = (keys: string[]) => {
  const { row, col } = press(keys).state;
  return [row, col];
};

async function screen(n: Nano, s = size) {
  const term = new Terminal({ ...s, allowProposedApi: true });
  await new Promise<void>((done) => term.write(nanoView(n, s), done));
  const b = term.buffer.active;
  const rows = Array.from({ length: s.rows }, (_, i) =>
    b.getLine(i)!.translateToString(true).trimEnd(),
  );
  const cursor = [b.cursorY, b.cursorX];
  term.dispose();
  return { rows, cursor };
}

test.each([
  ["아래·오른쪽", ["\x1b[B", "\x1b[C"], [1, 1]],
  ["위", ["\x1b[B", "\x1b[A"], [0, 0]],
  ["왼쪽은 윗줄 끝으로", ["\x1b[B", "\x1b[D"], [0, 3]],
  ["오른쪽은 다음 줄 처음으로", ["\x05", "\x1b[C"], [1, 0]],
  ["Ctrl+N, Ctrl+F", ["\x0e", "\x06"], [1, 1]],
  ["Ctrl+P, Ctrl+B", ["\x0e", "\x06", "\x10", "\x02"], [0, 0]],
  ["End, Home", ["\x1b[F", "\x1b[H"], [0, 0]],
  ["Ctrl+E, Ctrl+A", ["\x05", "\x01"], [0, 0]],
  ["PageDown, PageUp", ["\x1b[6~", "\x1b[5~"], [0, 0]],
  ["Ctrl+V", ["\x16"], [2, 0]],
  ["Ctrl+Y", ["\x16", "\x19"], [0, 0]],
])("이동: %s", (_, keys, want) => {
  expect(at(keys)).toEqual(want);
});

test.each([
  ["입력", ["A", "한"], "A한one|two 한글|three"],
  ["Tab", ["\t"], "\tone|two 한글|three"],
  ["Enter", ["\x1b[C", "\r"], "o|ne|two 한글|three"],
  ["Backspace", ["\x05", "\x7f"], "on|two 한글|three"],
  ["줄 앞 Backspace는 윗줄에 붙인다", ["\x1b[B", "\x7f"], "onetwo 한글|three"],
  ["Delete", ["\x1b[3~"], "ne|two 한글|three"],
  ["Ctrl+D는 줄 끝에서 아랫줄을 당긴다", ["\x05", "\x04"], "onetwo 한글|three"],
  ["Ctrl+K", ["\x0b"], "two 한글|three"],
  ["이어 자르고 Ctrl+U", ["\x0b", "\x0b", "\x15"], "one|two 한글|three"],
  ["Ctrl+U는 거듭 붙인다", ["\x0b", "\x15", "\x15"], "one|one|two 한글|three"],
])("편집: %s", (_, keys, want) => {
  expect(text(keys)).toBe(want);
});

test("Ctrl+O는 이름을 묻고, 마지막 줄바꿈을 붙여 저장한다", () => {
  const asked = press(["X", "\x0f"]).state;
  expect(asked.ask).toMatchObject({ kind: "write", text: "memo.txt" });
  const r = press(["\x7f", "\x7f", "\x7f", "m", "d", "\r"], asked);
  expect(r.save).toEqual({ name: "memo.md", text: "Xone\ntwo 한글\nthree\n", leave: false });
  expect(nanoSaved(r.state, r.save!, null)).toMatchObject({
    name: "memo.md",
    modified: false,
    message: "Wrote 3 lines",
    quit: false,
  });
  const failed = nanoSaved(r.state, r.save!, "Error writing memo.md: Permission denied");
  expect(failed).toMatchObject({ modified: true, quit: false });
  expect(failed.message).toContain("Permission denied");
  expect(press(["\x03"], asked)).toMatchObject({ state: { ask: null, message: "Cancelled" } });
});

test("Ctrl+X: 안 고쳤으면 바로, 고쳤으면 저장할지 묻는다", () => {
  expect(press(["\x18"]).state.quit).toBe(true);
  const asked = press(["X", "\x18"]).state;
  expect(asked).toMatchObject({ quit: false, ask: { kind: "exit" } });
  expect(press(["n"], asked).state.quit).toBe(true);
  expect(press(["\x03"], asked).state).toMatchObject({ quit: false, ask: null });
  const yes = press(["y", "\r"], asked);
  expect(yes.save).toMatchObject({ leave: true });
  expect(nanoSaved(yes.state, yes.save!, null).quit).toBe(true);
  // 저장에 실패하면 나가지 않는다.
  expect(nanoSaved(yes.state, yes.save!, "Error").quit).toBe(false);
});

test("Ctrl+W는 대소문자 없이 찾고, 끝에서 처음으로 돈다", () => {
  const found = press(["\x17", "T", "\r"]).state;
  expect([found.row, found.col]).toEqual([1, 0]);
  const again = press(["\x17", "\r"], found).state;
  expect([again.row, again.col]).toEqual([2, 0]);
  expect(press(["\x17", "\r"], again).state).toMatchObject({ row: 1, message: "Search Wrapped" });
  expect(press(["\x17", "z", "\r"]).state.message).toBe('"z" not found');
});

test("Ctrl+C는 위치, Ctrl+G는 도움말(Ctrl+X로 닫기)", async () => {
  expect(press(["\x0e", "\x03"]).state.message).toBe("line 2/3, col 1/9, char 4/17");
  const help = press(["\x07"]).state;
  expect((await screen(help)).rows[1]).toBe("Main nano help text");
  expect(press(["\x18"], help).state).toMatchObject({ help: null, quit: false });
});

test("제목, 안내, 아래 두 줄 단축키, 커서", async () => {
  const { rows, cursor } = await screen(open());
  expect(rows[0]).toMatch(/GNU nano 7\.2 +memo\.txt/);
  expect(rows.slice(1, 4)).toEqual(["one", "two 한글", "three"]);
  expect(rows[7]).toContain("[ Read 3 lines ]");
  expect(rows[8]).toContain("^G Help");
  expect(`${rows[8]} ${rows[9]}`).toContain("^X Exit");
  expect(cursor).toEqual([1, 0]);
  expect((await screen(press(["X"]).state)).rows[0]).toContain("Modified");
  // 좁은 창에서도 나가는 키는 보인다.
  const narrow = { cols: 30, rows: 10 };
  expect((await screen(open(), narrow)).rows.join("\n")).toContain("^X Exit");
});

test("긴 한글 줄은 옆으로 밀리고 커서가 화면 안에 있다", async () => {
  const s = { cols: 20, rows: 8 };
  const long = openNano(`${"가".repeat(30)}끝\n`, null, "");
  expect((await screen(long, s)).rows[1]).toBe(`${"가".repeat(9)}>`);
  const end = await screen(press(["\x05"], long, s).state, s);
  expect(end.rows[1]).toMatch(/^<.*끝$/);
  expect(end.cursor[1]).toBeLessThan(20);
});

test("화면보다 긴 파일은 커서를 따라 움직인다", async () => {
  const file = openNano(Array.from({ length: 30 }, (_, i) => `n${i}`).join("\n"), "f", "");
  const down = press(Array(10).fill("\x1b[B"), file).state;
  expect((await screen(down)).rows[6]).toBe("n10");
});
