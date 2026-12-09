import { Check } from "lucide-react";
import { Link } from "react-router";
import { ko } from "@/i18n/ko";
import type { Lesson } from "@/lib/api";
import { cn } from "@/lib/utils";

/**
 * 레슨 단계 목록. 완료는 체크, 다음 차례(`nextId`)는 진홍 테두리, 나머지는 번호.
 * 잠긴 레슨은 없다: 모두 열려 있다. `activeId`는 지금 읽는 레슨(aria-current).
 */
export function LessonSteps({
  lessons,
  done,
  activeId,
  nextId,
  compact,
}: {
  lessons: Lesson[];
  done: Set<string>;
  activeId?: string;
  nextId?: string;
  compact?: boolean;
}) {
  return (
    <ol>
      {lessons.map((l, i) => {
        const isDone = done.has(l.id);
        const isNext = l.id === nextId;
        return (
          <li key={l.id} className="relative">
            {/* 단계를 잇는 세로선 */}
            {i < lessons.length - 1 && (
              <span
                aria-hidden
                className={cn(
                  "absolute left-[1.3125rem] top-1/2 h-full w-px",
                  isDone ? "bg-success/60" : "bg-border",
                )}
              />
            )}
            <Link
              to={`/learning/${l.id}`}
              aria-current={l.id === activeId ? "page" : undefined}
              className={cn(
                "flex items-center gap-3 rounded-md px-2 hover:bg-raised",
                compact ? "py-1.5" : "py-2.5",
                l.id === activeId && "bg-raised shadow-[inset_2px_0_0_var(--accent)]",
              )}
            >
              <span
                aria-hidden
                className={cn(
                  "z-[1] flex size-[1.625rem] shrink-0 items-center justify-center rounded-full border text-[0.75rem] font-semibold",
                  isDone && "border-success bg-panel text-success",
                  !isDone &&
                    (isNext || l.id === activeId) &&
                    "border-accent bg-accent-solid text-white",
                  !isDone && !isNext && l.id !== activeId && "border-control bg-panel text-muted",
                )}
              >
                {isDone ? <Check className="size-3.5" /> : i + 1}
              </span>
              <span
                className={cn(
                  "flex-1",
                  l.id === activeId ? "font-semibold text-primary" : "text-secondary",
                )}
              >
                {l.title}
              </span>
              {isDone && <span className="text-success">{ko.lesson.done}</span>}
              {isNext && !isDone && l.id !== activeId && (
                <span className="rounded-full border border-accent px-2 text-[0.75rem] text-accent-hover">
                  {ko.learning.stepNext}
                </span>
              )}
              {!compact && <span className="text-muted">{ko.common.minutes(l.minutes)}</span>}
            </Link>
          </li>
        );
      })}
    </ol>
  );
}
