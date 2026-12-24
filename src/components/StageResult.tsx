import { Check } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import type { MissionResult } from "@/lib/api";
import { cn } from "@/lib/utils";

/** 넘칠 때만 Tab으로 들어가 방향키로 스크롤할 수 있게 한다. toEnd: 마지막 줄이 보이게 시작한다. */
function useScrollable<T extends HTMLElement>(toEnd = false) {
  const ref = useRef<T>(null);
  const [overflows, setOverflows] = useState(false);
  useEffect(() => {
    const el = ref.current!;
    if (toEnd) el.scrollTop = el.scrollHeight;
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(() => setOverflows(el.scrollHeight > el.clientHeight));
    observer.observe(el);
    return () => observer.disconnect();
  }, [toEnd]);
  return { ref, tabIndex: overflows ? 0 : undefined };
}

/** 한 목표의 명령 칸. mine: 내가 친 명령(마지막 줄이 목표를 깬 줄). */
function Commands({ label, lines, mine }: { label: string; lines: string[]; mine?: boolean }) {
  const scroll = useScrollable<HTMLOListElement>(mine);
  return (
    <ol
      {...scroll}
      aria-label={label}
      // 5줄까지만 보이고 넘치면 이 칸 안에서 스크롤한다.
      className={cn(
        "command-box max-h-[6.375rem] flex-1 overflow-y-auto rounded-md px-3 py-1.5 font-mono text-[0.75rem] leading-[1.125rem] select-text",
        mine ? "bg-raised" : "bg-raised/45",
      )}
    >
      {lines.map((line, i) => (
        <li key={i} className="flex gap-2">
          {/* 프롬프트 표시는 CSS로만 그려 복사와 화면 읽기에 끼지 않는다. */}
          <span
            aria-hidden
            className="w-[1ch] shrink-0 text-muted select-none before:content-['$']"
          />
          <code className="min-w-0 flex-1 wrap-anywhere whitespace-pre-wrap">{line}</code>
          {/* 두 칸의 줄바꿈 위치가 같도록 ✓ 자리는 늘 비워 둔다. */}
          <span className="w-3.5 shrink-0 self-end">
            {mine && i === lines.length - 1 && (
              <Check
                role="img"
                aria-label={ko.mission.resultHit}
                className="size-3.5 text-success"
              />
            )}
          </span>
        </li>
      ))}
      {!lines.length && <li className="font-sans text-muted">{ko.mission.resultNoCommand}</li>}
    </ol>
  );
}

/** 스테이지 결과 창: 목표마다 왼쪽은 내가 친 명령, 오른쪽은 모범 답안. 버튼으로만 닫는다. */
export function StageResult({
  result,
  goals,
  stage,
  hints,
  onNext,
  onClose,
}: {
  result: MissionResult;
  goals: { text: string }[];
  stage: number;
  hints: number;
  /** 다음 스테이지가 없으면 비운다. */
  onNext?: () => void;
  onClose: () => void;
}) {
  const body = useScrollable<HTMLDivElement>();
  return (
    <dialog
      ref={(el) => {
        if (!el || el.open) return;
        el.showModal();
        // 첫 버튼이 포커스를 받아 Enter의 기본이 된다. 스크롤 칸이 가로채지 않게 직접 옮긴다.
        el.querySelector("button")?.focus();
      }}
      aria-labelledby="stage-clear"
      // 제목 줄과 버튼 줄은 고정, 가운데만 스크롤한다. 폭이 좁으면(@container) 두 칸이 위아래로 쌓인다.
      className="@container m-auto w-[54rem] flex-col overflow-hidden rounded-lg border border-accent bg-panel p-0 text-primary break-keep open:flex backdrop:bg-bg/60"
      onKeyDown={(e) => e.key === "Escape" && e.preventDefault()}
      onCancel={(e) => e.preventDefault()}
    >
      <div className="flex shrink-0 flex-wrap items-baseline gap-x-4 gap-y-1 px-5 pt-4 pb-3">
        <h2 id="stage-clear" className="mr-auto text-[1.125rem] font-bold text-accent-hover">
          {ko.mission.resultTitle(stage)}
        </h2>
        <dl className="flex gap-x-4">
          {[
            [ko.mission.resultTime, ko.mission.duration(result.secs)],
            [ko.mission.resultHints, ko.mission.hintCount(hints)],
          ].map(([term, value]) => (
            <div key={term} className="flex gap-1.5">
              <dt className="text-muted">{term}</dt>
              <dd>{value}</dd>
            </div>
          ))}
        </dl>
      </div>

      {/* 칸마다 이름(aria-label)이 있어 화면 읽기에는 숨긴다. */}
      <div aria-hidden className="hidden shrink-0 grid-cols-2 gap-3 px-5 pb-2 @min-[40rem]:grid">
        <p className="font-semibold">
          {ko.mission.resultCommands}
          <span className="ml-2 text-[0.75rem] font-normal text-muted">
            {ko.mission.resultHitNote}
          </span>
        </p>
        <p className="font-semibold">{ko.mission.resultAnswer}</p>
      </div>

      <div {...body} className="min-h-0 overflow-y-auto px-5">
        {result.sections.map((s) => {
          const number = s.goals.map((i) => i + 1).join("·");
          return (
            <section key={number} className="mb-4 last:mb-0">
              <h3 className="mb-1.5 flex items-baseline gap-2 font-semibold">
                <span className="shrink-0 font-mono text-muted">{number}</span>
                <span className="min-w-0">
                  {s.goals.map((i) => (
                    <span key={i} className="block">
                      {goals[i]?.text}
                    </span>
                  ))}
                </span>
                {s.nth !== null && (
                  <span className="ml-auto shrink-0 text-[0.75rem] font-normal text-muted">
                    {ko.mission.resultNth(s.nth)}
                  </span>
                )}
              </h3>
              <div className="grid gap-x-3 gap-y-2 @min-[40rem]:grid-cols-2">
                {(
                  [
                    [ko.mission.resultCommands, s.commands, true],
                    [ko.mission.resultAnswer, s.answer, false],
                  ] as const
                ).map(([title, lines, mine]) => (
                  <div key={title} className="flex min-w-0 flex-col">
                    <p aria-hidden className="mb-1 text-[0.75rem] text-muted @min-[40rem]:hidden">
                      {title}
                    </p>
                    <Commands
                      label={`${ko.mission.resultGoal(number)} ${title}`}
                      lines={lines}
                      mine={mine}
                    />
                  </div>
                ))}
              </div>
            </section>
          );
        })}
      </div>

      {result.saveFailed && (
        <p role="alert" className="shrink-0 px-5 pt-3 text-danger">
          {ko.mission.saveError}
        </p>
      )}
      <div className="flex shrink-0 flex-row-reverse gap-2 px-5 py-4">
        {onNext && <Button onClick={onNext}>{ko.mission.nextStage}</Button>}
        <Button variant="ghost" onClick={onClose}>
          {ko.mission.close}
        </Button>
      </div>
    </dialog>
  );
}
