import { Check, Lock, SquareTerminal } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { Link } from "react-router";
import { BossBlock, BossNode } from "@/components/Boss";
import { ProgressBar } from "@/components/ProgressBar";
import { ko } from "@/i18n/ko";
import type { Mission, Overview, Track } from "@/lib/api";
import { useJustCleared } from "@/lib/justCleared";
import { nextMission, trackState, type Status } from "@/lib/missions";
import { HollowCheck } from "@/components/HollowCheck";
import { cn } from "@/lib/utils";

// 진행 화면의 두 보기. 상태는 trackState가 준 값을 그대로 보여 주기만 한다(해금 규칙은 여기 없다).

const icons = {
  solo: Check,
  assisted: HollowCheck,
  open: SquareTerminal,
  locked: Lock,
};
const tone: Record<Status, string> = {
  solo: "text-success",
  assisted: "text-sage",
  open: "text-primary",
  locked: "text-muted",
};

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

/** index.css의 `.mark-slam` 길이와 같다. */
const STAMP_MS = 300;

type Fresh = { id: string | null; first: boolean };

/** 방금 깬 스테이지. 이번 화면에서 한 번 보여 주고 비운다. */
function useFresh(): Fresh {
  const [fresh] = useState(() => useJustCleared.getState());
  useEffect(() => useJustCleared.setState({ id: null }), []);
  return fresh;
}

/** 방금 깬 줄은 도장, 그 다음 줄은 자물쇠 풀림. */
function effect(fresh: Fresh, stages: Mission[], i: number, status: Status) {
  if (stages[i]!.id === fresh.id && (status === "solo" || status === "assisted")) return "stamp";
  if (fresh.first && status === "open" && i > 0 && stages[i - 1]!.id === fresh.id) return "unlock";
}

/** 마지막 스테이지를 깨고 왔으면 도장이 찍힌 뒤에 보스 문이 열린다. */
const doorDelay = (fresh: Fresh, stages: Mission[]) =>
  stages.at(-1)?.id === fresh.id ? STAMP_MS : 0;

/** 움직임은 index.css에 있다. reduced-motion이면 `children`(최종 상태)만 보인다. */
function Motion({
  fx,
  locked,
  children,
}: {
  fx: ReturnType<typeof effect>;
  locked: ReactNode;
  children: ReactNode;
}) {
  if (!fx) return children;
  if (fx === "stamp") return <span className="mark-slam grid shrink-0">{children}</span>;
  return (
    <span className="grid shrink-0 justify-items-end *:[grid-area:1/1]">
      <span className="unlock-from" aria-hidden>
        {locked}
      </span>
      <span className="unlock-to">{children}</span>
    </span>
  );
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

function ChapterCard({
  track,
  data,
  n,
  fresh,
  main,
}: {
  track: Track;
  data: Overview;
  n: number;
  fresh: Fresh;
  main: boolean;
}) {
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
      data-main={main || undefined}
      className={cn(
        "grid snap-start grid-rows-subgrid gap-y-0 rounded-md border border-t-3 border-border bg-panel p-3 [grid-row:span_2] after:pointer-events-none after:col-start-1 after:row-start-1 after:row-span-2 after:h-[calc(max(100cqh,21.3125rem+88px)-1.5rem-4px)] after:content-['']",
        main && "border-t-accent",
      )}
    >
      {/* subgrid는 height를 무시한다: 카드 높이는 ::after가 주고, 둘째 줄은 contain:size로 목록 길이를 빼서 목록이 스크롤한다. */}
      {/* 윗줄은 같은 줄 카드끼리 높이를 맞춘다(subgrid): 설명이 두 줄인 카드가 있으면 막대가 함께 내려간다. */}
      <div className="col-start-1 row-start-1 pb-2">
        <p className="text-[0.6875rem] font-semibold tracking-widest text-muted">
          {ko.chapter.label(n)}
        </p>
        <div className="flex items-baseline justify-between gap-3">
          <h2 className="text-[1rem] font-semibold">{track.title}</h2>
          <span className="shrink-0 text-secondary">{ko.track.count(done, total)}</span>
        </div>
        <p className="text-secondary break-keep">{track.description}</p>
      </div>
      <div className="col-start-1 row-start-2 flex min-h-0 flex-col [contain:size]">
        <ProgressBar value={done} max={total} label={ko.track.progress(track.title)} />
        <ol
          ref={list}
          className="relative z-10 mt-2 flex min-h-0 flex-1 flex-col overflow-x-hidden overflow-y-auto"
        >
          {stages.map((m, i) => {
            const s = status.get(m.id)!;
            const Icon = icons[s];
            const fx = effect(fresh, stages, i, s);
            return (
              <li
                key={m.id}
                data-current={m.id === target || undefined}
                // 높이를 고정한다. 남는 높이는 마지막 줄과 보스 사이에 둔다.
                className="flex h-[3.5625rem] shrink-0 flex-col border-t border-border"
              >
                <MissionLink
                  mission={m}
                  status={s}
                  className={cn(
                    "flex flex-1 items-center gap-2 rounded-md px-1 py-1.5",
                    s === "locked" && "text-muted",
                    m.id === target && "bg-raised",
                  )}
                >
                  <Motion fx={fx} locked={<Lock className="size-4 text-muted" />}>
                    <Icon className={cn("size-4 shrink-0", tone[s])} aria-hidden />
                  </Motion>
                  <span className="min-w-0 flex-1 leading-tight">
                    <span
                      className={cn(
                        "block text-[0.6875rem] font-semibold",
                        m.id === target ? "text-accent-hover" : "text-muted",
                      )}
                    >
                      {ko.mission.stage(i + 1)}
                    </span>
                    <span className="text-[0.875rem] break-keep">{m.title}</span>
                  </span>
                  <Motion
                    fx={fx}
                    locked={
                      <span className="text-[0.6875rem] text-muted">{ko.track.status.locked}</span>
                    }
                  >
                    <span className={cn("shrink-0 text-[0.6875rem]", tone[s])}>
                      {ko.track.status[s]}
                    </span>
                  </Motion>
                </MissionLink>
              </li>
            );
          })}
        </ol>
        {boss && (
          // pt-4: 인물은 블록 위로 38px 넘친다. 목록 바로 밑까지 올라오지 않게 띄운다.
          <div className="flex shrink-0 flex-col pt-4">
            {/* key: 낡은 캐시로 먼저 그린 뒤 상태가 바뀌어도 문 열림을 놓치지 않는다. */}
            <BossBlock
              key={status.get(boss.id)}
              track={track}
              boss={boss}
              status={status.get(boss.id)!}
              completions={data.completions}
              delay={doorDelay(fresh, stages)}
            />
          </div>
        )}
      </div>
    </section>
  );
}

/** 준비 중 챕터: 내용만큼 짧게. */
function SoonCard({ track, n }: { track: Track; n: number }) {
  return (
    <section
      aria-label={track.title}
      className="rounded-md border border-border bg-panel p-3 text-muted"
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

/** 예고 카드: 트랙 데이터가 아니라서 진행률·수집·챕터 수 계산에 들지 않는다. */
function UpcomingCard() {
  return (
    <section
      aria-label={ko.chapter.upcomingTitle}
      className="grid snap-start grid-rows-subgrid gap-y-0 rounded-md border border-t-3 border-border bg-panel p-3 text-muted opacity-60 [grid-row:span_2] after:col-start-1 after:row-start-1 after:row-span-2 after:h-[calc(max(100cqh,21.3125rem+88px)-1.5rem-4px)] after:content-['']"
    >
      <h2 className="col-start-1 row-start-1 self-start text-[1rem] font-semibold">
        {ko.chapter.upcomingTitle}
      </h2>
      <p className="col-start-1 row-start-2 flex items-center gap-1 self-center justify-self-center">
        <Lock className="size-3.5" aria-hidden />
        {ko.chapter.upcoming}
      </p>
    </section>
  );
}

/** 카드 줄의 흐림. 폭은 scroll-px-10과 같고, 아래 6px은 스크롤 막대 자리다. */
const fade = "pointer-events-none absolute top-0 bottom-1.5 z-30 w-10 from-bg to-transparent";

export function ChapterCards({ data }: { data: Overview }) {
  const fresh = useFresh();
  const main = nextMission(data)?.track;
  const soon = data.tracks.filter((t) => t.missions.length === 0);
  const row = useRef<HTMLDivElement>(null);
  // 옆에 더 있는 쪽 가장자리만 흐린다.
  const [moreLeft, setMoreLeft] = useState(false);
  const [moreRight, setMoreRight] = useState(false);
  const measure = () => {
    const el = row.current!;
    el.scrollTop = 0; // 세로는 움직이지 않는다(포커스 이동 등으로 밀리면 되돌린다)
    setMoreLeft(el.scrollLeft > 1);
    setMoreRight(el.scrollLeft < el.scrollWidth - el.clientWidth - 1);
  };
  // 창 크기나 배율이 바뀌면 다시 잰다(배율은 resize 이벤트를 내지 않는다).
  useEffect(() => {
    if (typeof ResizeObserver === "undefined") return;
    const el = row.current!;
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    observer.observe(el.querySelector("[data-cards]")!);
    return () => observer.disconnect();
  }, []);
  // 세로 휠(트랙패드 세로 쓸기 포함)을 좌우 이동으로 바꾼다. 가로 쓸기·Shift+휠은 브라우저가 처리한다.
  useEffect(() => {
    const el = row.current!;
    let goal: number | null = null;
    let frame = 0;
    // 목표로 매 프레임 25%씩 다가간다. 끝나면 snap을 되살려 가까운 카드에 붙인다.
    const tick = () => {
      const gap = goal! - el.scrollLeft;
      if (Math.abs(gap) < 1) {
        el.scrollLeft = goal!;
        goal = null;
        frame = 0;
        el.style.scrollSnapType = "";
        return;
      }
      el.scrollLeft += gap * 0.25;
      frame = requestAnimationFrame(tick);
    };
    const onWheel = (e: WheelEvent) => {
      if (e.ctrlKey || e.shiftKey || Math.abs(e.deltaX) >= Math.abs(e.deltaY)) return;
      // 스테이지 목록이 그 방향으로 스크롤할 수 있으면 목록이 먼저다.
      const ol = (e.target as Element).closest("ol");
      if (ol && ol.scrollHeight > ol.clientHeight) {
        const room =
          e.deltaY < 0 ? ol.scrollTop > 0 : ol.scrollTop + ol.clientHeight < ol.scrollHeight - 1;
        if (room) return;
      }
      const max = el.scrollWidth - el.clientWidth;
      const at = goal ?? el.scrollLeft;
      if (e.deltaY < 0 ? at <= 0 : at >= max) return; // 줄 끝이면 페이지 스크롤은 그대로 둔다
      e.preventDefault();
      goal = Math.min(max, Math.max(0, at + e.deltaY * (e.deltaMode === 1 ? 16 : 1)));
      el.style.scrollSnapType = "none"; // 움직이는 동안은 snap을 끈다(켜 두면 제자리로 끌려간다)
      frame ||= requestAnimationFrame(tick);
    };
    el.addEventListener("wheel", onWheel, { passive: false });
    return () => {
      cancelAnimationFrame(frame);
      el.removeEventListener("wheel", onWheel);
    };
  }, []);
  // 열 때 진행 중인 챕터부터 보여 준다(화면 전체는 움직이지 않는다).
  useLayoutEffect(() => {
    const el = row.current!;
    const card = el.querySelector<HTMLElement>("[data-main]");
    // 앞 카드가 흐림 아래로 조금 보이게 scroll-padding만큼 덜 민다.
    el.scrollLeft = card ? card.offsetLeft - parseFloat(getComputedStyle(el).scrollPaddingLeft) : 0;
  }, [main?.id]);
  return (
    // 챕터는 한 줄에 놓고 넘치면 이 안에서 가로로 스크롤한다.
    // min-h: 카드는 스테이지 3줄+보스가 들어가는 높이(21.3125rem+88px) 아래로 줄지 않는다. 그보다 긴 목록은 카드 안에서 스크롤한다. 칸이 모자라면 이 줄이 아니라 본문이 세로로 스크롤한다.
    // -mb-3 pb-3: 카드 높이는 그대로 두고, 아래로 넘치는 CLEAR 도장과 막대 위 간격 자리를 만든다.
    <div className="relative -mb-3 min-h-[calc(21.3125rem+88px+0.75rem)] flex-1">
      <div
        ref={row}
        onScroll={measure}
        className="chapter-row relative h-full snap-x snap-mandatory scroll-px-10 overflow-x-auto overflow-y-hidden pb-3"
      >
        {/* 카드 높이의 기준(cqh). 스크롤 요소에 두면 가로 막대 높이만큼 세로로 넘친다. */}
        <div className="h-full [container-type:size]">
          <div
            data-cards
            className="grid w-max grid-flow-col auto-cols-[18rem] grid-rows-[minmax(min-content,0px)_auto] items-start gap-x-5"
          >
            {data.tracks.map((track, i) =>
              track.missions.length > 0 ? (
                <ChapterCard
                  key={track.id}
                  track={track}
                  data={data}
                  n={i + 1}
                  fresh={fresh}
                  main={track === main}
                />
              ) : null,
            )}
            {/* 준비 중 챕터는 한 열에 쌓는다: 짧은 카드가 열을 하나씩 차지하지 않게. */}
            {soon.length > 0 && (
              <div className="grid snap-start content-start gap-3 self-start [grid-row:span_2]">
                {soon.map((track) => (
                  <SoonCard key={track.id} track={track} n={data.tracks.indexOf(track) + 1} />
                ))}
              </div>
            )}
            <UpcomingCard />
          </div>
        </div>
      </div>
      {moreLeft && <div aria-hidden className={cn(fade, "left-0 bg-linear-to-r")} />}
      {moreRight && <div aria-hidden className={cn(fade, "right-0 bg-linear-to-l")} />}
    </div>
  );
}

const connector =
  "relative before:absolute before:top-9 before:right-1/2 before:w-full before:border-t-2 first:before:hidden";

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
    <li className={cn(connector, line)}>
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

function Path({ track, data, fresh }: { track: Track; data: Overview; fresh: Fresh }) {
  const { status, stages, boss, current } = chapter(track, data);
  return (
    <ol className="grid grid-cols-[repeat(auto-fit,minmax(7.5rem,1fr))] overflow-hidden pt-4">
      {stages.map((m, i) => {
        const s = status.get(m.id)!;
        const Icon = icons[s];
        const now = m === current;
        const fx = effect(fresh, stages, i, s);
        const circle =
          "grid size-10 place-items-center rounded-full border-2 border-current bg-panel";
        return (
          <Node
            key={m.id}
            mission={m}
            status={s}
            current={now}
            line={s === "locked" ? "before:border-border" : "before:border-accent"}
            mark={
              <Motion
                fx={fx}
                locked={
                  <span className={cn(circle, "text-muted")}>
                    <Lock className="size-4" />
                  </span>
                }
              >
                <span
                  className={cn(
                    circle,
                    tone[s],
                    now && "border-accent-hover bg-accent-solid text-white ring-4 ring-accent/30",
                  )}
                >
                  <Icon className="size-4" />
                </span>
              </Motion>
            }
          >
            <span
              className={cn(
                "text-[0.6875rem] font-semibold",
                now ? "text-accent-hover" : "text-muted",
              )}
            >
              {ko.mission.stage(i + 1)}
            </span>
            <span className={cn(s === "locked" && "text-muted")}>{m.title}</span>
            <Motion
              fx={fx}
              locked={<span className="text-[0.6875rem] text-muted">{ko.track.status.locked}</span>}
            >
              <span className={cn("text-[0.6875rem]", tone[s])}>{ko.track.status[s]}</span>
            </Motion>
          </Node>
        );
      })}
      {boss && (
        <li className={cn(connector, "before:border-dashed before:border-border")}>
          <BossNode
            key={status.get(boss.id)}
            track={track}
            boss={boss}
            status={status.get(boss.id)!}
            completions={data.completions}
            delay={doorDelay(fresh, stages)}
          />
        </li>
      )}
    </ol>
  );
}

export function ChapterPath({ data }: { data: Overview }) {
  const fresh = useFresh();
  const open = data.tracks.filter((t) => t.missions.length > 0);
  const main = nextMission(data)?.track ?? open[0];
  const soon = data.tracks.filter((t) => t.missions.length === 0);

  return (
    <div className="min-h-0 flex-1 space-y-3 overflow-y-auto">
      {/* 지금 할 챕터가 맨 위, 나머지 챕터도 같은 경로로 보여 준다. */}
      {[...open]
        .sort((a, b) => Number(b === main) - Number(a === main))
        .map((track) => {
          const { done, total } = chapter(track, data);
          return (
            <section
              key={track.id}
              aria-label={track.title}
              className={cn(
                "rounded-md border border-t-3 border-border bg-panel px-6 py-4",
                track === main && "border-t-accent",
              )}
            >
              <h2 className="text-secondary">
                {ko.chapter.label(data.tracks.indexOf(track) + 1)} · {track.title}
              </h2>
              <div className="mt-2 mb-1.5 flex justify-between gap-3 text-secondary">
                <p>{track.description}</p>
                <span className="shrink-0">{ko.track.count(done, total)}</span>
              </div>
              <ProgressBar value={done} max={total} label={ko.track.progress(track.title)} />
              <Path track={track} data={data} fresh={fresh} />
            </section>
          );
        })}
      {soon.length > 0 && (
        <div className="grid grid-cols-[repeat(auto-fit,minmax(min(15rem,100%),1fr))] gap-3">
          {soon.map((track) => (
            <SoonCard key={track.id} track={track} n={data.tracks.indexOf(track) + 1} />
          ))}
        </div>
      )}
    </div>
  );
}
