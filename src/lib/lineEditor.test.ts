import { cells, emptyEditor, feed, paintPrompt, type Editor } from "./lineEditor";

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
  expect(r.output).toContain("\r\x1b[2K$ pwd");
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

test("붙여넣기는 한 줄로 합치고 제어 문자는 버린다. 방향키 외 이스케이프는 무시한다", () => {
  const r = type(["echo a\nrm b\u0000\u001b[31m"]);
  expect(r.submitted).toEqual([]);
  expect(r.editor.line).toBe("echo a rm b");
  expect(type(["\x1b[5~", "\x1bOP"]).editor.line).toBe("");
});

test("명령 길이는 UTF-8 바이트 기준 상한을 넘기지 않는다", () => {
  let e = emptyEditor;
  for (let i = 0; i < 20; i++) e = feed(e, "가", P, 10).editor;
  expect(new TextEncoder().encode(e.line).length).toBeLessThanOrEqual(10);
  expect(e.line).toBe("가가가");
  expect(feed(emptyEditor, "a".repeat(30), P, 10).editor.line).toBe("a".repeat(10));
});
