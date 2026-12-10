import { FitAddon } from "@xterm/addon-fit";
import { Terminal as XTerm } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { useEffect, useRef } from "react";
import { cells, emptyEditor, feed, paintPrompt } from "@/lib/lineEditor";

export interface TerminalReply {
  output: string;
  clear: boolean;
  /** 없으면 이전 프롬프트를 그대로 쓴다. */
  prompt?: string;
}

interface Props {
  label: string;
  banner: string;
  prompt: string;
  fontSize: number;
  /** 명령 한 줄을 처리해 화면에 쓸 출력을 돌려준다. */
  run: (line: string) => Promise<TerminalReply>;
  /** Esc를 눌렀을 때(키보드 사용자가 터미널 밖으로 나가는 길). */
  onExit: () => void;
}

const toTerminal = (s: string) => s.replace(/\r?\n/g, "\r\n");

/** xterm.js 가상 터미널. 장식 틀 없이 부모를 꽉 채운다. 입력 편집은 `lineEditor`, 명령 해석은 Rust 시뮬레이터. */
export function Terminal({ label, banner, prompt, fontSize, run, onExit }: Props) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<{ term: XTerm; fit: FitAddon }>(null);
  const latest = useRef({ run, onExit });
  useEffect(() => {
    latest.current = { run, onExit };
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
    term.attachCustomKeyEventHandler((e) => {
      if (e.type === "keydown" && e.key === "Escape") {
        term.blur();
        latest.current.onExit();
        return false;
      }
      return true;
    });

    let disposed = false;
    let busy = false;
    let editor = emptyEditor;
    let current = paintPrompt(prompt);
    term.write(`${toTerminal(banner)}\r\n${current}`);

    const data = term.onData(async (input) => {
      if (busy) return;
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
          out = await latest.current.run(r.line);
        } catch {
          out = { output: "", clear: false };
        }
        busy = false;
        if (disposed) return;
        if (out.clear) term.write("\x1b[2J\x1b[3J\x1b[H");
        if (out.output) term.write(toTerminal(out.output));
        current = out.prompt ? paintPrompt(out.prompt) : current;
        term.write(current);
      }
    });

    const resize = new ResizeObserver(() => fit.fit());
    resize.observe(el);
    return () => {
      disposed = true;
      view.current = null;
      resize.disconnect();
      data.dispose();
      term.dispose();
    };
    // banner·prompt·fontSize는 마운트 때 값만 쓴다(글꼴 크기는 위 effect가 바꾼다).
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // 여백은 바깥에 둔다. FitAddon이 안쪽 상자 높이로 줄 수를 세므로 마지막 줄이 잘리지 않는다.
  return (
    <div role="group" aria-label={label} className="h-full w-full bg-bg py-2 pr-1 pl-3">
      <div ref={host} className="h-full w-full overflow-hidden" />
    </div>
  );
}
