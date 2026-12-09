import { FitAddon } from "@xterm/addon-fit";
import { Terminal as XTerm } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { useEffect, useRef } from "react";
import { cells, emptyEditor, feed } from "@/lib/lineEditor";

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
  /** 명령 한 줄을 처리해 화면에 쓸 출력을 돌려준다. */
  run: (line: string) => Promise<TerminalReply>;
  /** Esc를 눌렀을 때(키보드 사용자가 터미널 밖으로 나가는 길). */
  onExit: () => void;
}

const toTerminal = (s: string) => s.replace(/\r?\n/g, "\r\n");

/** xterm.js 가상 터미널. 입력 편집은 `lineEditor`가 하고, 명령 해석은 Rust 시뮬레이터가 한다. */
export function Terminal({ label, banner, prompt, run, onExit }: Props) {
  const host = useRef<HTMLDivElement>(null);
  const latest = useRef({ run, onExit });
  useEffect(() => {
    latest.current = { run, onExit };
  });

  // 한 번 마운트하면 한 화면. 초기화는 부모가 key를 바꿔 새로 그린다.
  useEffect(() => {
    const el = host.current;
    if (!el) return;
    const css = getComputedStyle(document.documentElement);
    const v = (name: string) => css.getPropertyValue(name).trim();
    const term = new XTerm({
      fontFamily: v("--font-mono") || "monospace",
      fontSize: 13,
      cursorBlink: true,
      screenReaderMode: true,
      theme: {
        background: v("--panel"),
        foreground: v("--text-primary"),
        cursor: v("--accent"),
        selectionBackground: v("--overlay"),
      },
    });
    const fit = new FitAddon();
    term.loadAddon(fit);
    term.open(el);
    fit.fit();
    term.focus();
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
    let current = prompt;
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
        current = out.prompt ?? current;
        term.write(current);
      }
    });

    const resize = new ResizeObserver(() => fit.fit());
    resize.observe(el);
    return () => {
      disposed = true;
      resize.disconnect();
      data.dispose();
      term.dispose();
    };
    // banner·prompt는 마운트 때 값만 쓴다(이후 프롬프트는 응답이 알려 준다).
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <div ref={host} role="group" aria-label={label} className="h-full w-full overflow-hidden p-2" />
  );
}
