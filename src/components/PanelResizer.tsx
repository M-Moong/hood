import { useEffect, useState, type RefObject } from "react";
import { ko } from "@/i18n/ko";
import { cn } from "@/lib/utils";

const MISSION_KEY = "hood.missionPanelWidth";
const STEP = 16;

/** 저장소를 못 쓰면 기본 폭(null)으로 동작한다. */
function load(key: string): number | null {
  try {
    const n = Number(localStorage.getItem(key));
    return Number.isFinite(n) && n > 0 ? n : null;
  } catch {
    return null;
  }
}

export function usePanelWidth(key = MISSION_KEY) {
  const [width, setWidth] = useState(() => load(key));
  const save = (w: number) => {
    setWidth(w);
    try {
      localStorage.setItem(key, String(w));
    } catch {
      // 기억만 못 할 뿐 조절은 된다.
    }
  };
  return [width, save] as const;
}

/**
 * 각 화면 CSS의 min-w·max-w와 같은 값(px).
 * 미션: min(32rem, 남는 폭 - 터미널 최소 폭) ~ min(60%, 48rem, 남는 폭 - 터미널 최소 폭). 터미널 최소 폭은 index.css의 --term-min(60열).
 * 도감(right): 33rem(ls -l 한 줄이 접히지 않는 본문 폭. 창이 좁으면 카드 열 13rem을 남기고 줄어든다) ~ min(52rem, 남는 폭 - 카드 두 열 24rem).
 */
function limits(panel: HTMLElement, right: boolean) {
  const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
  const total = panel.parentElement?.clientWidth ?? 0;
  if (!right) {
    const term = 60 * 0.62 * Math.max(15, rem) + 3 * rem;
    // 최소 폭 = ls -l 한 줄이 보이는 32rem(index.css --ls-panel). 터미널 60열이 먼저라 남는 폭이 모자라면 그만큼 줄어든다.
    const min = Math.max(17 * rem, Math.min(32 * rem, total - term));
    return { min, max: Math.max(min, Math.min(total * 0.6, 48 * rem, total - term)) };
  }
  const min = Math.min(33 * rem, Math.max(17 * rem, total - 13 * rem));
  return { min, max: Math.max(min, Math.min(total - 24 * rem, 52 * rem)) };
}

/** 칸 경계선. 끌거나 ←/→/Home/End로 폭을 바꾼다. right: 칸이 경계선 오른쪽에 있다(도감 본문). */
export function PanelResizer({
  panel,
  onResize,
  right = false,
}: {
  panel: RefObject<HTMLElement | null>;
  onResize: (width: number) => void;
  right?: boolean;
}) {
  const [aria, setAria] = useState({ now: 0, min: 0, max: 0 });

  useEffect(() => {
    const el = panel.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(() => {
      const { min, max } = limits(el, right);
      setAria({ now: Math.round(el.offsetWidth), min: Math.round(min), max: Math.round(max) });
    });
    observer.observe(el);
    // 기억한 폭은 창이 바뀌어도 그대로일 수 있어, 최댓값은 부모 크기를 따라간다.
    if (el.parentElement) observer.observe(el.parentElement);
    return () => observer.disconnect();
  }, [panel, right]);

  const resize = (width: number) => {
    const { min, max } = limits(panel.current!, right);
    onResize(Math.round(Math.max(min, Math.min(width, max))));
  };

  return (
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label={right ? ko.codex.resize : ko.mission.resize}
      aria-valuenow={aria.now}
      aria-valuemin={aria.min}
      aria-valuemax={aria.max}
      tabIndex={0}
      className={cn(
        "relative z-10 -mx-[3px] w-1.5 shrink-0 cursor-col-resize touch-none hover:bg-accent focus-visible:bg-accent active:bg-accent",
        !right && "hidden @min-[56rem]:block",
      )}
      onPointerDown={(e) => {
        if (e.button !== 0) return;
        e.preventDefault(); // 끄는 동안 글자가 선택되지 않게.
        e.currentTarget.focus();
        // 창 전체에서 받아 경계선을 벗어나도 계속 끌린다.
        const move = (ev: PointerEvent) => {
          const box = panel.current!.getBoundingClientRect();
          resize(right ? box.right - ev.clientX : ev.clientX - box.left);
        };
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
        const step = right ? -STEP : STEP;
        const to = { ArrowLeft: now - step, ArrowRight: now + step, Home: 0, End: Infinity }[e.key];
        if (to === undefined) return;
        e.preventDefault();
        resize(to);
      }}
    />
  );
}
