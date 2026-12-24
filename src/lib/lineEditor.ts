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
  /** 마지막으로 잘라낸 글(Ctrl+Y로 붙인다) */
  killed: string;
  /** 직전 키도 잘라내기였다. 이어 자른 글은 하나로 합친다 */
  killing: boolean;
  /** Ctrl+R 검색 중. `at`은 찾은 기록 위치, `line`·`cursor`는 검색 전 줄 */
  search?: { query: string; at: number; failed: boolean; line: string; cursor: number };
}

export type Action = "none" | "submit" | "clear" | "interrupt";

export const emptyEditor: Editor = {
  line: "",
  cursor: 0,
  past: [],
  at: 0,
  draft: "",
  killed: "",
  killing: false,
};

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

/** `text`를 화면에 쓴 뒤 다음 글자가 놓일 자리. 칸이 모자란 전각 글자는 다음 줄로 간다. */
function place(text: string, cols: number) {
  let row = 0;
  let col = 0;
  for (const ch of text.replace(ESCAPES, "")) {
    if (ch === "\n") {
      // 마지막 칸까지 찬 줄 뒤에는 커서가 설 빈 줄이 하나 더 있다.
      row += col === cols ? 2 : 1;
      col = 0;
      continue;
    }
    const w = cells(ch);
    if (col + w > cols) {
      row++;
      col = 0;
    }
    col += w;
  }
  return { row, col };
}

/** 프롬프트와 줄에서 `at` 위치의 커서 자리. */
function spot(head: string, line: string, at: number, cols: number) {
  const p = place(head + line.slice(0, at), cols);
  const ch = chars(line.slice(at))[0];
  return p.col + (ch ? cells(ch) : 1) > cols ? { row: p.row + 1, col: 0 } : p;
}

type Spot = ReturnType<typeof spot>;

const move = (from: Spot, to: Spot) => {
  const rows = to.row - from.row;
  if (!rows) return to.col < from.col ? left(from.col - to.col) : right(to.col - from.col);
  return `\x1b[${Math.abs(rows)}${rows < 0 ? "A" : "B"}\r${right(to.col)}`;
};

/** `line.slice(from)`을 쓰고 커서를 `cursor`로 옮긴다. */
function writeFrom(head: string, line: string, from: number, cursor: number, cols: number) {
  let end = place(head + line, cols);
  let out = "";
  let col = spot(head, line, from, cols).col;
  for (const ch of line.slice(from)) {
    if (ch === "\n") {
      out += `${col === cols ? " " : ""}\r\n`;
      col = 0;
      continue;
    }
    if (col + cells(ch) > cols) col = 0;
    col += cells(ch);
    out += ch;
  }
  // 마지막 칸까지 채우면 커서가 그 칸에 머문다. 공백 하나로 다음 줄을 만든다.
  if (end.col === cols) {
    out += " \r";
    end = { row: end.row + 1, col: 0 };
  }
  return out + move(end, spot(head, line, cursor, cols));
}

/** 빈 자리에서 프롬프트와 입력 중인 줄을 새로 그린다. */
export const repaint = (e: Editor, prompt: string, cols: number) => {
  const v = view(e, prompt);
  return v.head + writeFrom(v.head, v.line, 0, v.cursor, cols);
};

/** 프롬프트와 입력 중인 줄을 화면에서 지운다. 창 크기를 바꾸기 전에 쓰고 뒤에 `repaint`한다. */
export const erase = (e: Editor, prompt: string, cols: number) => {
  const v = view(e, prompt);
  const now = spot(v.head, v.line, v.cursor, cols);
  return `${move(now, { row: 0, col: now.col })}\r\x1b[J`;
};

/** 입력 중인 줄 끝으로 커서를 옮긴다. 아래에 다른 글을 쓰기 전에 쓴다. */
export const toEnd = (e: Editor, prompt: string, cols: number) => {
  const v = view(e, prompt);
  return move(spot(v.head, v.line, v.cursor, cols), spot(v.head, v.line, v.line.length, cols));
};

function view(e: Editor, prompt: string) {
  const s = e.search;
  const head = s ? `(${s.failed ? "failed " : ""}reverse-i-search)\`${s.query}': ` : prompt;
  return { head, line: e.line, cursor: e.cursor };
}

/** 화면의 `a`를 `b`로 바꾼다. `full`이면 처음부터 다시 쓴다(화면 읽기 프로그램이 줄 전체를 읽는다). */
function draw(a: ReturnType<typeof view>, b: typeof a, cols: number, full = false) {
  const now = spot(a.head, a.line, a.cursor, cols);
  if (full || a.head !== b.head) {
    const origin = move(now, { row: 0, col: now.col });
    return `${origin}\r\x1b[J${b.head}${writeFrom(b.head, b.line, 0, b.cursor, cols)}`;
  }
  const to = spot(b.head, b.line, b.cursor, cols);
  if (a.line === b.line) return move(now, to);
  let p = 0;
  for (const ch of a.line) {
    if (!b.line.startsWith(ch, p)) break;
    p += ch.length;
  }
  const from = spot(a.head, a.line, p, cols);
  const tail = a.line.slice(p);
  // 한 줄 안에서 끼워 넣거나 지울 때는 뒷부분을 다시 쓰지 않는다.
  if (place(a.head + a.line, cols).row === 0 && place(b.head + b.line, cols).col < cols) {
    if (place(b.head + b.line, cols).row === 0 && tail) {
      const added = b.line.slice(p, b.line.length - tail.length);
      if (added && b.line.endsWith(tail) && b.cursor === p + added.length)
        return `${move(now, from)}\x1b[${cells(added)}@${added}`;
      const gone = a.line.slice(p, a.line.length - (b.line.length - p));
      if (gone && a.line.endsWith(b.line.slice(p)) && b.cursor === p)
        return `${move(now, from)}\x1b[${cells(gone)}P`;
    }
  }
  return `${move(now, from)}${tail ? "\x1b[J" : ""}${writeFrom(b.head, b.line, p, b.cursor, cols)}`;
}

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

const WORD = /[\p{L}\p{N}]/u;
// bash의 Ctrl+W는 빈칸과 탭만 낱말 사이로 본다. 줄바꿈은 낱말의 일부다.
const NONSPACE = /[^ \t]/;
/** `cursor` 앞 단어의 시작. */
const wordStart = (line: string, cursor: number, word = WORD) => {
  const c = chars(line.slice(0, cursor));
  while (c.length && !word.test(c[c.length - 1]!)) c.pop();
  while (c.length && word.test(c[c.length - 1]!)) c.pop();
  return c.join("").length;
};
/** `cursor` 뒤 단어의 끝. */
const wordEnd = (line: string, cursor: number) => {
  const c = chars(line.slice(cursor));
  let i = 0;
  while (i < c.length && !WORD.test(c[i]!)) i++;
  while (i < c.length && WORD.test(c[i]!)) i++;
  return cursor + c.slice(0, i).join("").length;
};

/** `from`부터 옛 기록 쪽으로 `query`가 든 줄을 찾는다. */
function search(e: Editor, query: string, from: number): Editor {
  const s = e.search!;
  if (!query)
    return {
      ...e,
      line: s.line,
      cursor: s.cursor,
      search: { ...s, query, at: e.past.length, failed: false },
    };
  for (let i = Math.min(from, e.past.length - 1); i >= 0; i--) {
    const found = e.past[i]!;
    const at = found.lastIndexOf(query);
    // Ctrl+R을 거듭할 때 화면과 같은 줄은 건너뛴다.
    if (at < 0 || (query === s.query && found === e.line)) continue;
    return { ...e, line: found, cursor: at, search: { ...s, query, at: i, failed: false } };
  }
  return { ...e, search: { ...s, query, failed: true } };
}

export interface Result {
  editor: Editor;
  /** 화면에 그대로 쓸 글자 */
  output: string;
  action: Action;
  /** action이 submit일 때 입력한 줄 */
  line: string;
}

/** 터미널이 붙여넣은 글의 앞뒤에 두르는 표시(bracketed paste). */
// eslint-disable-next-line no-control-regex
export const PASTE = /\x1b\[20[01]~/g;

/** 기록에 한 명령을 더한다. 이어 치는 줄(`> `)은 앞 항목과 한 명령이다. */
export function remember(past: string[], line: string, continued: boolean): string[] {
  const last = past[past.length - 1];
  if (continued && last !== undefined) return [...past.slice(0, -1), `${last}\n${line}`];
  const text = line.trim();
  return text && text !== last ? [...past, text] : past;
}

/** `cols`는 화면 너비(칸), `maxBytes`는 명령 길이 상한(UTF-8 바이트). */
export function feed(
  start: Editor,
  data: string,
  prompt: string,
  cols = 80,
  maxBytes = 1024,
): Result {
  const shown = view(start, prompt);
  const done = (editor: Editor, output: string, action: Action = "none", line = ""): Result => ({
    editor,
    output,
    action,
    line,
  });
  const to = (editor: Editor, full = false) =>
    done(editor, draw(shown, view(editor, prompt), cols, full));

  let e: Editor = { ...start, killing: false };
  const s = e.search;
  if (s) {
    if (data === "\x12") return to(s.query ? search(e, s.query, s.at - 1) : e);
    if (data === "\x7f" || data === "\b")
      return to(search(e, chars(s.query).slice(0, -1).join(""), e.past.length));
    if (data === "\x07") return to({ ...e, line: s.line, cursor: s.cursor, search: undefined });
    if (data.charCodeAt(0) >= 32) {
      const query = s.query + data.replace(CONTROLS, "");
      return to(search(e, query, s.at));
    }
    // 그 밖의 키는 찾은 줄을 받아들이고 검색을 끝낸 뒤 평소대로 처리한다.
    const moved = s.at < e.past.length && e.line !== s.line;
    e = { ...e, search: undefined, at: moved ? s.at : e.at, draft: moved ? s.line : e.draft };
  }

  const { line, cursor } = e;
  const edit = (next: string, at: number) => to({ ...e, line: next, cursor: at });
  const go = (at: number) => edit(line, at);
  /** [from, to)를 잘라낸다. */
  const kill = (from: number, end: number) => {
    const text = line.slice(from, end);
    if (!text) return to({ ...e, killing: start.killing });
    const killed = !start.killing ? text : from < cursor ? text + e.killed : e.killed + text;
    return to({
      ...e,
      line: line.slice(0, from) + line.slice(end),
      cursor: from,
      killed,
      killing: true,
    });
  };
  /** 줄 끝으로 가서 `tail`을 쓰고 새 줄을 시작한다. */
  const close = (tail: string, action: Action) => {
    let output = draw(shown, view({ ...e, cursor: line.length }, prompt), cols);
    // 줄바꿈으로 끝난 버퍼를 실행할 때는 커서가 이미 다음 줄에 있다.
    if (action !== "submit" || !line.endsWith("\n")) output += tail;
    // 여러 줄 버퍼는 실행하는 쪽이 명령마다 `remember`한다.
    const past =
      action === "submit" && !line.includes("\n")
        ? remember(e.past, line, prompt === "> ")
        : e.past;
    const fresh = { ...emptyEditor, past, at: past.length, killed: e.killed };
    return done(fresh, output, action, action === "submit" ? line : "");
  };
  const recall = (at: number) => {
    if (at < 0 || at > e.past.length || at === e.at) return to(e);
    const draft = e.at === e.past.length ? line : e.draft;
    const next = (at === e.past.length ? draft : e.past[at]) ?? "";
    return to({ ...e, line: next, cursor: next.length, at, draft }, true);
  };
  const insert = (text: string) => {
    const size = (v: string) => new TextEncoder().encode(v).length;
    // 상한은 명령 한 줄의 것이라 줄바꿈마다 새로 센다.
    const tail = line.slice(cursor).split("\n")[0]!;
    let room = maxBytes - size(line.slice(0, cursor).split("\n").pop()! + tail);
    let add = "";
    for (const ch of chars(text)) {
      if (ch === "\n") room = maxBytes - size(tail);
      else if ((room -= size(ch)) < 0) continue;
      add += ch;
    }
    return edit(line.slice(0, cursor) + add + line.slice(cursor), cursor + add.length);
  };

  switch (data) {
    case "\r":
      return close("\r\n", "submit");
    case "\x03":
      return close("^C\r\n", "interrupt");
    case "\x0c":
      return done(e, draw(shown, view(e, prompt), cols), "clear");
    case "\x7f":
    case "\b": {
      const p = prevPos(line, cursor);
      return edit(line.slice(0, p) + line.slice(cursor), p);
    }
    // Ctrl+D는 bash와 달리 빈 줄에서도 셸을 끝내지 않는다.
    case "\x04":
    case "\x1b[3~":
      return edit(line.slice(0, cursor) + line.slice(nextPos(line, cursor)), cursor);
    case "\x1b[D":
    case "\x02":
      return go(prevPos(line, cursor));
    case "\x1b[C":
    case "\x06":
      return go(nextPos(line, cursor));
    // Alt+B/F, Option·Ctrl+화살표
    case "\x1bb":
    case "\x1b[1;3D":
    case "\x1b[1;5D":
      return go(wordStart(line, cursor));
    case "\x1bf":
    case "\x1b[1;3C":
    case "\x1b[1;5C":
      return go(wordEnd(line, cursor));
    case "\x1b[H":
    case "\x01":
      return go(0);
    case "\x1b[F":
    case "\x05":
      return go(line.length);
    case "\x15":
      return kill(0, cursor);
    case "\x0b":
      return kill(cursor, line.length);
    // Ctrl+W는 공백까지, Alt+Backspace는 글자·숫자 경계까지 지운다(bash와 같다).
    case "\x17":
      return kill(wordStart(line, cursor, NONSPACE), cursor);
    case "\x1b\x7f":
    case "\x1b\b":
      return kill(wordStart(line, cursor), cursor);
    case "\x1bd":
      return kill(cursor, wordEnd(line, cursor));
    case "\x19":
      return insert(e.killed);
    case "\x1b[A":
    case "\x10":
      return recall(e.at - 1);
    case "\x1b[B":
    case "\x0e":
      return recall(e.at + 1);
    case "\x12": {
      const state = { query: "", at: e.past.length, failed: false, line, cursor };
      return to({ ...e, search: state });
    }
  }

  // 붙여넣은 줄바꿈은 실행하지 않고 버퍼에 둔다. 탭은 칸 계산이 맞게 공백으로 바꾼다.
  if (data.startsWith("\x1b[200~"))
    return insert(
      data
        .replace(PASTE, "")
        .replace(ESCAPES, "")
        .replace(/\r\n?/g, "\n")
        .replace(/\t/g, " ")
        // eslint-disable-next-line no-control-regex
        .replace(/[\x00-\x09\x0b-\x1f\x7f]/g, ""),
    );
  // 그 밖의 이스케이프 시퀀스와 제어 문자는 무시한다.
  if (data.startsWith("\x1b")) return to(e);
  return insert(data.replace(CONTROLS, ""));
}

/** 프롬프트 `user@host:path$ `를 색으로 구분한다. 모르는 모양이면 그대로 둔다. */
export function paintPrompt(prompt: string): string {
  const m = /^([^@\s]+@[^:\s]+):(\S*?)([$#] )$/.exec(prompt);
  return m ? `\x1b[1;32m${m[1]}\x1b[0m:\x1b[34m${m[2]}\x1b[0m${m[3]}` : prompt;
}
