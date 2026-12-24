// nano의 화면 상태와 키 처리. 터미널 표시와 분리해, 키 문자열만 넣으면 어디서든(버튼도) 조작된다.
// 키와 문구는 Ubuntu 24.04의 GNU nano 7.2 기본값. 저장은 `save`를 돌려주고 결과를 `nanoSaved`로 받는다.
import { cells } from "./lineEditor";
import { frame, INV, OFF, pad, printable, slice, wrap, type Size } from "./screenText";

export interface Nano {
  /** 저장할 파일 이름. 새 버퍼면 빈 글 */
  name: string;
  lines: string[];
  row: number;
  /** 줄 안의 글자(UTF-16) 위치 */
  col: number;
  top: number;
  modified: boolean;
  /** 가운데 `[ ... ]` 안내. 다음 키에 사라진다 */
  message: string;
  /** 아래에서 묻는 중. `leave`는 저장한 뒤 나간다 */
  ask:
    | { kind: "write"; text: string; leave: boolean }
    | { kind: "search"; text: string }
    | { kind: "exit" }
    | null;
  /** `^K`로 자른 줄. 이어 자르면 쌓인다 */
  cut: string[];
  cutting: boolean;
  search: string;
  /** 도움말에서 맨 윗줄. 닫혀 있으면 null */
  help: number | null;
  quit: boolean;
}

export interface NanoResult {
  state: Nano;
  save?: { name: string; text: string; leave: boolean };
}

export function openNano(text: string, name: string | null, message: string): Nano {
  const lines = text.split("\n");
  if (lines.length > 1 && lines[lines.length - 1] === "") lines.pop();
  return {
    name: name ?? "",
    lines,
    row: 0,
    col: 0,
    top: 0,
    modified: false,
    message,
    ask: null,
    cut: [],
    cutting: false,
    search: "",
    help: null,
    quit: false,
  };
}

/** nano처럼 마지막에 줄바꿈을 붙여 저장한다. */
const content = (lines: string[]) => {
  const text = lines.join("\n");
  return text && !text.endsWith("\n") ? `${text}\n` : text;
};

const prev = (line: string, col: number) =>
  col - (Array.from(line.slice(0, col)).pop()?.length ?? 0);
const next = (line: string, col: number) =>
  col + (Array.from(line.slice(col, col + 2))[0]?.length ?? 0);

/** 글 영역 높이: 제목, 안내, 단축키 두 줄을 뺀다. */
const height = ({ rows }: Size) => Math.max(1, rows - 4);

/** 커서가 보이게 맨 윗줄을 옮긴다. */
function follow(s: Nano, size: Size): Nano {
  const top = Math.min(Math.max(s.top, s.row - height(size) + 1), s.row);
  return top === s.top ? s : { ...s, top };
}

function find(s: Nano, needle: string): Nano {
  const n = s.lines.length;
  // 커서 다음부터 한 바퀴. 마지막(i === n)은 커서 줄의 앞부분이다.
  for (let i = 0; i <= n; i++) {
    const row = (s.row + i) % n;
    const from = i === 0 ? next(s.lines[row]!, s.col) : 0;
    if (i === 0 && s.col >= s.lines[row]!.length) continue;
    const col = s.lines[row]!.toLowerCase().indexOf(needle.toLowerCase(), from);
    if (col < 0) continue;
    const wrapped = row < s.row || (row === s.row && col <= s.col);
    return { ...s, row, col, search: needle, message: wrapped ? "Search Wrapped" : "" };
  }
  return { ...s, search: needle, message: `"${needle}" not found` };
}

function answer(s: Nano, key: string): NanoResult {
  const ask = s.ask!;
  const cancel = { state: { ...s, ask: null, message: "Cancelled" } };
  if (key === "\x03") return cancel;
  if (ask.kind === "exit") {
    if (key === "y" || key === "Y")
      return { state: { ...s, ask: { kind: "write", text: s.name, leave: true } } };
    if (key === "n" || key === "N") return { state: { ...s, ask: null, quit: true } };
    return { state: s };
  }
  if (key === "\r") {
    if (ask.kind === "search") {
      const needle = ask.text || s.search;
      return needle ? { state: find({ ...s, ask: null }, needle) } : cancel;
    }
    if (!ask.text) return cancel;
    return {
      state: { ...s, ask: null },
      save: { name: ask.text, text: content(s.lines), leave: ask.leave },
    };
  }
  if (key === "\x7f" || key === "\b")
    return { state: { ...s, ask: { ...ask, text: Array.from(ask.text).slice(0, -1).join("") } } };
  if (key.charCodeAt(0) < 32) return { state: s };
  return { state: { ...s, ask: { ...ask, text: ask.text + key } } };
}

export function nanoKey(s: Nano, key: string, size: Size): NanoResult {
  if (s.help !== null) {
    const end = Math.max(0, helpRows(size.cols).length - height(size));
    const move = (by: number) => ({
      state: { ...s, help: Math.min(end, Math.max(0, s.help! + by)) },
    });
    if (key === "\x18" || key === "q") return { state: { ...s, help: null } };
    if (key === "\x1b[B" || key === "\x0e") return move(1);
    if (key === "\x1b[A" || key === "\x10") return move(-1);
    if (key === "\x16" || key === "\x1b[6~" || key === " ") return move(height(size));
    if (key === "\x19" || key === "\x1b[5~") return move(-height(size));
    return { state: s };
  }
  if (s.ask) {
    const r = answer(s, key);
    return { ...r, state: follow(r.state, size) };
  }

  const clean: Nano = { ...s, message: "", cutting: false };
  const { lines, row, col } = clean;
  const line = lines[row]!;
  const at = (r: number, c: number) => {
    const y = Math.min(lines.length - 1, Math.max(0, r));
    let x = Math.min(c, lines[y]!.length);
    // 대리 쌍 가운데에 서지 않는다.
    if (x > 0 && (lines[y]!.codePointAt(x - 1) ?? 0) > 0xffff) x--;
    return { state: follow({ ...clean, row: y, col: x }, size) };
  };
  const edit = (r: number, gone: number, add: string[], y: number, x: number) => {
    const out = [...lines];
    out.splice(r, gone, ...add);
    return { state: follow({ ...clean, lines: out, row: y, col: x, modified: true }, size) };
  };

  switch (key) {
    case "\x1b[A":
    case "\x1bOA":
    case "\x10":
      return at(row - 1, col);
    case "\x1b[B":
    case "\x1bOB":
    case "\x0e":
      return at(row + 1, col);
    case "\x1b[D":
    case "\x1bOD":
    case "\x02":
      return col > 0 ? at(row, prev(line, col)) : at(row - 1, row ? Infinity : 0);
    case "\x1b[C":
    case "\x1bOC":
    case "\x06":
      return col < line.length
        ? at(row, next(line, col))
        : row + 1 < lines.length
          ? at(row + 1, 0)
          : at(row, col);
    case "\x1b[H":
    case "\x1bOH":
    case "\x01":
      return at(row, 0);
    case "\x1b[F":
    case "\x1bOF":
    case "\x05":
      return at(row, line.length);
    case "\x1b[5~":
    case "\x19":
      return at(row - height(size), col);
    case "\x1b[6~":
    case "\x16":
      return at(row + height(size), col);
    case "\x7f":
    case "\b":
      if (col > 0) {
        const p = prev(line, col);
        return edit(row, 1, [line.slice(0, p) + line.slice(col)], row, p);
      }
      if (!row) return { state: clean };
      return edit(row - 1, 2, [lines[row - 1]! + line], row - 1, lines[row - 1]!.length);
    case "\x04":
    case "\x1b[3~":
      if (col < line.length)
        return edit(row, 1, [line.slice(0, col) + line.slice(next(line, col))], row, col);
      if (row + 1 >= lines.length) return { state: clean };
      return edit(row, 2, [line + lines[row + 1]!], row, col);
    case "\r":
      return edit(row, 1, [line.slice(0, col), line.slice(col)], row + 1, 0);
    case "\x0b": {
      // 마지막 빈 줄은 자를 것이 없다.
      if (lines.length === 1 && !line) return { state: clean };
      const cut = s.cutting ? [...s.cut, line] : [line];
      const rest = [...lines.slice(0, row), ...lines.slice(row + 1)];
      const left = rest.length ? rest : [""];
      const y = Math.min(row, left.length - 1);
      return {
        state: follow(
          { ...clean, lines: left, row: y, col: 0, modified: true, cut, cutting: true },
          size,
        ),
      };
    }
    case "\x15": {
      if (!s.cut.length) return { state: { ...clean, message: "Cutbuffer is empty" } };
      const add = [line.slice(0, col) + s.cut[0], ...s.cut.slice(1), line.slice(col)];
      return edit(row, 1, add, row + s.cut.length, 0);
    }
    case "\x0f":
      return { state: { ...clean, ask: { kind: "write", text: s.name, leave: false } } };
    case "\x18":
      return { state: { ...clean, ...(s.modified ? { ask: { kind: "exit" } } : { quit: true }) } };
    case "\x17":
      return { state: { ...clean, ask: { kind: "search", text: "" } } };
    case "\x07":
      return { state: { ...clean, help: 0 } };
    case "\x03": {
      const chars = Array.from(content(lines)).length;
      const before = Array.from(
        lines.slice(0, row).join("\n") + (row ? "\n" : "") + line.slice(0, col),
      );
      const column = cells(printable(line.slice(0, col))) + 1;
      return {
        state: {
          ...clean,
          message: `line ${row + 1}/${lines.length}, col ${column}/${cells(printable(line)) + 1}, char ${before.length}/${chars}`,
        },
      };
    }
  }
  if (key !== "\t" && key.charCodeAt(0) < 32) return { state: clean };
  return edit(row, 1, [line.slice(0, col) + key + line.slice(col)], row, col + key.length);
}

export function nanoSaved(
  s: Nano,
  save: NonNullable<NanoResult["save"]>,
  error: string | null,
): Nano {
  if (error) return { ...s, message: error };
  const n = save.text.split("\n").length - 1;
  return {
    ...s,
    name: save.name,
    modified: false,
    message: `Wrote ${n} line${n === 1 ? "" : "s"}`,
    quit: save.leave,
  };
}

const HELP = [
  "Main nano help text",
  "",
  "The nano editor is designed to emulate the functionality and ease-of-use of the UW Pico text editor. The top line shows the version and the file name. The bottom two lines show the most commonly used shortcuts, where ^ means Ctrl.",
  "",
  "^G    Display this help text",
  "^X    Close the current buffer / Exit from nano",
  "^O    Write the current buffer (or the marked region) to disk",
  "^W    Search forward for a string or a regular expression",
  "^K    Cut current line (or marked region) and store it in cutbuffer",
  "^U    Paste the contents of cutbuffer at current cursor position",
  "^C    Display the position of the cursor",
  "^A    Go to beginning of current line",
  "^E    Go to end of current line",
  "^Y    Go one screenful up",
  "^V    Go one screenful down",
];
const helpRows = (cols: number) => HELP.flatMap((l) => wrap(l, cols));

const shortcuts = (pairs: [string, string][], cols: number) => {
  const per = Math.ceil(pairs.length / 2);
  const width = Math.floor(cols / per);
  return [pairs.filter((_, i) => i % 2 === 0), pairs.filter((_, i) => i % 2 === 1)].map((row) =>
    row
      .map(([k, label]) => pad(`${INV}${k}${OFF} ${label}`, width + INV.length + OFF.length))
      .join(""),
  );
};

/** 터미널에 쓸 화면 전체. */
export function nanoView(s: Nano, size: Size): string {
  const { cols } = size;
  const h = height(size);
  const bar = (left: string, mid: string, right: string) => {
    const start = Math.max(cells(left) + 2, Math.floor((cols - cells(mid)) / 2));
    const room = cols - cells(right) - 2;
    return `${INV}${pad(pad(left, start) + slice(mid, 0, room - start), room)}${pad(right, cols - room)}`;
  };
  const center = (text: string) =>
    text
      ? `${" ".repeat(Math.max(0, Math.floor((cols - cells(text) - 4) / 2)))}${INV}[ ${slice(text, 0, cols - 4)} ]`
      : "";

  if (s.help !== null) {
    const rows = helpRows(cols).slice(s.help, s.help + h);
    while (rows.length < h) rows.push("");
    const keys: [string, string][] = [
      ["^X", "Close"],
      ["^V", "Next Page"],
      ["^Y", "Prev Page"],
    ];
    return frame(
      [bar("  GNU nano 7.2", "Help", ""), ...rows, "", ...shortcuts(keys, cols)],
      [1, 0],
    );
  }

  const top = follow(s, size).top;
  let cursor: [number, number] = [1, 0];
  const body = Array.from({ length: h }, (_, i) => {
    const line = s.lines[top + i];
    if (line === undefined) return "";
    const text = printable(line);
    // 긴 줄은 커서가 있는 줄만 옆으로 밀고, 잘린 쪽에 `<`, `>`를 둔다.
    const x = top + i === s.row ? cells(printable(line.slice(0, s.col))) : 0;
    const from = x < cols - 1 ? 0 : x - Math.floor(cols / 2);
    if (top + i === s.row) cursor = [i + 1, x - from];
    const left = from ? "<" : "";
    const more = cells(text) > from + cols;
    return (
      left +
      slice(text, from + left.length, cols - left.length - (more ? 1 : 0)) +
      (more ? ">" : "")
    );
  });

  let status = center(s.message);
  let keys: [string, string][] = [
    ["^G", "Help"],
    ["^X", "Exit"],
    ["^O", "Write Out"],
    ["^K", "Cut"],
    ["^W", "Where Is"],
    ["^U", "Paste"],
    ["^C", "Location"],
  ];
  if (s.ask) {
    const prompt =
      s.ask.kind === "exit"
        ? "Save modified buffer? "
        : s.ask.kind === "write"
          ? `File Name to Write: ${s.ask.text}`
          : `Search${s.search ? ` [${s.search}]` : ""}: ${s.ask.text}`;
    status = `${INV}${pad(prompt, cols)}`;
    cursor = [size.rows - 3, Math.min(cells(prompt), cols - 1)];
    keys =
      s.ask.kind === "exit"
        ? [
            [" Y", "Yes"],
            [" N", "No"],
            ["^C", "Cancel"],
          ]
        : [["^C", "Cancel"]];
  }
  const title = bar("  GNU nano 7.2", s.name || "New Buffer", s.modified ? "Modified" : "");
  return frame([title, ...body, status, ...shortcuts(keys, cols)], cursor);
}
