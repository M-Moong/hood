import { Terminal } from "@xterm/xterm";
import { openPager, pagerKey, pagerView, type Pager } from "./pager";

const size = { cols: 40, rows: 6 };
// 100줄. 한 화면에 내용 5줄.
const text = Array.from({ length: 100 }, (_, i) => `line ${i + 1}`).join("\n") + "\n";
const open = () => openPager(text, "auth.log");
const press = (keys: string[], p: Pager = open(), s = size) =>
  keys.reduce((state, k) => pagerKey(state, k, s), p);

/** 실제 xterm에 그려 보이는 줄. */
async function screen(p: Pager, s = size) {
  const term = new Terminal({ ...s, allowProposedApi: true });
  await new Promise<void>((done) => term.write(pagerView(p, s), done));
  const rows = Array.from({ length: s.rows }, (_, i) =>
    term.buffer.active.getLine(i)!.translateToString(true).trimEnd(),
  );
  term.dispose();
  return rows;
}

test.each([
  ["Space", [" "], 5],
  ["f", ["f"], 5],
  ["PageDown", ["\x1b[6~"], 5],
  ["Space 다음 b", [" ", " ", "b"], 5],
  ["PageUp", [" ", "\x1b[5~"], 0],
  ["j", ["j", "j"], 2],
  ["아래 화살표", ["\x1b[B"], 1],
  ["Enter", ["\r"], 1],
  ["k", ["j", "j", "k"], 1],
  ["위 화살표", ["j", "\x1b[A"], 0],
  ["d", ["d"], 2],
  ["u", ["d", "d", "u"], 2],
  ["G", ["G"], 95],
  ["g", ["G", "g"], 0],
  ["끝에서 더 내려가지 않는다", ["G", " ", "j"], 95],
  ["처음에서 더 올라가지 않는다", ["b", "k"], 0],
])("%s", (_, keys, line) => {
  expect(press(keys).line).toBe(line);
});

test("q와 Q로 나간다", () => {
  expect(press(["q"]).quit).toBe(true);
  expect(press(["Q"]).quit).toBe(true);
});

test("첫 화면은 파일 이름, 움직이면 `:`, 끝은 (END). 나가는 방법이 늘 보인다", async () => {
  expect((await screen(open()))[5]).toMatch(/^auth\.log +q 나가기/);
  expect((await screen(press([" "])))[5]).toMatch(/^: +q 나가기/);
  expect((await screen(press(["G"])))[5]).toMatch(/^\(END\) +q 나가기/);
  expect(await screen(openPager("a\n", null))).toEqual([
    "a",
    "~",
    "~",
    "~",
    "~",
    expect.stringMatching(/^\(END\)/),
  ]);
});

test("/와 ?로 찾고 n·N으로 오간다", () => {
  const found = press(["/", "9", "\r"]);
  expect(found.line).toBe(8);
  expect(press(["n"], found).line).toBe(18);
  expect(press(["n", "N"], found).line).toBe(8);
  const back = press(["G", "?", "9", "\r"]);
  expect(back.line).toBe(94);
  expect(press(["n"], back).line).toBe(93);
  expect(press(["N"], back).line).toBe(95);
  expect(press(["/", "1", "x", "\x7f", "\r"]).line).toBe(0);
  expect(press(["/", "z", "z", "\r"]).message).toContain("Pattern not found");
  expect(press(["n"]).message).toContain("No previous regular expression");
  // 정규식이 아니면 글자 그대로 찾는다.
  expect(press(["/", "[", "\r"], openPager("a\n[b\n", null)).line).toBe(1);
});

test("찾은 글자는 반전해서 보인다", () => {
  expect(pagerView(press(["/", "n", "e", "\r"]), size)).toContain("li\x1b[7mne\x1b[27m 1");
});

test("h는 도움말, 도움말에서 q는 본문으로", async () => {
  const help = press(["h"]);
  expect((await screen(help))[0]).toContain("SUMMARY OF LESS");
  expect(press(["q"], help)).toMatchObject({ help: null, quit: false });
});

test("-N은 줄 번호, -S는 긴 줄 자르기를 켜고 끈다", async () => {
  expect((await screen(press(["-", "N"])))[0]).toBe("      1 line 1");
  const long = openPager(`${"a".repeat(50)}\nb\n`, null);
  expect((await screen(long)).slice(0, 3)).toEqual(["a".repeat(40), "a".repeat(10), "b"]);
  const chopped = press(["-", "S", "\r"], long);
  expect((await screen(chopped)).slice(0, 2)).toEqual(["a".repeat(40), "b"]);
  expect((await screen(press(["\x1b[C"], chopped)))[0]).toBe("a".repeat(30));
});

test("접힌 긴 줄은 한 조각씩 움직이고, 창 너비가 바뀌어도 한글이 잘리지 않는다", async () => {
  const p = openPager(`${"가".repeat(30)}\n끝\n`, null);
  const narrow = { cols: 11, rows: 4 };
  expect((await screen(press(["j"], p, narrow), narrow)).slice(0, 3)).toEqual([
    "가가가가가",
    "가가가가가",
    "가가가가가",
  ]);
  expect((await screen(press(["G"], p, narrow), narrow))[2]).toBe("끝");
});
