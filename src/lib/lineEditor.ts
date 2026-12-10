// 터미널 한 줄 편집기. 키 입력(xterm onData)을 받아 화면에 쓸 글자와 동작을 돌려주는 순수 함수.
export interface Editor {
  line: string;
  /** line 안의 글자(UTF-16) 위치 */
  cursor: number;
  past: string[];
  /** past 안의 위치. past.length면 새로 쓰는 줄 */
  at: number;
  /** 기록을 오가기 전에 쓰던 줄 */
  draft: string;
}

export type Action = "none" | "submit" | "clear" | "interrupt";

export const emptyEditor: Editor = { line: "", cursor: 0, past: [], at: 0, draft: "" };

/** 터미널 칸 너비: 한글·한자·전각은 2칸. */
export function cells(s: string): number {
  let n = 0;
  for (const ch of s) {
    const c = ch.codePointAt(0)!;
    const wide =
      (c >= 0x1100 && c <= 0x115f) ||
      (c >= 0x2e80 && c <= 0xa4cf) ||
      (c >= 0xac00 && c <= 0xd7a3) ||
      (c >= 0xf900 && c <= 0xfaff) ||
      (c >= 0xff00 && c <= 0xff60) ||
      (c >= 0xffe0 && c <= 0xffe6);
    n += wide ? 2 : 1;
  }
  return n;
}

// eslint-disable-next-line no-control-regex
const ESCAPES = /\x1b\[[0-9;]*[A-Za-z~]/g;
// eslint-disable-next-line no-control-regex
const CONTROLS = /[\x00-\x1f\x7f]/g;

const left = (n: number) => (n > 0 ? `\x1b[${n}D` : "");
const right = (n: number) => (n > 0 ? `\x1b[${n}C` : "");
const redraw = (prompt: string, line: string, cursor: number) =>
  `\r\x1b[2K${prompt}${line}${left(cells(line.slice(cursor)))}`;

// Array.from으로 글자(코드포인트) 단위로 자른다.
const chars = (s: string) => Array.from(s);
const prevPos = (line: string, cursor: number) => {
  const c = chars(line.slice(0, cursor));
  c.pop();
  return c.join("").length;
};
const nextPos = (line: string, cursor: number) => {
  const first = chars(line.slice(cursor))[0];
  return cursor + (first?.length ?? 0);
};

export interface Result {
  editor: Editor;
  /** 화면에 그대로 쓸 글자 */
  output: string;
  action: Action;
  /** action이 submit일 때 입력한 줄 */
  line: string;
}

/** `maxBytes`는 명령 길이 상한(UTF-8 바이트). */
export function feed(e: Editor, data: string, prompt: string, maxBytes = 1024): Result {
  const done = (editor: Editor, output = "", action: Action = "none", line = ""): Result => ({
    editor,
    output,
    action,
    line,
  });
  const { line, cursor } = e;
  const inLine = (next: string, at: number) => ({ ...e, line: next, cursor: at, at: e.at });

  switch (data) {
    case "\r": {
      const trimmed = line.trim();
      const past = trimmed && e.past[e.past.length - 1] !== trimmed ? [...e.past, trimmed] : e.past;
      return done({ ...emptyEditor, past, at: past.length }, "\r\n", "submit", line);
    }
    case "\x03":
      return done({ ...emptyEditor, past: e.past, at: e.past.length }, "^C\r\n", "interrupt");
    case "\x0c":
      return done(e, "", "clear");
    case "\x7f":
    case "\b": {
      if (cursor === 0) return done(e);
      const p = prevPos(line, cursor);
      const w = cells(line.slice(p, cursor));
      return done(inLine(line.slice(0, p) + line.slice(cursor), p), `${left(w)}\x1b[${w}P`);
    }
    case "\x1b[3~": {
      if (cursor >= line.length) return done(e);
      const n = nextPos(line, cursor);
      return done(
        inLine(line.slice(0, cursor) + line.slice(n), cursor),
        `\x1b[${cells(line.slice(cursor, n))}P`,
      );
    }
    case "\x1b[D":
    case "\x02": {
      if (cursor === 0) return done(e);
      const p = prevPos(line, cursor);
      return done(inLine(line, p), left(cells(line.slice(p, cursor))));
    }
    case "\x1b[C":
    case "\x06": {
      if (cursor >= line.length) return done(e);
      const n = nextPos(line, cursor);
      return done(inLine(line, n), right(cells(line.slice(cursor, n))));
    }
    case "\x1b[H":
    case "\x01":
      return done(inLine(line, 0), left(cells(line.slice(0, cursor))));
    case "\x1b[F":
    case "\x05":
      return done(inLine(line, line.length), right(cells(line.slice(cursor))));
    case "\x15": {
      const rest = line.slice(cursor);
      return done(
        inLine(rest, 0),
        `${left(cells(line.slice(0, cursor)))}\x1b[${cells(line.slice(0, cursor))}P`,
      );
    }
    case "\x1b[A": {
      if (e.at === 0) return done(e);
      const draft = e.at === e.past.length ? line : e.draft;
      const next = e.past[e.at - 1] ?? "";
      return done(
        { ...e, line: next, cursor: next.length, at: e.at - 1, draft },
        redraw(prompt, next, next.length),
      );
    }
    case "\x1b[B": {
      if (e.at >= e.past.length) return done(e);
      const at = e.at + 1;
      const next = (at === e.past.length ? e.draft : e.past[at]) ?? "";
      return done({ ...e, line: next, cursor: next.length, at }, redraw(prompt, next, next.length));
    }
  }

  // 그 밖의 이스케이프 시퀀스와 제어 문자는 무시한다. 붙여넣기는 줄바꿈을 공백으로 바꿔 한 줄로 넣는다.
  if (data.startsWith("\x1b")) return done(e);
  const text = data
    .replace(ESCAPES, "")
    .replace(/[\r\n]+/g, " ")
    .replace(CONTROLS, "");
  if (!text) return done(e);
  const room = maxBytes - new TextEncoder().encode(line).length;
  let add = "";
  for (const ch of chars(text)) {
    const size = new TextEncoder().encode(ch).length;
    if (size > room - new TextEncoder().encode(add).length) break;
    add += ch;
  }
  if (!add) return done(e);
  const next = line.slice(0, cursor) + add + line.slice(cursor);
  const at = cursor + add.length;
  const rest = line.slice(cursor);
  const output = rest ? `\x1b[${cells(add)}@${add}` : add;
  return done(inLine(next, at), output);
}

/** 프롬프트 `user@host:path$ `를 색으로 구분한다. 모르는 모양이면 그대로 둔다. */
export function paintPrompt(prompt: string): string {
  const m = /^([^@\s]+@[^:\s]+):(\S*?)([$#] )$/.exec(prompt);
  return m ? `\x1b[1;32m${m[1]}\x1b[0m:\x1b[34m${m[2]}\x1b[0m${m[3]}` : prompt;
}
