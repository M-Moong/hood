import { useEffect, useState, type RefObject } from "react";
import { ko } from "@/i18n/ko";

const KEY = "hood.missionPanelWidth";
const STEP = 16;

/** 저장소를 못 쓰면 기본 폭(null)으로 동작한다. */
function load(): number | null {
  try {
    const n = Number(localStorage.getItem(KEY));
    return Number.isFinite(n) && n > 0 ? n : null;
  } catch {
    return null;
  }
}

export function usePanelWidth() {
  const [width, setWidth] = useState(load);
  const save = (w: number) => {
    setWidth(w);
    try {
      localStorage.setItem(KEY, String(w));
    } catch {
      // 기억만 못 할 뿐 조절은 된다.
    }
  };
  return [width, save] as const;
}

/** CSS의 min-w-[17rem]·max-w-[min(60%,48rem)]과 같은 값(px). */
function limits(panel: HTMLElement) {
  const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
  const total = panel.parentElement?.clientWidth ?? 0;
  return { min: 17 * rem, max: Math.min(total * 0.6, 48 * rem) };
}

/** 미션 칸 오른쪽 경계선. 끌거나 ←/→/Home/End로 폭을 바꾼다. */
export function PanelResizer({
  panel,
  onResize,
}: {
  panel: RefObject<HTMLElement | null>;
  onResize: (width: number) => void;
}) {
  const [aria, setAria] = useState({ now: 0, min: 0, max: 0 });

  useEffect(() => {
    const el = panel.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(() => {
      const { min, max } = limits(el);
      setAria({ now: Math.round(el.offsetWidth), min: Math.round(min), max: Math.round(max) });
    });
    observer.observe(el);
    return () => observer.disconnect();
  }, [panel]);

  const resize = (width: number) => {
    const { min, max } = limits(panel.current!);
    onResize(Math.round(Math.max(min, Math.min(width, max))));
  };

  return (
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label={ko.mission.resize}
      aria-valuenow={aria.now}
      aria-valuemin={aria.min}
      aria-valuemax={aria.max}
      tabIndex={0}
      className="relative z-10 -mx-[3px] hidden w-1.5 shrink-0 cursor-col-resize touch-none hover:bg-accent focus-visible:bg-accent active:bg-accent @min-[46rem]:block"
      onPointerDown={(e) => {
        if (e.button !== 0) return;
        e.preventDefault(); // 끄는 동안 글자가 선택되지 않게.
        e.currentTarget.focus();
        // 창 전체에서 받아 경계선을 벗어나도 계속 끌린다.
        const move = (ev: PointerEvent) =>
          resize(ev.clientX - panel.current!.getBoundingClientRect().left);
        const up = () => {
          window.removeEventListener("pointermove", move);
          window.removeEventListener("pointerup", up);
          window.removeEventListener("pointercancel", up);
        };
        window.addEventListener("pointermove", move);
        window.addEventListener("pointerup", up);
        window.addEventListener("pointercancel", up);
      }}
      onKeyDown={(e) => {
        const now = panel.current!.offsetWidth;
        const to = { ArrowLeft: now - STEP, ArrowRight: now + STEP, Home: 0, End: Infinity }[e.key];
        if (to === undefined) return;
        e.preventDefault();
        resize(to);
      }}
    />
  );
}
