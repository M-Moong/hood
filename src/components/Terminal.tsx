import { FitAddon } from "@xterm/addon-fit";
import { Terminal as XTerm } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { useEffect, useRef, useState } from "react";
import { ko } from "@/i18n/ko";
import { missionComplete, saveLine, type LogEntry, type Screen } from "@/lib/api";
import { openScreen, type FullScreen } from "@/lib/fullscreen";
import { columns } from "@/lib/screenText";
import { clearSteps, introSteps, type Step } from "@/lib/intro";
import {
  emptyEditor,
  erase,
  feed,
  paintPrompt,
  PASTE,
  remember,
  repaint,
  toEnd,
} from "@/lib/lineEditor";

export interface TerminalReply {
  output: string;
  clear: boolean;
  /** 출력에 앞서 전체 화면으로 열 것(less, more, nano). */
  screens?: Screen[];
  failed?: boolean;
  /** 없으면 이전 프롬프트를 그대로 쓴다. */
  prompt?: string;
  /** 스테이지를 클리어했다: 연출을 보여 주고(그동안 입력 잠금) 끝나면 `done`을 부른다. */
  cleared?: { quip: string; done: () => void };
  /** 보스에서 되돌릴 수 없는 실수를 했다: 남은 줄을 실행하지 않는다. */
  gameOver?: boolean;
}

/** 클리어 연출이 끝나고 `done`까지의 여유. */
const CLEARED_MS = 1000;

interface Props {
  label: string;
  /** 시작 연출의 스테이지 박스: 트랙 안 순서(0이면 보스)와 타자 치듯 찍는 제목. */
  stage: number;
  title: string;
  /** 이어 받은 진행: 연출 없이 `log`를 다시 그린다. */
  resumed: boolean;
  log: LogEntry[];
  prompt: string;
  fontSize: number;
  /** 명령 한 줄을 처리해 화면에 쓸 출력을 돌려준다. */
  run: (line: string) => Promise<TerminalReply>;
  /** 한글을 쳤을 때의 HoodMan 대사. */
  hangul?: readonly string[];
}

const toTerminal = (s: string) => s.replace(/\r?\n/g, "\r\n");
const CLEAR = "\x1b[2J\x1b[3J\x1b[H";
const HANGUL = /\p{Script=Hangul}/u;
const TOAST_MS = 3000;
const FOCUSABLE = "a[href], button, input, select, textarea, [tabindex]";

/** `inside` 밖의 다음 포커스 가능 요소(끝이면 처음부터). */
function focusAfter(inside: HTMLElement) {
  const all = Array.from(document.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(
    (el) =>
      !inside.contains(el) &&
      el.tabIndex >= 0 &&
      !el.matches(":disabled") &&
      (el.checkVisibility?.() ?? true),
  );
  const after = all.find(
    (el) => inside.compareDocumentPosition(el) & Node.DOCUMENT_POSITION_FOLLOWING,
  );
  const next = after ?? all[0];
  if (next) next.focus();
  else (document.activeElement as HTMLElement | null)?.blur();
}

/** xterm.js 가상 터미널. 장식 틀 없이 부모를 꽉 채운다. 입력 편집은 `lineEditor`, 명령 해석은 Rust 시뮬레이터. */
export function Terminal({
  label,
  stage,
  title,
  resumed,
  log,
  prompt,
  fontSize,
  run,
  hangul: lines = ko.mission.hangul,
}: Props) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<{ term: XTerm; refit: () => void }>(null);
  const latest = useRef(run);
  // 한글을 칠 때마다 새 객체를 넣어 타이머를 갱신한다. 토스트가 떠 있는 동안은 문구를 바꾸지 않는다.
  const [toast, setToast] = useState<{ text: string } | null>(null);
  const turn = useRef(0);
  const warnHangul = () =>
    setToast((t) => ({
      text: t?.text ?? lines[turn.current++ % lines.length]!,
    }));

  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(null), TOAST_MS);
    return () => clearTimeout(timer);
  }, [toast]);
  useEffect(() => {
    latest.current = run;
  });

  useEffect(() => {
    if (!view.current) return;
    view.current.term.options.fontSize = fontSize;
    view.current.refit();
  }, [fontSize]);

  // 한 번 마운트하면 한 화면. 초기화는 부모가 key를 바꿔 새로 그린다.
  useEffect(() => {
    const el = host.current;
    if (!el) return;
    const css = getComputedStyle(document.documentElement);
    const v = (name: string) => css.getPropertyValue(name).trim();
    const term = new XTerm({
      fontFamily: `HoodHangul, HoodBox, ${v("--font-mono") || "monospace"}`,
      fontSize,
      cursorBlink: true,
      screenReaderMode: true,
      scrollback: 10_000,
      // Option을 Alt로 보낸다(Option+B/F/D 단어 이동·삭제).
      macOptionIsMeta: true,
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
    // 붙여넣은 글을 친 글과 구별한다. 그래야 여러 줄을 Enter 전에 실행하지 않는다.
    term.write("\x1b[?2004h");
    term.focus();
    // Tab은 완성에 쓰고, 키보드 사용자가 터미널 밖으로 나가는 길은 Esc(다음)와 Shift+Tab(이전)이다.
    term.attachCustomKeyEventHandler((e) => {
      if (e.key !== "Tab" && e.key !== "Escape") return true;
      if (e.key === "Tab" && e.shiftKey) return false;
      // 한글 조합 중의 키는 입력기 몫이다. Tab이 포커스를 옮겨 조합을 끊지 않게만 한다.
      const composing = e.isComposing || e.keyCode === 229;
      if (composing && e.key === "Escape") return false;
      e.preventDefault();
      if (composing || e.type !== "keydown") return false;
      e.stopPropagation();
      if (e.key === "Escape") focusAfter(el);
      else if (app) app.key("\t");
      else void complete();
      return false;
    });

    let disposed = false;
    let busy = false;
    // 떠 있는 전체 화면 프로그램. 있으면 키는 모두 여기로 간다.
    let app: FullScreen | null = null;
    let current = paintPrompt(prompt);
    const past = log.reduce<string[]>((all, e) => remember(all, e.line, e.prompt === "> "), []);
    let editor = { ...emptyEditor, past, at: past.length };

    // 입력 중인 줄은 xterm이 다시 접어 주지 않는다. 지우고 크기를 바꾼 뒤 새로 그린다.
    let refitting = false;
    const refit = () => {
      if (refitting) return;
      const size = fit.proposeDimensions();
      if (!size || (size.cols === term.cols && size.rows === term.rows)) return;
      if (app) {
        fit.fit();
        return app.draw();
      }
      if (busy || !(editor.line || editor.search)) return fit.fit();
      refitting = true;
      term.write(erase(editor, current, term.cols), () => {
        refitting = false;
        if (disposed) return;
        fit.fit();
        term.write(repaint(editor, current, term.cols));
      });
    };
    view.current = { term, refit };

    // 시작·클리어 연출. 끝나기 전에는 입력을 받지 않고, 아무 키나 누르면 남은 것을 한 번에 쓴다.
    let steps: Step[] = [];
    let ended: (() => void) | undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const stopWaiting = () => {
      clearTimeout(timer);
      window.removeEventListener("keydown", skip, true);
    };
    const flush = () => {
      term.write(steps.map(([, text]) => text).join(""));
      steps = [];
    };
    const finish = () => {
      stopWaiting();
      flush();
      const done = ended;
      ended = undefined;
      done?.();
    };
    const skip = (e: KeyboardEvent) => {
      // 명령을 보낸 Enter를 누르고 있는 것은 건너뛰기가 아니다.
      if (e.repeat) return;
      // 건너뛰는 키가 터미널에 입력되지 않게 한다. 확대 같은 단축키는 그대로 둔다.
      if (!e.metaKey && e.target instanceof Node && el.contains(e.target)) {
        e.preventDefault();
        e.stopPropagation();
      }
      finish();
    };
    const next = () => {
      const step = steps[0];
      if (!step) {
        // 남은 일이 있으면(클리어) 잠시 두었다가 부른다. 그동안에도 키로 건너뛸 수 있다.
        if (ended) timer = setTimeout(finish, CLEARED_MS);
        else stopWaiting();
        return;
      }
      timer = setTimeout(() => {
        term.write(step[1]);
        steps = steps.slice(1);
        next();
      }, step[0]);
    };
    const play = (list: Step[], done?: () => void) => {
      steps = list;
      ended = done;
      window.addEventListener("keydown", skip, true);
      if (window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) flush();
      next();
    };

    if (resumed) {
      for (const e of log) {
        term.write(`${paintPrompt(e.prompt)}${toTerminal(e.line)}\r\n`);
        term.write(`${e.clear ? CLEAR : ""}${toTerminal(columns(e.output, term.cols))}`);
      }
      term.write(current);
    } else {
      play(introSteps(term.cols, stage, title, current));
    }

    // 한글은 어느 길로 오든 명령 줄에 넣지 않는다. macOS 웹뷰의 한글 입력기는 composition 이벤트 없이
    // input만 내기도 해서(screenReaderMode의 xterm은 이를 버린다) 여기서 직접 알아챈다.
    // 조합 글자가 커서 위에 겹쳐 보이지 않게 compositionupdate는 xterm에 넘기지 않는다.
    const hangul = (e: Event) => {
      if (!HANGUL.test((e as InputEvent).data ?? "")) return;
      if (e.type === "compositionupdate") e.stopPropagation();
      warnHangul();
    };
    el.addEventListener("input", hangul, true);
    el.addEventListener("compositionupdate", hangul, true);

    const complete = async () => {
      if (busy || steps.length || ended) return;
      // 검색 중의 Tab은 찾은 줄을 받아들인 뒤 완성한다.
      if (editor.search) {
        const r = feed(editor, "\x1b", current, term.cols);
        editor = r.editor;
        term.write(r.output);
      }
      const asked = editor;
      let c;
      try {
        // 여러 줄이면 커서가 있는 줄만 완성한다.
        c = await missionComplete(asked.line.slice(0, asked.cursor).split("\n").pop()!);
      } catch {
        return;
      }
      // 기다리는 동안 더 쳤으면 버린다.
      if (disposed || editor !== asked) return;
      if (c.insert) {
        const r = feed(editor, c.insert, current, term.cols);
        editor = r.editor;
        term.write(r.output);
      }
      if (c.options.length) {
        term.write(
          `${toEnd(editor, current, term.cols)}\r\n${c.options.join("  ")}\r\n${repaint(editor, current, term.cols)}`,
        );
      }
    };

    /** 화면들을 차례로 연다. nano 저장으로 클리어하면 그 연출은 닫은 뒤에 한다. */
    const showScreens = async (screens: Screen[]) => {
      let cleared: TerminalReply["cleared"];
      const save = async (name: string, text: string) => {
        const out = await latest.current(saveLine(name, text));
        cleared = out.cleared ?? cleared;
        return out.failed ? out.output.trim() : null;
      };
      for (const screen of screens) {
        if (disposed) break;
        await new Promise<void>((done) => {
          app = openScreen(term, screen, save, () => {
            app = null;
            done();
          });
        });
      }
      return cleared;
    };

    /** Enter로 받은 버퍼를 위에서부터 한 줄씩 실행한다. 사이에는 bash처럼 프롬프트 없이 출력만 낸다. */
    const execute = async (lines: string[], record: boolean) => {
      let cleared: TerminalReply["cleared"];
      for (const [i, line] of lines.entries()) {
        // 앞 줄의 결과가 화면(React 상태)에 반영된 뒤에 다음 줄을 실행한다.
        if (i) await new Promise((next) => setTimeout(next));
        if (disposed) return;
        if (record) {
          const past = remember(editor.past, line, current === "> ");
          editor = { ...editor, past, at: past.length };
        }
        let out: TerminalReply;
        try {
          out = await latest.current(line);
        } catch {
          out = { output: "", clear: false };
        }
        if (out.screens?.length) {
          const saved = await showScreens(out.screens);
          cleared ??= saved;
        }
        cleared ??= out.cleared;
        if (disposed) return;
        if (out.clear) term.write(CLEAR);
        if (out.output) term.write(toTerminal(columns(out.output, term.cols)));
        current = out.prompt ? paintPrompt(out.prompt) : current;
        if (out.gameOver) break;
      }
      if (cleared) play(clearSteps(stage, title, cleared.quip, current), cleared.done);
      else term.write(current);
    };

    const data = term.onData(async (input) => {
      // 조합 완료·붙여넣기가 여기로 온다.
      if (HANGUL.test(input)) return warnHangul();
      if (app) return app.key(input.replace(PASTE, ""));
      if (busy || steps.length || ended) return;
      const r = feed(editor, input, current, term.cols);
      editor = r.editor;
      term.write(r.output);
      // 이어 치는 중(`> `)의 Ctrl+C는 엔진에도 알려서 치던 명령을 버린다.
      const cancel = r.action === "interrupt" && current === "> ";
      if (r.action === "interrupt" && !cancel) {
        term.write(current);
      } else if (r.action === "clear") {
        term.write(CLEAR + repaint(editor, current, term.cols));
      } else if (r.action === "submit" || cancel) {
        const lines = cancel ? ["\x03"] : r.line.split("\n");
        const pasted = lines.length > 1;
        // 끝의 줄바꿈은 빈 줄이 아니다.
        if (pasted && !lines[lines.length - 1]) lines.pop();
        busy = true;
        await execute(lines, pasted);
        busy = false;
      }
    });

    const resize = new ResizeObserver(refit);
    resize.observe(el);
    return () => {
      disposed = true;
      stopWaiting();
      el.removeEventListener("input", hangul, true);
      el.removeEventListener("compositionupdate", hangul, true);
      view.current = null;
      resize.disconnect();
      data.dispose();
      term.dispose();
    };
    // stage·title·log·prompt·fontSize는 마운트 때 값만 쓴다(글꼴 크기는 위 effect가 바꾼다).
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // 여백은 바깥에 둔다. FitAddon이 안쪽 상자 높이로 줄 수를 세므로 마지막 줄이 잘리지 않는다.
  return (
    <div role="group" aria-label={label} className="relative h-full w-full bg-bg py-2 pr-1 pl-3">
      <div ref={host} className="h-full w-full overflow-hidden" />
      {/* 오른쪽 위: 왼쪽에서 시작하는 명령 줄을 가리지 않는다. */}
      <div role="status" className="pointer-events-none absolute top-2 right-3 z-10 max-w-[80%]">
        {toast && (
          <p className="m-0 rounded-md border border-border border-l-[3px] border-l-accent bg-panel px-3 py-2 text-lg text-primary">
            {toast.text}
          </p>
        )}
      </div>
    </div>
  );
}
