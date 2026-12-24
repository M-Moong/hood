// 엔진이 연 화면(less, more, nano)을 터미널 칸에 띄우고 키를 넘긴다.
import type { Screen } from "./api";
import { nanoKey, nanoSaved, nanoView, openNano } from "./nano";
import { openPager, pagerKey, pagerView } from "./pager";
import { keys, printable, wrap, type Size } from "./screenText";

/** 터미널에서 필요한 만큼. */
export interface Display {
  readonly cols: number;
  readonly rows: number;
  write(data: string): void;
}

export interface FullScreen {
  key(data: string): void;
  /** 창 크기가 바뀌었다. */
  draw(): void;
}

/** 저장을 맡긴다. 실패하면 보여 줄 문장을, 성공하면 null을 돌려준다. */
export type Save = (name: string, text: string) => Promise<string | null>;

// 대체 화면을 쓰면 닫을 때 이전 터미널 화면과 커서가 그대로 돌아온다.
const ENTER = "\x1b[?1049h";
const LEAVE = "\x1b[?1049l";

function alternate<S extends { quit: boolean }>(
  term: Display,
  state: S,
  view: (s: S, size: Size) => string,
  press: (s: S, key: string, update: (s: S) => void) => void,
  done: () => void,
): FullScreen {
  const draw = () => term.write(view(state, term));
  let closed = false;
  const update = (next: S) => {
    if (closed) return;
    state = next;
    if (!state.quit) return draw();
    closed = true;
    term.write(LEAVE);
    done();
  };
  term.write(ENTER);
  draw();
  return {
    draw,
    key(data) {
      for (const k of keys(data)) if (!closed) press(state, k, update);
    },
  };
}

/** `--More--`는 대체 화면 없이 아래로 이어 써서, 본 내용이 위에 남는다. 화면보다 짧으면 바로 끝난다. */
function more(term: Display, text: string, done: () => void): FullScreen | null {
  const rows = text
    .replace(/\n$/, "")
    .split("\n")
    .flatMap((l) => wrap(printable(l), term.cols));
  const total = rows.length;
  let shown = 0;
  let closed = false;
  const print = (n: number) => {
    term.write(
      rows
        .slice(shown, shown + n)
        .map((r) => `${r}\r\n`)
        .join(""),
    );
    shown = Math.min(total, shown + n);
    if (shown < total)
      return term.write(`\x1b[7m--More--(${Math.floor((shown / total) * 100)}%)\x1b[27m`);
    closed = true;
    done();
  };
  print(term.rows - 1);
  if (closed) return null;
  return {
    draw() {},
    key(data) {
      if (closed) return;
      const n =
        data === " " ? term.rows - 1 : data === "\r" ? 1 : data === "q" || data === "Q" ? 0 : null;
      if (data === "\x03" || n === 0) {
        closed = true;
        term.write("\r\x1b[2K");
        return done();
      }
      if (n) {
        term.write("\r\x1b[2K");
        print(n);
      }
    },
  };
}

/** 화면 하나를 연다. 곧바로 끝나면 null이고, 어느 쪽이든 닫힐 때 `done`을 한 번 부른다. */
export function openScreen(
  term: Display,
  screen: Screen,
  save: Save,
  done: () => void,
): FullScreen | null {
  if (screen.kind === "more") return more(term, screen.text, done);
  if (screen.kind === "less")
    return alternate(
      term,
      openPager(screen.text, screen.name, screen.numbers, screen.chop),
      pagerView,
      (s, key, update) => update(pagerKey(s, key, term)),
      done,
    );
  let saving = false;
  let latest = openNano(screen.text, screen.name, screen.message);
  return alternate(
    term,
    latest,
    nanoView,
    (_, key, update) => {
      // 저장 결과를 기다리는 동안의 키는 버린다.
      if (saving) return;
      const r = nanoKey(latest, key, term);
      latest = r.state;
      update(latest);
      const request = r.save;
      if (!request) return;
      saving = true;
      void save(request.name, request.text).then((error) => {
        saving = false;
        latest = nanoSaved(latest, request, error);
        update(latest);
      });
    },
    done,
  );
}
