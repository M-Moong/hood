// 전체 화면 프로그램(less, nano)이 함께 쓰는 글자 배치.
import { cells } from "./lineEditor";

export interface Size {
  cols: number;
  rows: number;
}

export const INV = "\x1b[7m";
export const OFF = "\x1b[27m";

/** 탭은 8칸까지 빈칸으로, 다른 제어 문자는 `^X`로 바꾼다. 파일 속 이스케이프가 화면을 망치지 않는다. */
export function printable(line: string): string {
  let out = "";
  let col = 0;
  for (const ch of line) {
    const c = ch.codePointAt(0)!;
    const shown =
      ch === "\t"
        ? " ".repeat(8 - (col % 8))
        : c < 32 || c === 127
          ? `^${String.fromCharCode(c ^ 64)}`
          : ch;
    out += shown;
    col += cells(shown);
  }
  return out;
}

/** 너비 `cols`에 맞춰 접는다. 칸이 모자란 전각 글자는 다음 줄로 간다. */
export function wrap(line: string, cols: number): string[] {
  const rows = [""];
  let col = 0;
  for (const ch of line) {
    const w = cells(ch);
    if (col + w > cols && col) {
      rows.push("");
      col = 0;
    }
    rows[rows.length - 1] += ch;
    col += w;
  }
  return rows;
}

/** 칸 위치 `from`부터 `width`칸. 반만 걸친 전각 글자는 빈칸이 된다. */
export function slice(line: string, from: number, width: number): string {
  let out = "";
  let col = 0;
  for (const ch of line) {
    const w = cells(ch);
    if (col + w > from + width) break;
    if (col >= from) out += ch;
    else if (col + w > from) out += " ".repeat(col + w - from);
    col += w;
  }
  return out;
}

export const pad = (s: string, width: number) =>
  slice(s, 0, width) + " ".repeat(Math.max(0, width - cells(s)));

/** 화면 전체를 다시 쓴다. `cursor`는 0부터 센 [줄, 칸]. */
export function frame(rows: string[], cursor: [number, number]): string {
  const body = rows.map((r, i) => `\x1b[${i + 1};1H\x1b[2K${r}\x1b[0m`).join("");
  return `${body}\x1b[${cursor[0] + 1};${cursor[1] + 1}H`;
}

/** 붙여넣기처럼 여러 글자가 한 번에 오면 키 하나씩 나눈다. 이스케이프 시퀀스는 통째로 둔다. */
export const keys = (data: string) =>
  data.startsWith("\x1b") ? [data] : Array.from(data.replace(/\r\n/g, "\r"));

// GNU ls 9.4(ubuntu 24.04)가 터미널에서 따옴표를 두르는 이름.
const QUOTED = /[ !"$&'()*;<=>?[\\^`|]|^[#~]|^[{}]$/;
const quote = (name: string) =>
  name.includes("'") && !/["$`\\]/.test(name) ? `"${name}"` : `'${name.replace(/'/g, "'\\''")}'`;

/** 이름을 GNU ls처럼 세로 먼저, 칸 사이 2칸으로 `cols`보다 좁게 배치한다. */
function layout(names: string[], cols: number): string {
  const quoting = names.some((n) => QUOTED.test(n));
  const shown = quoting ? names.map((n) => (QUOTED.test(n) ? quote(n) : ` ${n}`)) : names;
  const widths = shown.map((n) => cells(n));
  for (let count = Math.min(shown.length, Math.floor(cols / 3)); ; count--) {
    const rows = count > 1 ? Math.ceil(shown.length / count) : shown.length;
    const column = Array.from({ length: Math.ceil(shown.length / rows) }, (_, c) => {
      const own = widths.slice(c * rows, (c + 1) * rows);
      return Math.max(...own) + 2;
    });
    if (column.length > 1 && column.reduce((a, b) => a + b, -2) >= cols) continue;
    return Array.from({ length: rows }, (_, r) => {
      let line = "";
      let used = 0;
      for (let c = 0; r + c * rows < shown.length; c++) {
        line += " ".repeat(used - cells(line)) + shown[r + c * rows];
        used += column[c]!;
      }
      return line;
    }).join("\n");
  }
}

/** 엔진이 표시한 `ls` 목록(`\x1d이름\x1f…\x1d`)을 지금 폭에 맞춘다. 출력이 잘리면 닫는 표시가 없다. */
export const columns = (output: string, cols: number) =>
  // eslint-disable-next-line no-control-regex
  output.replace(/\x1d([^\x1d]*)(?:\x1d|$)/g, (_, names: string) =>
    layout(names.split("\x1f"), cols),
  );
