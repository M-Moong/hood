import { Check, X } from "lucide-react";
import { useState } from "react";
import { Command, mono } from "@/components/Command";
import { ko } from "@/i18n/ko";
import { cn } from "@/lib/utils";
// 문제와 정답. crates/core-content/tests/home_guide.rs가 실습 엔진과 대조한다.
import daily from "@/pages/daily.json";

const KEY = "hood.daily";

/** 컴퓨터(현지) 날짜의 일련번호. 자정에 1씩 는다. */
const dayNumber = (date: Date) =>
  Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()) / 864e5;

/** 오늘 이 문제에 고른 보기. 없거나 읽지 못하면 null. */
function load(day: number, command: string): number | null {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "null");
    return saved?.day === day && saved.command === command && [0, 1, 2].includes(saved.pick)
      ? saved.pick
      : null;
  } catch {
    return null;
  }
}

/** 오늘의 한 문제: 날짜마다 하나, 고르면 바로 정답과 이유. 점수·출석은 없다. */
export function DailyQuiz() {
  const [day] = useState(() => dayNumber(new Date()));
  const q = daily.questions[day % daily.questions.length]!;
  const [pick, setPick] = useState(() => load(day, q.command));
  const shown = q.show ? daily.shown[q.show as keyof typeof daily.shown] : null;

  const choose = (i: number) => {
    if (pick !== null) return;
    setPick(i);
    try {
      localStorage.setItem(KEY, JSON.stringify({ day, command: q.command, pick: i }));
    } catch {
      // 기억만 못 할 뿐 문제는 풀린다.
    }
  };

  return (
    <section
      aria-labelledby="home-daily"
      className="grid gap-x-8 gap-y-3 rounded-lg border border-accent/40 border-l-4 border-l-accent bg-panel p-5 @3xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]"
    >
      <div className="min-w-0">
        <h2 id="home-daily" className="mb-2 text-[1rem] font-semibold">
          {ko.home.daily.title}
        </h2>
        {shown && (
          <div className="mb-2">
            <Command>{q.show!}</Command>
            <pre className={cn(mono, "text-muted")}>{shown}</pre>
          </div>
        )}
        <Command>{q.command}</Command>
      </div>
      <div className="min-w-0">
        <p className="mb-2 text-secondary">{ko.home.daily.ask}</p>
        <ul className="flex flex-wrap items-stretch gap-2">
          {q.choices.map((choice, i) => {
            const right = pick !== null && i === q.answer;
            const wrong = pick === i && i !== q.answer;
            return (
              <li key={choice} className="flex min-w-24 flex-1">
                <button
                  type="button"
                  // disabled는 키보드 초점을 잃게 해서 aria-disabled를 쓴다.
                  aria-disabled={pick !== null}
                  aria-pressed={pick === i}
                  onClick={() => choose(i)}
                  className={cn(
                    "flex w-full items-center justify-center gap-2 rounded-md border px-3 py-2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent",
                    pick === null && "border-control hover:bg-raised",
                    pick !== null && !right && !wrong && "border-border text-muted",
                    right && "border-success bg-success/10",
                    wrong && "border-danger bg-danger/10",
                  )}
                >
                  {right && (
                    <Check aria-label={ko.home.daily.right} className="size-4 text-success" />
                  )}
                  {wrong && <X aria-label={ko.home.daily.wrong} className="size-4 text-danger" />}
                  <code className={cn(mono, "text-left")}>{choice}</code>
                </button>
              </li>
            );
          })}
        </ul>
        <p role="status" className="mt-2 break-keep empty:hidden">
          {pick !== null && (
            <>
              <span
                className={cn(
                  "mr-2 font-semibold",
                  pick === q.answer ? "text-success" : "text-danger",
                )}
              >
                {pick === q.answer ? ko.home.daily.right : ko.home.daily.wrong}
              </span>
              <span className="text-secondary">{q.why}</span>
            </>
          )}
        </p>
      </div>
    </section>
  );
}
