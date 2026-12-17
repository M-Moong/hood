import { ArrowDown, ArrowLeft, ArrowRight } from "lucide-react";
import type { ReactNode } from "react";
import { Command, mono } from "@/components/Command";
import { DailyQuiz } from "@/components/DailyQuiz";
import { Figure } from "@/components/Figure";
import { ko } from "@/i18n/ko";
import { rank, useMissions } from "@/lib/missions";
import { cn } from "@/lib/utils";
// 예시 명령과 출력. crates/core-content/tests/home_guide.rs가 실습 엔진과 대조한다.
import guide from "./guide.json";

const { steps } = ko.home;

/** 랜딩: Hood가 무엇이고, 무엇을 기르고, 어떤 명령을 쓸 수 있는지 한 문서로. */
export function Home() {
  const { data } = useMissions();
  return (
    <div className="@container mx-auto grid w-full max-w-[68rem] gap-8 pb-2">
      <div className="flex flex-wrap items-center gap-4">
        <img src="/hoodman-icon.svg" alt="HoodMan" className="size-20 shrink-0" />
        <div className="min-w-0 flex-1 basis-64 break-keep">
          <h1 className="text-[1.5rem] leading-snug font-semibold">{ko.home.tagline}</h1>
          <p className="mt-1 text-secondary">
            <span className="mr-2 text-[0.75rem] font-semibold text-danger">HoodMan</span>
            {/* 진행도를 읽기 전에는 비워 둔다(처음 사용자 대사가 번쩍이지 않게). */}
            {data && ko.home.hoodman[rank(data)]}
          </p>
        </div>
      </div>

      <DailyQuiz />

      <section aria-labelledby="home-skills">
        <h2 id="home-skills" className="mb-5 text-[1rem] font-semibold">
          {ko.home.skills}
        </h2>
        <ol>
          <Step n={1} {...steps.terminal}>
            <Permission />
          </Step>
          <Step n={2} {...steps.logs}>
            <Ranking />
          </Step>
          <Step n={3} {...steps.web}>
            <Exchange />
          </Step>
          <Step n={4} {...steps.sql}>
            <Injection />
          </Step>
        </ol>
      </section>

      <section aria-labelledby="home-commands" className="border-t border-border pt-6">
        <h2 id="home-commands" className="text-[1rem] font-semibold">
          {ko.home.commands}
        </h2>
        <p className="mt-0.5 mb-4 text-muted break-keep">{ko.home.commandsNote}</p>
        <div className="columns-[18rem] gap-8">
          {ko.home.commandGroups.map((group) => (
            <div key={group.title} className="mb-5 break-inside-avoid">
              <h3 className="flex flex-wrap items-baseline justify-between gap-x-2 border-b border-border pb-1 font-semibold">
                {group.title}
                {"only" in group && (
                  <span className="text-[0.75rem] font-normal text-warning">{group.only}</span>
                )}
              </h3>
              <dl className="mt-2 grid gap-1.5">
                {group.rows.map(([command, meaning]) => (
                  <div key={command} className="flex flex-wrap items-baseline gap-x-2">
                    <dt>
                      <code className="font-mono text-[0.8125rem] text-danger">{command}</code>
                    </dt>
                    <dd className="text-[0.75rem] text-secondary break-keep">{meaning}</dd>
                  </div>
                ))}
              </dl>
            </div>
          ))}
        </div>
      </section>

      <p className="text-muted break-keep">{ko.home.safety}</p>
    </div>
  );
}

/** 흐름의 한 칸: 번호 마디와 세로선, 왼쪽에 제목과 두 문장, 오른쪽에 보는 것. */
function Step({
  n,
  title,
  text,
  story,
  children,
}: {
  n: number;
  title: string;
  text: string;
  story: { year: number; text: string; source: string };
  children: ReactNode;
}) {
  return (
    <li className="group relative grid gap-4 pb-12 pl-12 last:pb-2 @3xl:grid-cols-[18rem_minmax(0,1fr)] @3xl:gap-8">
      <span
        aria-hidden
        className="absolute top-0 left-0 grid size-8 place-items-center rounded-full border-2 border-accent font-mono font-semibold"
      >
        {n}
      </span>
      <span
        aria-hidden
        className="absolute top-9 bottom-1 left-[0.9375rem] w-0.5 bg-border group-last:hidden"
      />
      <div className="break-keep">
        <h3 className="text-[1.0625rem] leading-snug font-semibold text-balance">{title}</h3>
        <p className="mt-2 text-secondary">{text}</p>
        {/* 이 기술과 맞닿은 실제 사건. 출처는 docs/HOME_STORIES.md. */}
        <div className="mt-4 border-t border-border pt-3 text-[0.8125rem]">
          <h4 className="font-mono font-semibold text-warning">{ko.home.story(story.year)}</h4>
          <p className="mt-1 text-secondary">{story.text}</p>
          <p className="mt-1 text-[0.75rem] text-muted">{ko.home.storySource(story.source)}</p>
        </div>
      </div>
      <div className="min-w-0">{children}</div>
    </li>
  );
}

const hit = "rounded-xs bg-accent/30 text-primary";

/** 1: 조각낸 명령과, 그 앞뒤의 `ls -l`. 바뀐 글자만 칠한다. */
function Permission() {
  const [before, chmod, after] = guide.permission;
  const rows = [
    [steps.terminal.before, before!.output, after!.output],
    [steps.terminal.after, after!.output, before!.output],
  ] as const;
  return (
    <div className="grid gap-3">
      {/* 왼쪽 선을 아래 글과 맞춘다. */}
      <div className="[&>ul]:justify-start [&>ul]:px-0 [&>ul]:pt-0">
        <Figure pieces={[...steps.terminal.figure]} />
      </div>
      <div className="rounded-md bg-panel p-3">
        <Command>{before!.command}</Command>
        {rows.map(([label, line, other], i) => (
          <div key={label}>
            {i === 1 && (
              <div className="my-2">
                <Command>{chmod!.command}</Command>
              </div>
            )}
            <div className="mt-1 flex items-baseline gap-3">
              <span className="w-4 shrink-0 text-[0.75rem] text-muted">{label}</span>
              <code className={cn(mono, "text-[1rem] text-secondary")}>
                {[...line.trimEnd()].map((ch, at) =>
                  ch === other[at] ? (
                    ch
                  ) : (
                    <mark key={at} className={hit}>
                      {ch}
                    </mark>
                  ),
                )}
              </code>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

/** 2: 날것의 기록 → 파이프 → 순위. 막대 길이는 출력의 숫자 그대로. */
function Ranking() {
  const [head, count, rank] = guide.logs;
  const raw = head!.output.trimEnd();
  const rows = rank!.output.trimEnd().split("\n");
  const max = Number.parseInt(rows[0]!, 10);
  return (
    <div className="grid gap-2">
      <Command>{head!.command}</Command>
      <pre className={cn(mono, "text-muted")}>{raw}</pre>
      <p className="text-[0.75rem] text-muted">
        {steps.logs.raw(raw.split("\n").length, count!.output.split(" ")[0]!)}
      </p>
      <ArrowDown aria-hidden className="size-5 text-accent" />
      <Command>{rank!.command}</Command>
      <ul aria-label={steps.logs.ranked} className="grid max-w-[32rem] gap-1">
        {rows.map((row, i) => (
          <li key={row} className="relative isolate">
            <span
              aria-hidden
              className={cn(
                "absolute inset-y-0 left-0 -z-10 rounded-xs",
                i ? "bg-raised" : "bg-accent/35",
              )}
              style={{ width: `${(Number.parseInt(row, 10) / max) * 100}%` }}
            />
            <code className={cn(mono, "block py-1", i ? "text-secondary" : "text-primary")}>
              {row}
            </code>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** HTTP 응답 글에서 상태 줄, 머리글, 본문. */
function response(output: string) {
  const [head = "", body = ""] = output.split("\n\n");
  const [status = "", ...headers] = head.split("\n");
  return {
    status: status.replace("HTTP/1.1 ", ""),
    ok: status.includes(" 200 "),
    header: (name: string) =>
      headers.find((h) => h.startsWith(`${name}: `))?.slice(name.length + 2),
    body: body.trimEnd(),
  };
}

/** 3: 나와 서버 사이를 오간 화살표. 두 요청은 쿠키 값만 다르다. */
function Exchange() {
  return (
    <div>
      <div aria-hidden className="flex justify-between text-[0.75rem] font-semibold text-muted">
        <span>{steps.web.me}</span>
        <span>{steps.web.server}</span>
      </div>
      <ol className="mt-1 grid gap-5 border-x-2 border-border px-3 py-3">
        {guide.web.map(({ command, output }) => {
          const res = response(output);
          const [pre, value, post] = command.split(/(?<=member=)(\w+)/);
          return (
            <li key={command} className="grid gap-3">
              <div>
                <code className={cn(mono, "block")}>
                  {pre}
                  <mark className={hit}>{value}</mark>
                  {post}
                </code>
                <Arrow />
              </div>
              <div className="text-right break-keep">
                <span
                  className={cn("font-mono font-semibold", res.ok ? "text-success" : "text-danger")}
                >
                  {res.status}
                </span>
                <span className="ml-3 text-secondary">{res.body}</span>
                <Arrow back />
              </div>
            </li>
          );
        })}
      </ol>
    </div>
  );
}

function Arrow({ back }: { back?: boolean }) {
  const Head = back ? ArrowLeft : ArrowRight;
  return (
    <div aria-hidden className={cn("flex items-center text-control", back && "flex-row-reverse")}>
      <span className="h-px flex-1 bg-control" />
      <Head className={cn("size-4", back ? "-mr-1.5" : "-ml-1.5")} />
    </div>
  );
}

/** 4: 서버가 만든 문장 세 줄. 입력한 글은 칠하고, 주석이 된 뒤쪽은 긋는다. */
function Injection() {
  return (
    <ul className="divide-y divide-border border-y border-border">
      {guide.sql.map(({ command, typed, output }, i) => {
        const res = response(output);
        const query = res.header("X-Debug-Query")!;
        const values = res.header("X-Debug-Values");
        const at = query.indexOf(typed);
        const rest = at < 0 ? "" : query.slice(at + typed.length);
        return (
          <li key={command} className="grid gap-2 py-4">
            <div className="flex flex-wrap items-baseline justify-between gap-x-4">
              <h4 className="font-semibold">{steps.sql.cases[i]}</h4>
              <p className="break-keep">
                <span
                  className={cn(
                    "font-mono font-semibold",
                    res.ok ? "text-success" : "text-warning",
                  )}
                >
                  {res.status}
                </span>
                <span className="ml-3 text-secondary">{res.body}</span>
              </p>
            </div>
            <code className="block font-mono text-[1rem] leading-relaxed break-words">
              {at < 0 ? (
                query
              ) : (
                <>
                  {query.slice(0, at)}
                  <mark className={hit}>{typed}</mark>
                  {typed.includes("--") ? <s className="text-muted">{rest}</s> : rest}
                </>
              )}
            </code>
            {values && (
              <p className="text-[0.75rem] text-muted">
                {steps.sql.values} <code className={cn(mono, hit)}>{values.split(" | ")[0]}</code>
              </p>
            )}
            <code className={cn(mono, "text-[0.75rem] text-muted")}>{command}</code>
          </li>
        );
      })}
    </ul>
  );
}
