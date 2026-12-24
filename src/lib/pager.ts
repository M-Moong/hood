// less의 화면 상태와 키 처리. 터미널 표시와 분리해, 키 문자열만 넣으면 어디서든(버튼도) 조작된다.
// 키와 문구는 Ubuntu 24.04의 less 590 기본값.
import { cells } from "./lineEditor";
import { frame, INV, OFF, printable, slice, wrap, type Size } from "./screenText";

export interface Pager {
  lines: string[];
  name: string | null;
  numbers: boolean;
  chop: boolean;
  /** 맨 윗줄: 원래 줄 번호와 그 줄이 접힌 몇 번째 조각인지 */
  line: number;
  sub: number;
  /** `-S`에서 왼쪽으로 밀린 칸 */
  left: number;
  /** 아래 줄에서 입력 중: 검색(`/`, `?`)이나 옵션(`-`) */
  typing: { kind: "/" | "?" | "-"; text: string } | null;
  search: { pattern: string; back: boolean } | null;
  /** 아래 줄에 한 번 보여 주는 안내 */
  message: string | null;
  /** 파일 이름은 첫 화면에만 보인다 */
  moved: boolean;
  help: Pager | null;
  quit: boolean;
}

export function openPager(text: string, name: string | null, numbers = false, chop = false): Pager {
  const lines = text.split("\n");
  if (lines.length > 1 && lines[lines.length - 1] === "") lines.pop();
  return {
    lines: text ? lines.map(printable) : [],
    name,
    numbers,
    chop,
    line: 0,
    sub: 0,
    left: 0,
    typing: null,
    search: null,
    message: null,
    moved: false,
    help: null,
    quit: false,
  };
}

const HELP = `                   SUMMARY OF LESS COMMANDS

  h  H                 Display this help.
  q  :q  Q  ZZ         Exit.

                           MOVING

  e  j  CR          *  Forward  one line.
  y  k              *  Backward one line.
  f  SPACE          *  Forward  one window.
  b                 *  Backward one window.
  d                 *  Forward  one half-window.
  u                 *  Backward one half-window.
  RightArrow        *  Right one half screen width.
  LeftArrow         *  Left  one half screen width.

                          SEARCHING

  /pattern          *  Search forward for matching line.
  ?pattern          *  Search backward for matching line.
  n                 *  Repeat previous search.
  N                 *  Repeat previous search in reverse direction.

                           JUMPING

  g  <              *  Go to first line in file.
  G  >              *  Go to last line in file.

                           OPTIONS

  -N                   Show line numbers.
  -S                   Chop long lines.
`;

const gutter = (p: Pager) => (p.numbers ? 8 : 0);

/** 줄 하나가 화면에서 차지하는 조각들. */
const parts = (p: Pager, i: number, cols: number) =>
  p.chop ? [p.lines[i] ?? ""] : wrap(p.lines[i] ?? "", Math.max(1, cols - gutter(p)));

type Top = { line: number; sub: number };

function step(p: Pager, at: Top, by: number, cols: number): Top {
  let { line, sub } = at;
  for (; by > 0; by--) {
    if (sub + 1 < parts(p, line, cols).length) sub++;
    else if (line + 1 < p.lines.length) [line, sub] = [line + 1, 0];
    else break;
  }
  for (; by < 0; by++) {
    if (sub > 0) sub--;
    else if (line > 0) [line, sub] = [line - 1, parts(p, line - 1, cols).length - 1];
    else break;
  }
  return { line, sub };
}

const before = (a: Top, b: Top) => a.line < b.line || (a.line === b.line && a.sub < b.sub);

/** 마지막 화면의 맨 윗줄. 이보다 아래로는 내려가지 않는다. */
function bottom(p: Pager, { cols, rows }: Size): Top {
  const last = Math.max(0, p.lines.length - 1);
  return step(p, { line: last, sub: parts(p, last, cols).length - 1 }, -(rows - 2), cols);
}

const atEnd = (p: Pager, size: Size) => !before(p, bottom(p, size));

function scroll(p: Pager, by: number, size: Size): Pager {
  let to = step(p, p, by, size.cols);
  const end = bottom(p, size);
  // 이미 끝을 지나 있으면(검색 뒤) 내려가지 않을 뿐, 끌어올리지는 않는다.
  if (by > 0 && before(end, to)) to = before(p, end) ? end : p;
  return { ...p, line: to.line, sub: to.sub, moved: true };
}

function matcher(pattern: string): RegExp {
  try {
    return new RegExp(pattern, "g");
  } catch {
    return new RegExp(pattern.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"), "g");
  }
}

/** 지금 맨 윗줄 다음(`back`이면 이전)부터 `pattern`이 든 줄로 간다. */
function find(p: Pager, back: boolean, from = p.line): Pager {
  const re = matcher(p.search!.pattern);
  for (let i = from + (back ? -1 : 1); i >= 0 && i < p.lines.length; i += back ? -1 : 1) {
    re.lastIndex = 0;
    if (re.test(p.lines[i]!)) return { ...p, line: i, sub: 0, moved: true };
  }
  return { ...p, message: "Pattern not found  (press RETURN)" };
}

export function pagerKey(p: Pager, key: string, size: Size): Pager {
  if (p.help) {
    const help = pagerKey({ ...p.help, help: null }, key, size);
    return { ...p, help: help.quit ? null : help };
  }
  const half = Math.max(1, Math.floor((size.rows - 1) / 2));
  const page = size.rows - 1;
  if (p.message) {
    p = { ...p, message: null };
    if (key === "\r") return p;
  }

  if (p.typing) {
    const { kind, text } = p.typing;
    if (kind === "-") {
      const done = { ...p, typing: null, sub: 0, left: 0 };
      if (key === "N")
        return {
          ...done,
          numbers: !p.numbers,
          message: `${p.numbers ? "Don't use" : "Constantly display"} line numbers  (press RETURN)`,
        };
      if (key === "S")
        return {
          ...done,
          chop: !p.chop,
          message: `${p.chop ? "Fold" : "Chop"} long lines  (press RETURN)`,
        };
      return { ...done, message: "There is no such option  (press RETURN)" };
    }
    if (key === "\r") {
      const pattern = text || p.search?.pattern;
      if (!pattern) return { ...p, typing: null };
      const back = kind === "?";
      const next = { ...p, typing: null, search: { pattern, back } };
      // 첫 검색은 맨 윗줄도 본다.
      return find(next, back, back ? p.line : p.line - 1);
    }
    if (key === "\x7f" || key === "\b")
      return {
        ...p,
        typing: text ? { kind, text: Array.from(text).slice(0, -1).join("") } : null,
      };
    if (key === "\x03" || key === "\x07") return { ...p, typing: null };
    if (key.charCodeAt(0) < 32) return p;
    return { ...p, typing: { kind, text: text + key } };
  }

  switch (key) {
    case "q":
    case "Q":
      return { ...p, quit: true };
    case "h":
    case "H":
      return { ...p, help: openPager(HELP, "HELP") };
    case " ":
    case "f":
    case "\x06":
    case "\x1b[6~":
      return scroll(p, page, size);
    case "b":
    case "\x02":
    case "\x1b[5~":
      return scroll(p, -page, size);
    case "j":
    case "e":
    case "\r":
    case "\x0e":
    case "\x05":
    case "\x1b[B":
    case "\x1bOB":
      return scroll(p, 1, size);
    case "k":
    case "y":
    case "\x10":
    case "\x19":
    case "\x1b[A":
    case "\x1bOA":
      return scroll(p, -1, size);
    case "d":
    case "\x04":
      return scroll(p, half, size);
    case "u":
    case "\x15":
      return scroll(p, -half, size);
    case "g":
    case "<":
    case "\x1b[H":
    case "\x1bOH":
      return { ...p, line: 0, sub: 0, moved: true };
    case "G":
    case ">":
    case "\x1b[F":
    case "\x1bOF":
      return { ...p, ...bottom(p, size), moved: true };
    case "\x1b[C":
    case "\x1bOC":
      return { ...p, chop: true, sub: 0, left: p.left + Math.floor(size.cols / 2) };
    case "\x1b[D":
    case "\x1bOD":
      return { ...p, left: Math.max(0, p.left - Math.floor(size.cols / 2)) };
    case "/":
    case "?":
    case "-":
      return { ...p, typing: { kind: key, text: "" } };
    case "n":
    case "N":
      if (!p.search) return { ...p, message: "No previous regular expression  (press RETURN)" };
      return find(p, key === "n" ? p.search.back : !p.search.back);
  }
  return p;
}

const EXIT = "q 나가기 · h 도움말";

/** 터미널에 쓸 화면 전체. */
export function pagerView(p: Pager, size: Size): string {
  if (p.help) return pagerView({ ...p.help, help: null }, size);
  const { cols, rows } = size;
  const re = p.search && matcher(p.search.pattern);
  const out: string[] = [];
  let { line, sub } = p;
  while (out.length < rows - 1 && line < p.lines.length) {
    const piece = parts(p, line, cols)[sub] ?? "";
    let text = p.chop ? slice(piece, p.left, cols - gutter(p)) : piece;
    if (re) text = text.replace(re, (m) => (m ? `${INV}${m}${OFF}` : m));
    const no = p.numbers ? (sub ? " ".repeat(8) : `${String(line + 1).padStart(7)} `) : "";
    out.push(no + text);
    if (sub + 1 < parts(p, line, cols).length) sub++;
    else [line, sub] = [line + 1, 0];
  }
  while (out.length < rows - 1) out.push("~");

  const end = atEnd(p, size);
  const status = p.typing
    ? p.typing.kind + p.typing.text
    : p.message
      ? `${INV}${p.message}${OFF}`
      : end
        ? `${INV}${p.name && !p.moved ? `${p.name} ` : ""}(END)${OFF}`
        : p.name && !p.moved
          ? `${INV}${p.name}${OFF}`
          : ":";
  // eslint-disable-next-line no-control-regex
  const width = cells(status.replace(/\x1b\[\d+m/g, ""));
  // 나가는 방법은 자리가 있으면 늘 오른쪽에 둔다.
  const gap = cols - width - cells(EXIT) - 1;
  out.push(gap > 1 ? `${status}\x1b[${gap}C\x1b[2m${EXIT}` : status);
  return frame(out, [rows - 1, Math.min(width, cols - 1)]);
}
