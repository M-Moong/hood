import { useRef, useState, type ReactNode } from "react";
import { ko } from "@/i18n/ko";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import "./terminalWindow.css";

interface Props {
  lab: string;
  maximized: boolean;
  onMaximize: (on: boolean) => void;
  /** 실습 종료를 확인했을 때. */
  onEnd: () => void;
  children: ReactNode;
}

const lights = {
  close: "bg-[var(--light-close)]",
  min: "bg-[var(--light-min)]",
  max: "bg-[var(--light-max)]",
};

/** macOS 터미널 창처럼 보이는 틀. 빨강=실습 종료(확인), 노랑=접기, 초록=크게 보기(Esc로 복귀). */
export function TerminalWindow({ lab, maximized, onMaximize, onEnd, children }: Props) {
  const [collapsed, setCollapsed] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const closeBtn = useRef<HTMLButtonElement>(null);
  const cancel = () => {
    setConfirming(false);
    requestAnimationFrame(() => closeBtn.current?.focus());
  };

  return (
    <>
      {maximized && <div aria-hidden className="fixed inset-0 z-40 bg-black/70" />}
      <div
        role="group"
        aria-label={ko.practice.window.title(lab)}
        className={cn(
          "term-window flex flex-col overflow-hidden rounded-lg border border-control bg-bg shadow-xl",
          maximized ? "fixed inset-4 z-50" : collapsed ? "" : "h-[28rem]",
        )}
        onKeyDown={(e) => {
          if (e.key !== "Escape") return;
          if (confirming) cancel();
          else if (maximized) onMaximize(false);
          else return;
          e.stopPropagation();
        }}
      >
        <div className="flex h-9 shrink-0 items-center gap-2 border-b border-border bg-raised px-3">
          <div className="flex items-center gap-2">
            <button
              ref={closeBtn}
              type="button"
              aria-label={ko.practice.window.close}
              title={ko.practice.window.close}
              data-glyph="×"
              className={cn("term-light", lights.close)}
              onClick={() => setConfirming(true)}
            />
            <button
              type="button"
              aria-label={collapsed ? ko.practice.window.restore : ko.practice.window.minimize}
              title={collapsed ? ko.practice.window.restore : ko.practice.window.minimize}
              aria-expanded={!collapsed}
              data-glyph="–"
              className={cn("term-light", lights.min)}
              onClick={() => {
                setCollapsed((c) => !c);
                onMaximize(false);
              }}
            />
            <button
              type="button"
              aria-label={maximized ? ko.practice.window.unmaximize : ko.practice.window.maximize}
              title={maximized ? ko.practice.window.unmaximize : ko.practice.window.maximize}
              aria-pressed={maximized}
              data-glyph="+"
              className={cn("term-light", lights.max)}
              onClick={() => {
                setCollapsed(false);
                onMaximize(!maximized);
              }}
            />
          </div>
          <span className="min-w-0 flex-1 truncate text-center text-[0.75rem] text-secondary select-none">
            {ko.practice.window.title(lab)}
          </span>
          {/* 왼쪽 버튼 묶음과 같은 폭을 비워 제목이 가운데 오게 한다. */}
          <span aria-hidden className="w-[52px]" />
        </div>
        {confirming && (
          <div
            role="alertdialog"
            aria-label={ko.practice.window.close}
            className="border-b border-danger bg-panel p-3"
          >
            <p className="mb-2">{ko.practice.window.endConfirm}</p>
            <div className="flex gap-2">
              <Button variant="ghost" autoFocus onClick={cancel}>
                {ko.practice.cancel}
              </Button>
              <Button onClick={onEnd}>{ko.practice.window.endDo}</Button>
            </div>
          </div>
        )}
        <div className={cn("min-h-0 flex-1", collapsed && "hidden")}>{children}</div>
      </div>
    </>
  );
}
