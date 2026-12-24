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
