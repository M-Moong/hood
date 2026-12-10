import { FitAddon } from "@xterm/addon-fit";
import { Terminal as XTerm } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { useEffect, useRef } from "react";
import type { LogEntry } from "@/lib/api";
import { introSteps } from "@/lib/intro";
import { cells, emptyEditor, feed, paintPrompt } from "@/lib/lineEditor";

export interface TerminalReply {
  output: string;
  clear: boolean;
  /** 없으면 이전 프롬프트를 그대로 쓴다. */
  prompt?: string;
}

interface Props {
  label: string;
  /** 시작 연출에 타자 치듯 찍는 제목. */
  title: string;
  /** 이어 받은 진행: 연출 없이 `log`를 다시 그린다. */
  resumed: boolean;
  log: LogEntry[];
  prompt: string;
  fontSize: number;
  /** 명령 한 줄을 처리해 화면에 쓸 출력을 돌려준다. */
  run: (line: string) => Promise<TerminalReply>;
}

const toTerminal = (s: string) => s.replace(/\r?\n/g, "\r\n");
const CLEAR = "\x1b[2J\x1b[3J\x1b[H";

/** xterm.js 가상 터미널. 장식 틀 없이 부모를 꽉 채운다. 입력 편집은 `lineEditor`, 명령 해석은 Rust 시뮬레이터. */
export function Terminal({ label, title, resumed, log, prompt, fontSize, run }: Props) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<{ term: XTerm; fit: FitAddon }>(null);
  const latest = useRef(run);
  useEffect(() => {
    latest.current = run;
  });

  useEffect(() => {
    if (!view.current) return;
    view.current.term.options.fontSize = fontSize;
    view.current.fit.fit();
  }, [fontSize]);

  // 한 번 마운트하면 한 화면. 초기화는 부모가 key를 바꿔 새로 그린다.
  useEffect(() => {
    const el = host.current;
    if (!el) return;
    const css = getComputedStyle(document.documentElement);
    const v = (name: string) => css.getPropertyValue(name).trim();
    const term = new XTerm({
      fontFamily: `HoodHangul, ${v("--font-mono") || "monospace"}`,
      fontSize,
      cursorBlink: true,
      screenReaderMode: true,
      theme: {
        background: v("--bg"),
        foreground: v("--text-primary"),
        cursor: v("--accent"),
        cursorAccent: v("--bg"),
        // 진홍 25% 투명도: 글자색을 바꾸지 않아도 선택 영역이 배경과 또렷이 구분된다.
        selectionBackground: `${v("--accent")}40`,
        red: v("--accent"),
        brightRed: v("--accent-hover"),
        green: v("--success"),
        yellow: v("--warning"),
        blue: v("--info"),
        brightBlack: v("--text-muted"),
      },
    });
    const fit = new FitAddon();
    term.loadAddon(fit);
    term.open(el);
    fit.fit();
    term.focus();
    view.current = { term, fit };
    // Tab 완성이 없으므로 Tab은 브라우저에 맡긴다: 키보드 사용자가 터미널 밖으로 나가는 길.
    term.attachCustomKeyEventHandler((e) => e.key !== "Tab");

    let disposed = false;
    let busy = false;
    let current = paintPrompt(prompt);
    const past = log
      .map((e) => e.line.trim())
      .filter((line, i, all) => line && line !== all[i - 1]);
    let editor = { ...emptyEditor, past, at: past.length };

    // 시작 연출. 끝나기 전에는 입력을 받지 않고, 아무 키나 누르면 남은 것을 한 번에 쓴다.
    let steps = resumed ? [] : introSteps(term.cols, title, current);
    let timer: ReturnType<typeof setTimeout> | undefined;
    const stopWaiting = () => {
      clearTimeout(timer);
      window.removeEventListener("keydown", skip, true);
    };
    const finish = () => {
      stopWaiting();
      term.write(steps.map(([, text]) => text).join(""));
      steps = [];
    };
    const skip = (e: KeyboardEvent) => {
      // 건너뛰는 키가 터미널에 입력되지 않게 한다. 확대 같은 단축키는 그대로 둔다.
      if (!e.metaKey && e.target instanceof Node && el.contains(e.target)) {
        e.preventDefault();
        e.stopPropagation();
      }
      finish();
    };
    const next = () => {
      const step = steps[0];
      if (!step) return stopWaiting();
      timer = setTimeout(() => {
        term.write(step[1]);
        steps = steps.slice(1);
        next();
      }, step[0]);
    };

    if (resumed) {
      for (const e of log) {
        term.write(`${paintPrompt(e.prompt)}${toTerminal(e.line)}\r\n`);
        term.write(`${e.clear ? CLEAR : ""}${toTerminal(e.output)}`);
      }
      term.write(current);
    } else if (window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) {
      finish();
    } else {
      window.addEventListener("keydown", skip, true);
      next();
    }

    const data = term.onData(async (input) => {
      if (busy || steps.length) return;
      const r = feed(editor, input, current);
      editor = r.editor;
      term.write(r.output);
      if (r.action === "interrupt") {
        term.write(current);
      } else if (r.action === "clear") {
        const back = cells(editor.line.slice(editor.cursor));
        term.write(`\x1b[2J\x1b[3J\x1b[H${current}${editor.line}${back ? `\x1b[${back}D` : ""}`);
      } else if (r.action === "submit") {
        busy = true;
        let out: TerminalReply;
        try {
          out = await latest.current(r.line);
        } catch {
          out = { output: "", clear: false };
        }
        busy = false;
        if (disposed) return;
        if (out.clear) term.write(CLEAR);
        if (out.output) term.write(toTerminal(out.output));
        current = out.prompt ? paintPrompt(out.prompt) : current;
        term.write(current);
      }
    });

    const resize = new ResizeObserver(() => fit.fit());
    resize.observe(el);
    return () => {
      disposed = true;
      stopWaiting();
      view.current = null;
      resize.disconnect();
      data.dispose();
      term.dispose();
    };
    // title·log·prompt·fontSize는 마운트 때 값만 쓴다(글꼴 크기는 위 effect가 바꾼다).
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // 여백은 바깥에 둔다. FitAddon이 안쪽 상자 높이로 줄 수를 세므로 마지막 줄이 잘리지 않는다.
  return (
    <div role="group" aria-label={label} className="h-full w-full bg-bg py-2 pr-1 pl-3">
      <div ref={host} className="h-full w-full overflow-hidden" />
    </div>
  );
}
