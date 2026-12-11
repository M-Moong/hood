import { Check, DoorClosed, Lock, Skull, SkipForward, SquareTerminal } from "lucide-react";
import { useLayoutEffect, useRef, type ReactNode } from "react";
import { Link } from "react-router";
import { ProgressBar } from "@/components/ProgressBar";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import type { Mission, Overview, Track } from "@/lib/api";
import { nextMission, trackState, type Status } from "@/lib/missions";
import { HollowCheck } from "@/components/HollowCheck";
import { cn } from "@/lib/utils";

// 진행 화면의 두 보기. 상태는 trackState가 준 값을 그대로 보여 주기만 한다(해금 규칙은 여기 없다).

const icons = {
  solo: Check,
  assisted: HollowCheck,
  skipped: SkipForward,
  open: SquareTerminal,
  locked: Lock,
};
const tone: Record<Status, string> = {
  solo: "text-success",
  assisted: "text-sage",
  skipped: "text-muted",
  open: "text-primary",
  locked: "text-muted",
};

const cleared = (s: Status) => s === "solo" || s === "assisted";

function chapter(track: Track, data: Overview) {
  const state = trackState(track, data.completions);
  const stages = track.missions.filter((m) => !m.placement);
  const boss = track.missions.find((m) => m.placement);
  // 지금 할 것: 열린 첫 스테이지, 없으면 열린 보스.
  const current =
    stages.find((m) => state.status.get(m.id) === "open") ??
    (boss && state.status.get(boss.id) === "open" ? boss : undefined);
  return { ...state, stages, boss, current };
}

/** 잠긴 것은 링크가 아니다. */
function MissionLink({
  mission,
  status,
  className,
  children,
}: {
  mission: Mission;
  status: Status;
  className: string;
  children: ReactNode;
}) {
  return status === "locked" ? (
    <div className={className}>{children}</div>
  ) : (
    <Link to={`/missions/${mission.id}`} className={cn(className, "hover:bg-raised")}>
      {children}
    </Link>
  );
}

const Stamp = () => (
  <span className="shrink-0 -rotate-8 rounded border-2 border-success px-1.5 text-[0.75rem] font-bold tracking-widest text-success">
    {ko.chapter.clear}
  </span>
);

/** 챕터 id별 보스 아이콘. 아직 없는 챕터는 해골. 잠기면 어느 챕터든 닫힌 문. */
const bossIcons: Record<string, string> = { terminal: "/hoodinal.svg" };

function BossIcon({ id, locked, className }: { id: string; locked: boolean; className: string }) {
  const src = bossIcons[id];
  if (!locked && src) return <img src={src} alt="" className={className} />;
  const Icon = locked ? DoorClosed : Skull;
  return <Icon className={className} aria-hidden />;
}

const bossLabel = (
  <span className="block text-[0.6875rem] font-bold tracking-widest">{ko.mission.boss}</span>
);

function BossBlock({ track, boss, status }: { track: Track; boss: Mission; status: Status }) {
  const locked = status === "locked";
  const done = cleared(status);
  const name = ko.chapter.boss[track.id];
  return (
    <MissionLink
      mission={boss}
      status={status}
      className={cn(
        "mt-4 flex min-h-24 shrink-0 items-center gap-3 rounded-md border-2 p-3",
        locked
          ? "border-border text-muted"
          : done
            ? "border-border"
            : "border-accent shadow-[0_0_14px_-2px] shadow-accent/50",
      )}
    >
      <BossIcon
        id={track.id}
        locked={locked}
        className={cn("size-12 shrink-0", !locked && "text-accent-hover")}
      />
      <span className="min-w-0 flex-1">
        <span className={cn(!locked && "text-accent-hover")}>{bossLabel}</span>
        {locked ? (
          <span className="sr-only">{ko.track.status.locked}</span>
        ) : (
          <>
            {name && <span className="block text-[1.125rem] leading-tight font-bold">{name}</span>}
            <span className="block text-[0.9375rem]">{boss.title}</span>
            <span className={cn("block", done ? tone[status] : "text-muted")}>
              {done ? ko.track.status[status] : ko.common.minutes(boss.minutes)}
            </span>
          </>
        )}
      </span>
      {done && <Stamp />}
    </MissionLink>
  );
}

function ChapterCard({ track, data, n }: { track: Track; data: Overview; n: number }) {
  const { status, done, total, stages, boss, current } = chapter(track, data);
  const list = useRef<HTMLOListElement>(null);
  const target = current?.id;
  // 열 때 현재 스테이지가 목록 가운데 오게 한다(화면 전체는 움직이지 않는다).
  useLayoutEffect(() => {
    const ol = list.current;
    if (!ol) return;
    const row = ol.querySelector<HTMLElement>("[data-current]");
    // 현재 스테이지 줄이 없으면(보스 차례·완주) 끝을 보여 준다.
    ol.scrollTop = row ? row.offsetTop - (ol.clientHeight - row.offsetHeight) / 2 : ol.scrollHeight;
  }, [target]);

  return (
    <section
      aria-label={track.title}
      className="flex h-[100cqh] min-h-96 w-full max-w-96 flex-col rounded-md border border-t-3 border-border border-t-accent bg-panel p-3"
    >
      <p className="text-[0.6875rem] font-semibold tracking-widest text-muted">
        {ko.chapter.label(n)}
      </p>
      <div className="flex items-baseline justify-between gap-3">
        <h2 className="text-[1rem] font-semibold">{track.title}</h2>
        <span className="shrink-0 text-secondary">{ko.track.count(done, total)}</span>
      </div>
      <p className="mb-2 text-secondary">{track.description}</p>
      <ProgressBar value={done} max={total} label={ko.track.progress(track.title)} />
      <ol ref={list} className="relative mt-2 min-h-0 flex-1 overflow-y-auto">
        {stages.map((m, i) => {
          const s = status.get(m.id)!;
          const Icon = icons[s];
          return (
            <li
              key={m.id}
              data-current={m.id === target || undefined}
              className="border-t border-border"
            >
              <MissionLink
                mission={m}
                status={s}
                className={cn(
                  "flex items-center gap-2 rounded-md px-1 py-1.5",
                  s === "locked" && "text-muted",
                  m.id === target && "bg-raised",
                )}
              >
                <Icon className={cn("size-4 shrink-0", tone[s])} aria-hidden />
                <span className="min-w-0 flex-1 leading-tight">
                  <span className="block text-[0.6875rem] font-semibold text-accent-hover">
                    {ko.mission.stage(i + 1)}
                  </span>
                  <span className="text-[0.875rem] break-keep">{m.title}</span>
                </span>
                <span className={cn("shrink-0 text-[0.6875rem]", tone[s])}>
                  {ko.track.status[s]}
                </span>
              </MissionLink>
            </li>
          );
        })}
      </ol>
      {boss && <BossBlock track={track} boss={boss} status={status.get(boss.id)!} />}
    </section>
  );
}

/** 준비 중 챕터: 내용만큼 짧게. */
function SoonCard({ track, n, wide }: { track: Track; n: number; wide?: boolean }) {
  return (
    <section
      aria-label={track.title}
      className={cn(
        "w-full self-start rounded-md border border-border bg-panel p-3 text-muted",
        !wide && "max-w-96",
      )}
    >
      <p className="text-[0.6875rem] font-semibold tracking-widest">{ko.chapter.label(n)}</p>
      <div className="flex items-center justify-between gap-3">
        <h2 className="text-[1rem] font-semibold text-secondary">{track.title}</h2>
        <span className="flex shrink-0 items-center gap-1">
          <Lock className="size-3.5" aria-hidden />
          {ko.track.soon}
        </span>
      </div>
      <p className="break-keep">{track.description}</p>
    </section>
  );
}

export function ChapterCards({ data }: { data: Overview }) {
  return (
    // 카드 높이의 기준(cqh). 창이 좁아 줄이 바뀌면 이 안에서 스크롤한다.
    <div className="min-h-0 flex-1 overflow-y-auto [container-type:size]">
      <div className="grid grid-cols-[repeat(auto-fit,minmax(min(14.5rem,100%),1fr))] items-start gap-3">
        {data.tracks.map((track, i) =>
          track.missions.length > 0 ? (
            <ChapterCard key={track.id} track={track} data={data} n={i + 1} />
          ) : (
            <SoonCard key={track.id} track={track} n={i + 1} />
          ),
        )}
      </div>
    </div>
  );
}

/** 경로의 노드 하나. 선은 앞 노드의 가운데에서 이 노드의 가운데까지 긋는다(줄이 바뀌면 가장자리에서 이어진다). */
function Node({
  mission,
  status,
  current,
  line,
  mark,
  children,
}: {
  mission: Mission;
  status: Status;
  current: boolean;
  line: string;
  mark: ReactNode;
  children: ReactNode;
}) {
  return (
    <li
      className={cn(
        "relative before:absolute before:top-9 before:right-1/2 before:w-full before:border-t-2 first:before:hidden",
        line,
      )}
    >
      <MissionLink
        mission={mission}
        status={status}
        className="flex flex-col items-center rounded-md px-1 py-2 text-center break-keep"
      >
        <span className="relative z-1 mb-1.5 grid h-14 place-items-center" aria-hidden>
          {mark}
        </span>
        {children}
        {current && <span className="sr-only">{ko.chapter.next}</span>}
      </MissionLink>
    </li>
  );
}

function Path({ track, data }: { track: Track; data: Overview }) {
  const { status, stages, boss, current } = chapter(track, data);
  const bossStatus = boss && status.get(boss.id)!;
  const name = ko.chapter.boss[track.id];
  return (
    <ol className="mt-3 grid grid-cols-[repeat(auto-fit,minmax(7.5rem,1fr))] overflow-hidden">
      {stages.map((m, i) => {
        const s = status.get(m.id)!;
        const Icon = icons[s];
        const now = m === current;
        return (
          <Node
            key={m.id}
            mission={m}
            status={s}
            current={now}
            line={s === "locked" ? "before:border-border" : "before:border-accent"}
            mark={
              <span
                className={cn(
                  "grid size-10 place-items-center rounded-full border-2 border-current bg-panel",
                  tone[s],
                  now && "border-accent-hover bg-accent-solid text-white ring-4 ring-accent/30",
                )}
              >
                <Icon className="size-4" />
              </span>
            }
          >
            <span className="text-[0.6875rem] font-semibold text-accent-hover">
              {ko.mission.stage(i + 1)}
            </span>
            <span className={cn(s === "locked" && "text-muted")}>{m.title}</span>
            <span className={cn("text-[0.6875rem]", tone[s])}>{ko.track.status[s]}</span>
          </Node>
        );
      })}
      {boss && bossStatus && (
        <Node
          mission={boss}
          status={bossStatus}
          current={boss === current}
          line="before:border-dashed before:border-border"
          mark={
            <span
              className={cn(
                "mx-5 grid size-11 rotate-45 place-items-center rounded-md border-2 bg-panel",
                bossStatus === "locked"
                  ? "border-border text-muted"
                  : "border-accent text-accent-hover shadow-[0_0_16px_0] shadow-accent/50",
              )}
            >
              <BossIcon
                id={track.id}
                locked={bossStatus === "locked"}
                className="size-7 -rotate-45"
              />
            </span>
          }
        >
          <span className={bossStatus === "locked" ? "text-muted" : "text-accent-hover"}>
            {bossLabel}
          </span>
          {bossStatus === "locked" ? (
            <span className="sr-only">{ko.track.status.locked}</span>
          ) : (
            <>
              {name && <span className="text-[1rem] font-bold">{name}</span>}
              <span>{boss.title}</span>
              {cleared(bossStatus) ? (
                <Stamp />
              ) : (
                <span className="text-[0.6875rem] text-muted">
                  {ko.common.minutes(boss.minutes)}
                </span>
              )}
            </>
          )}
        </Node>
      )}
    </ol>
  );
}

export function ChapterPath({ data }: { data: Overview }) {
  const next = nextMission(data);
  const main = next?.track ?? data.tracks.find((t) => t.missions.length > 0);
  const state = main && chapter(main, data);
  const current = state?.current;
  const stage = current && state.stages.indexOf(current) + 1;

  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      {main && state && (
        <section
          aria-label={main.title}
          className="rounded-md border border-t-3 border-border border-t-accent bg-panel px-6 py-5"
        >
          <div className="flex flex-wrap items-center justify-between gap-4">
            <div>
              <h2 className="text-secondary">
                {ko.chapter.label(data.tracks.indexOf(main) + 1)} · {main.title}
              </h2>
              {current && (
                <>
                  <p className="mt-2 font-semibold text-accent-hover">
                    {stage ? ko.mission.stage(stage) : ko.mission.boss}
                  </p>
                  <p className="text-[1.625rem] leading-tight font-bold">{current.title}</p>
                  <p className="text-muted">{ko.common.minutes(current.minutes)}</p>
                </>
              )}
            </div>
            {current && (
              <Button asChild size="lg">
                <Link to={`/missions/${current.id}`}>{ko.home.resume}</Link>
              </Button>
            )}
          </div>
          <div className="mt-4 mb-1.5 flex justify-between gap-3 text-secondary">
            <p>{main.description}</p>
            <span className="shrink-0">{ko.track.count(state.done, state.total)}</span>
          </div>
          <ProgressBar value={state.done} max={state.total} label={ko.track.progress(main.title)} />
          <Path track={main} data={data} />
        </section>
      )}
      <div className="mt-3 grid grid-cols-[repeat(auto-fit,minmax(min(15rem,100%),1fr))] gap-3">
        {data.tracks.map((track, i) => {
          if (track === main) return null;
          if (track.missions.length === 0)
            return <SoonCard key={track.id} track={track} n={i + 1} wide />;
          const { done, total, current } = chapter(track, data);
          return (
            <section
              key={track.id}
              aria-label={track.title}
              className="rounded-md border border-border bg-panel p-3"
            >
              <p className="text-[0.6875rem] font-semibold tracking-widest text-muted">
                {ko.chapter.label(i + 1)}
              </p>
              <div className="flex items-baseline justify-between gap-3">
                <h2 className="text-[1rem] font-semibold">{track.title}</h2>
                <span className="shrink-0 text-secondary">{ko.track.count(done, total)}</span>
              </div>
              <p className="text-secondary">{track.description}</p>
              {current && (
                <Link to={`/missions/${current.id}`} className="text-accent-hover underline">
                  {current.title}
                </Link>
              )}
            </section>
          );
        })}
      </div>
    </div>
  );
}
