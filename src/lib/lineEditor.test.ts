import { Terminal } from "@xterm/xterm";
import {
  cells,
  emptyEditor,
  erase,
  feed,
  remember,
  paintPrompt,
  repaint,
  type Editor,
} from "./lineEditor";

test("프롬프트는 모양을 알 때만 색을 입힌다", () => {
  const painted = paintPrompt("rookie@hoodlab:~$ ");
  expect(painted).toContain("\x1b[1;32mrookie@hoodlab");
  expect(painted).toMatch(/\$ $/);
  expect(paintPrompt("> ")).toBe("> ");
});

const P = "$ ";

/** 키 입력을 차례로 넣고 최종 상태와 제출된 줄들을 돌려준다. */
function type(keys: string[], start: Editor = emptyEditor) {
  let editor = start;
  const submitted: string[] = [];
  const actions: string[] = [];
  let output = "";
  for (const k of keys) {
    const r = feed(editor, k, P);
    editor = r.editor;
    output += r.output;
    if (r.action === "submit") submitted.push(r.line);
    if (r.action !== "none") actions.push(r.action);
  }
  return { editor, submitted, actions, output };
}

test("글자를 입력하면 그대로 화면에 쓰고, Enter로 제출하면 줄을 비운다", () => {
  const r = type(["l", "s", " ", "-", "l", "\r"]);
  expect(r.submitted).toEqual(["ls -l"]);
  expect(r.editor.line).toBe("");
  expect(r.output).toBe("ls -l\r\n");
});

test("Backspace는 한글처럼 두 칸 차지하는 글자도 한 글자씩 지운다", () => {
  const r = type(["a", "한", "\x7f"]);
  expect(r.editor.line).toBe("a");
  expect(r.output).toBe("a한\x1b[2D\x1b[2P");
  expect(cells("a한")).toBe(3);
  expect(type(["\x7f"]).output).toBe("");
});

test("화살표로 줄 중간을 고친다", () => {
  const r = type(["a", "c", "\x1b[D", "b"]);
  expect(r.editor.line).toBe("abc");
  expect(r.editor.cursor).toBe(2);
  expect(r.output).toBe("ac\x1b[1D\x1b[1@b");
  const home = type(["b", "c", "\x01", "a", "\x05", "d"]);
  expect(home.editor.line).toBe("abcd");
  const del = type(["a", "b", "\x01", "\x1b[3~"]);
  expect(del.editor.line).toBe("b");
  expect(type(["a", "b", "\x15"]).editor.line).toBe("");
});

test("위·아래 화살표로 지난 명령을 불러오고, 쓰던 줄은 돌아오면 복원한다", () => {
  const first = type(["l", "s", "\r", "p", "w", "d", "\r", "  ", "\r"]);
  expect(first.editor.past).toEqual(["ls", "pwd"]);
  let r = type(["e", "\x1b[A"], first.editor);
  expect(r.editor.line).toBe("pwd");
  expect(r.output).toContain("\r\x1b[J$ pwd");
  r = type(["\x1b[A"], r.editor);
  expect(r.editor.line).toBe("ls");
  r = type(["\x1b[A"], r.editor);
  expect(r.editor.line).toBe("ls");
  r = type(["\x1b[B", "\x1b[B"], r.editor);
  expect(r.editor.line).toBe("e");
  // 같은 명령을 연달아 입력하면 기록에는 한 번만 남는다.
  const again = type(["p", "w", "d", "\r"], first.editor);
  expect(again.editor.past).toEqual(["ls", "pwd"]);
});

test("Ctrl+C는 줄을 버리고, Ctrl+L은 화면 지우기를 요청한다", () => {
  const r = type(["a", "b", "\x03"]);
  expect(r.editor.line).toBe("");
  expect(r.actions).toEqual(["interrupt"]);
  expect(r.output).toContain("^C");
  expect(type(["a", "\x0c"]).actions).toEqual(["clear"]);
});

test("붙여넣은 글의 탭은 공백이 되고 제어 문자는 버린다. 방향키 외 이스케이프는 무시한다", () => {
  const r = type(["\x1b[200~echo\ta\u0000\u001b[31m\x1b[201~"]);
  expect(r.editor.line).toBe("echo a");
  expect(type(["\x1b[5~", "\x1bOP"]).editor.line).toBe("");
});

test("명령 길이는 UTF-8 바이트 기준 상한을 넘기지 않는다", () => {
  let e = emptyEditor;
  for (let i = 0; i < 20; i++) e = feed(e, "가", P, 80, 10).editor;
  expect(new TextEncoder().encode(e.line).length).toBeLessThanOrEqual(10);
  expect(e.line).toBe("가가가");
  expect(feed(emptyEditor, "a".repeat(30), P, 80, 10).editor.line).toBe("a".repeat(10));
});

const E = "\x1b";
const line = (keys: string[], start?: Editor) => {
  const { line, cursor } = type(keys, start).editor;
  return `${line.slice(0, cursor)}|${line.slice(cursor)}`;
};
const text = "cat /var/log 한글.txt";

test.each([
  ["Ctrl+W는 공백까지 지운다", ["\x17"], "cat /var/log |"],
  ["Ctrl+W 두 번", ["\x17", "\x17"], "cat |"],
  ["Alt+Backspace는 기호에서 멈춘다", [`${E}\x7f`], "cat /var/log 한글.|"],
  ["Alt+B", [`${E}b`, `${E}b`], "cat /var/log |한글.txt"],
  ["Option+왼쪽", [`${E}[1;3D`], "cat /var/log 한글.|txt"],
  ["Ctrl+왼쪽", [`${E}[1;5D`, `${E}[1;5D`, `${E}[1;5D`], "cat /var/|log 한글.txt"],
  ["Alt+F", ["\x01", `${E}f`, `${E}f`], "cat /var|/log 한글.txt"],
  ["Option+오른쪽", ["\x01", `${E}[1;3C`], "cat| /var/log 한글.txt"],
  ["Alt+D", ["\x01", `${E}d`], "| /var/log 한글.txt"],
  ["Ctrl+K", ["\x01", `${E}f`, "\x0b"], "cat|"],
  ["Ctrl+U 뒤 Ctrl+Y", ["\x15", "\x19"], "cat /var/log 한글.txt|"],
  ["이어 자른 글은 합쳐 붙인다", ["\x17", "\x17", "\x19"], "cat /var/log 한글.txt|"],
  ["Ctrl+K로 자른 글도", ["\x01", "\x0b", "\x19"], "cat /var/log 한글.txt|"],
  ["Ctrl+D는 커서의 글자를 지운다", ["\x01", "\x04"], "|at /var/log 한글.txt"],
  ["Ctrl+D는 줄 끝에서 아무것도 안 한다", ["\x04"], "cat /var/log 한글.txt|"],
])("%s", (_, keys, want) => {
  expect(line([text, ...keys])).toBe(want);
});

test("빈 줄의 Ctrl+D는 아무것도 하지 않는다", () => {
  expect(type(["\x04"])).toMatchObject({ output: "", actions: [], submitted: [] });
});

const history = type(["ls -l", "\r", "cat 메모.txt", "\r", "ls /tmp", "\r"]).editor;

test("Ctrl+P/N은 위·아래 화살표와 같다", () => {
  expect(line(["\x10", "\x10"], history)).toBe("cat 메모.txt|");
  expect(line(["x", "\x10", "\x0e"], history)).toBe("x|");
});

test("Ctrl+R은 기록을 거슬러 찾고, 다시 누르면 더 옛 줄로 간다", () => {
  expect(line(["\x12", "l", "s"], history)).toBe("|ls /tmp");
  expect(line(["\x12", "l", "s", "\x12"], history)).toBe("|ls -l");
  expect(line(["\x12", "메"], history)).toBe("cat |메모.txt");
  expect(line(["\x12", "메", "\x7f"], history)).toBe("|");
  expect(type(["\x12", "z"], history).output).toContain("(failed reverse-i-search)`z': ");
  expect(line(["a", "\x12", "l", "\x07"], history)).toBe("a|");
  expect(type(["\x12", "메", "\r"], history).submitted).toEqual(["cat 메모.txt"]);
  // 다른 키는 찾은 줄을 받아들인 뒤 적용되고, 아래 화살표는 그 자리에서 이어진다.
  expect(line(["\x12", "메", "\x05"], history)).toBe("cat 메모.txt|");
  expect(line(["\x12", "메", "\x1b[B"], history)).toBe("ls /tmp|");
  expect(type(["\x12", "l", "\x03"], history).editor.search).toBeUndefined();
});

// 실제 xterm에 출력을 써서 줄바꿈된 긴 줄의 화면과 커서를 확인한다.
async function screen(keys: string[], cols = 10, start: Editor = emptyEditor) {
  const term = new Terminal({ cols, rows: 12, allowProposedApi: true });
  let editor = start;
  let out = repaint(editor, P, cols);
  for (const k of keys) {
    const r = feed(editor, k, P, cols);
    editor = r.editor;
    out += r.output;
  }
  await new Promise<void>((done) => term.write(out, done));
  const b = term.buffer.active;
  const rows = Array.from({ length: 12 }, (_, i) =>
    b.getLine(i)!.translateToString(true).trimEnd(),
  );
  while (rows.length && !rows[rows.length - 1]) rows.pop();
  const cursor = [b.cursorY, b.cursorX];
  term.dispose();
  return { rows, cursor, editor };
}

test.each([
  ["줄을 넘겨 입력", ["abcdefghij", "klm"], ["$ abcdefgh", "ijklm"], [1, 5]],
  ["마지막 칸까지 채움", ["abcdefgh"], ["$ abcdefgh"], [1, 0]],
  ["맨 앞으로", ["abcdefghijklm", "\x01"], ["$ abcdefgh", "ijklm"], [0, 2]],
  ["윗줄에서 끼워 넣기", ["abcdefghijklm", "\x01", "Z"], ["$ Zabcdefg", "hijklm"], [0, 3]],
  ["윗줄에서 지우기", ["abcdefghi", "\x01", "\x04"], ["$ bcdefghi"], [0, 2]],
  ["줄 경계를 넘어 Backspace", ["abcdefghi", "\x7f", "\x7f"], ["$ abcdefg"], [0, 9]],
  ["줄 경계를 넘는 Ctrl+W", ["ab cdefghijk", "\x17"], ["$ ab"], [0, 5]],
  ["전각 글자는 통째로 넘어간다", ["abcdefg한글"], ["$ abcdefg", "한글"], [1, 4]],
  ["전각 글자 앞 커서", ["abcdefg한", "\x02"], ["$ abcdefg", "한"], [1, 0]],
  ["한글 줄 지우기", ["가나다라마", "\x7f", "\x7f"], ["$ 가나다"], [0, 8]],
  ["긴 줄 중간에서 Enter", ["abcdefghijk", "\x01", "\r"], ["$ abcdefgh", "ijk"], [2, 0]],
  ["긴 줄 검색 후 취소", ["x", "\x12", "q", "\x07"], ["$ x"], [0, 3]],
])("줄바꿈: %s", async (_, keys, rows, cursor) => {
  expect(await screen(keys as string[])).toMatchObject({ rows, cursor });
});

test("긴 기록을 불러왔다가 돌아오면 윗줄이 남지 않는다", async () => {
  const past = { ...emptyEditor, past: ["abcdefghijklmnopqrstu"], at: 1 };
  expect((await screen(["\x10"], 10, past)).rows).toEqual(["$ abcdefgh", "ijklmnopqr", "stu"]);
  expect(await screen(["\x10", "\x0e"], 10, past)).toMatchObject({ rows: ["$"], cursor: [0, 2] });
});

test.each([6, 20])(
  "창 너비를 %i칸으로 바꿔도 지우고 다시 그리면 줄이 겹치지 않는다",
  async (next) => {
    const term = new Terminal({ cols: 10, rows: 12 });
    const write = (s: string) => new Promise<void>((done) => term.write(s, done));
    const { editor } = type(["abcdefghijklm", "\x02", "\x02"]);
    await write(repaint(editor, P, 10));
    await write(erase(editor, P, 10));
    term.resize(next, 12);
    await write(repaint(editor, P, next));
    const b = term.buffer.active;
    const rows = Array.from({ length: 12 }, (_, i) => b.getLine(i)!.translateToString(true));
    expect(rows.join("")).toBe("$ abcdefghijklm");
    expect(b.cursorY * next + b.cursorX).toBe("$ abcdefghijk".length);
    term.dispose();
  },
);

const paste = (text: string) => `\x1b[200~${text}\x1b[201~`;

test("붙여넣은 여러 줄은 실행하지 않고 버퍼에 그대로 둔다. Enter에 한 번에 넘긴다", () => {
  const r = type([paste("for x in a\r\ndo\r\techo $x\rdone\r")]);
  expect(r.submitted).toEqual([]);
  expect(r.editor.line).toBe("for x in a\ndo\n echo $x\ndone\n");
  const entered = type(["\r"], r.editor);
  expect(entered.submitted).toEqual(["for x in a\ndo\n echo $x\ndone\n"]);
  // 여러 줄은 실행하는 쪽이 명령마다 기록한다.
  expect(entered.editor.past).toEqual([]);
  // 줄바꿈 하나만 붙여넣어도 실행하지 않는다.
  expect(type(["l", "s", paste("\r")]).submitted).toEqual([]);
  expect(type([paste("a\rb"), "\x03"]).editor.line).toBe("");
});

test.each([
  ["Ctrl+A는 버퍼 맨 앞", ["\x01"], "|echo one\necho two"],
  ["Ctrl+E는 버퍼 맨 끝", ["\x01", "\x05"], "echo one\necho two|"],
  ["Ctrl+U는 버퍼 앞까지", ["\x15"], "|"],
  ["Ctrl+K는 버퍼 끝까지", ["\x01", "\x06", "\x0b"], "e|"],
  ["Ctrl+W는 줄바꿈을 낱말에 넣는다", ["\x17", "\x17"], "echo |"],
  [
    "Backspace로 줄을 합친다",
    ["\x1b[D", "\x1b[D", "\x1b[D", "\x1b[D", "\x1b[D", "\x1b[D", "\x1b[D", "\x1b[D", "\x7f"],
    "echo one|echo two",
  ],
])("여러 줄: %s", (_, keys, want) => {
  expect(line([paste("echo one\recho two"), ...keys])).toBe(want);
});

test("길이 상한은 줄마다 센다", () => {
  const e = feed(emptyEditor, paste(`${"a".repeat(12)}\r${"b".repeat(12)}`), P, 80, 10).editor;
  expect(e.line).toBe(`${"a".repeat(10)}\n${"b".repeat(10)}`);
});

test.each([
  ["붙여넣은 직후", [paste("ab\rcd\r")], ["$ ab", "cd"], [2, 0]],
  ["꽉 찬 줄 뒤의 줄바꿈", [paste("abcdefgh\rx")], ["$ abcdefgh", "", "x"], [2, 1]],
  ["꽉 찬 줄 끝에 줄바꿈 더하기", ["abcdefgh", paste("\r"), "z"], ["$ abcdefgh", "", "z"], [2, 1]],
  ["윗줄 고치기", [paste("ab\rcd"), "\x01", "Z"], ["$ Zab", "cd"], [0, 3]],
  [
    "윗줄 끝에서 Delete로 합치기",
    [paste("ab\rcd"), "\x01", "\x06", "\x06", "\x04"],
    ["$ abcd"],
    [0, 4],
  ],
  [
    "긴 줄과 한글",
    [paste("abcdefghij\r가나다라마바")],
    ["$ abcdefgh", "ij", "가나다라마", "바"],
    [3, 2],
  ],
  ["왼쪽으로 줄을 넘어", [paste("ab\rcd"), "\x1b[D", "\x1b[D", "\x1b[D"], ["$ ab", "cd"], [0, 4]],
  ["버리기", [paste("ab\rcd"), "\x01", "\x03"], ["$ ab", "cd^C"], [2, 0]],
  ["실행: 끝 줄바꿈이면 빈 줄이 더 생기지 않는다", [paste("ab\r"), "\r"], ["$ ab"], [1, 0]],
])("줄바꿈: 여러 줄 %s", async (_, keys, rows, cursor) => {
  expect(await screen(keys)).toMatchObject({ rows, cursor });
});

test("기록을 불러왔다 돌아오면 여러 줄이 그대로이고, 윗줄이 남지 않는다", async () => {
  const past = { ...emptyEditor, past: ["ls"], at: 1 };
  const draft = paste("ab\rcd");
  expect(await screen([draft, "\x10"], 10, past)).toMatchObject({ rows: ["$ ls"], cursor: [0, 4] });
  expect(await screen([draft, "\x10", "\x0e"], 10, past)).toMatchObject({
    rows: ["$ ab", "cd"],
    cursor: [1, 2],
  });
});

test("이어 친 줄은 기록에서 한 명령이 된다", () => {
  let past: string[] = [];
  for (const [text, continued] of [
    ["for x in a", false],
    ["do echo $x", true],
    ["done", true],
    ["  ", false],
    ["ls", false],
    ["ls", false],
  ] as const)
    past = remember(past, text, continued);
  expect(past).toEqual(["for x in a\ndo echo $x\ndone", "ls"]);
});
