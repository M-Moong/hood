import { Lock } from "lucide-react";
import { useState } from "react";
import { Link } from "react-router";
import { Figure } from "@/components/Figure";
import { Markdown } from "@/components/Markdown";
import { QueryState } from "@/components/QueryState";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import type { Card, Mission } from "@/lib/api";
import { nextMission, useMissions } from "@/lib/missions";
import { cn } from "@/lib/utils";

/** stage 0은 보스. at은 얻은 시각(못 얻었으면 없음). */
type Entry = { card: Card; mission: Mission; stage: number; at: number | undefined };

/** 개념 도감: 왼쪽은 챕터별 카드 칸, 오른쪽은 고른 카드의 본문. */
export function Codex() {
  const { data, isError, refetch } = useMissions();
  const [picked, setPicked] = useState<string>();
  if (!data) return <QueryState isError={isError} retry={refetch} />;

  const done = new Map(data.completions.map((c) => [c.missionId, c.at]));
  const tracks = data.tracks
    .filter((t) => t.missions.length > 0)
    .map((track) => {
      let n = 0;
      const entries = track.missions.flatMap((mission): Entry[] => {
        const stage = mission.placement ? 0 : ++n;
        const at = done.get(mission.id);
        return mission.cards.map((card) => ({ card, mission, stage, at }));
      });
      return { track, entries };
    });
  const owned = tracks.flatMap((t) => t.entries).filter((e) => e.at !== undefined);
  // 고르기 전에는 가장 최근에 얻은 카드(같은 미션이면 앞 카드).
  const selected =
    owned.find((e) => e.card.id === picked) ??
    owned.reduce<Entry | undefined>((a, e) => (!a || e.at! > a.at! ? e : a), undefined);
  const first = nextMission(data)?.mission;

  return (
    // data-fill: 본문 칸을 꽉 채우고 두 칸이 따로 스크롤한다(index.css).
    <div data-fill className="flex h-full min-h-0">
      <div className="min-w-0 flex-1 overflow-y-auto p-4 sm:p-6">
        <h1 className="sr-only">{ko.nav.codex}</h1>
        {tracks.map(({ track, entries }) => (
          <section key={track.id} aria-label={track.title} className="mb-6 last:mb-0">
            <div className="mb-2.5 flex flex-wrap items-baseline gap-x-2.5">
              <h2 className="text-[1rem] font-semibold">{track.title}</h2>
              <span className="text-[0.75rem] text-muted">
                {ko.codex.count(entries.length, entries.filter((e) => e.at !== undefined).length)}
              </span>
            </div>
            <ul className="grid gap-2.5 [grid-template-columns:repeat(auto-fill,minmax(min(9rem,100%),1fr))]">
              {entries.map((e) => (
                <li key={e.card.id} className="min-w-0">
                  <Tile entry={e} selected={e === selected} onSelect={() => setPicked(e.card.id)} />
                </li>
              ))}
            </ul>
          </section>
        ))}
      </div>
      {/* key: 다른 카드를 고르면 본문이 맨 위에서 시작한다. */}
      <aside
        key={selected?.card.id}
        aria-label={ko.codex.reader}
        tabIndex={0}
        className="w-[clamp(19rem,43%,34rem)] shrink-0 overflow-y-auto border-l border-border bg-panel p-6 focus-visible:-outline-offset-2"
      >
        {selected ? (
          <Reader entry={selected} />
        ) : (
          <div className="grid justify-items-start gap-4">
            <p className="text-[0.9375rem] break-keep">{ko.codex.empty}</p>
            {first && (
              <Button asChild size="lg">
                <Link to={`/missions/${first.id}`}>{ko.intro.start}</Link>
              </Button>
            )}
          </div>
        )}
      </aside>
    </div>
  );
}

const stageName = (stage: number) => (stage ? ko.mission.stage(stage) : ko.mission.boss);

function Tile({
  entry: { card, stage, at },
  selected,
  onSelect,
}: {
  entry: Entry;
  selected: boolean;
  onSelect: () => void;
}) {
  if (at === undefined)
    return (
      <div className="flex h-32 flex-col items-center justify-center gap-2 rounded-md border border-dashed border-border px-2 text-center text-[0.75rem] break-keep text-muted">
        <Lock className="size-4" aria-hidden />
        {stage ? ko.codex.unlock(stage) : ko.codex.unlockBoss}
      </div>
    );
  return (
    <button
      type="button"
      aria-pressed={selected}
      onClick={onSelect}
      className={cn(
        "flex h-32 w-full cursor-pointer flex-col overflow-hidden rounded-md border bg-panel text-left hover:bg-raised",
        selected ? "border-accent bg-raised ring-1 ring-accent" : "border-border",
      )}
    >
      <span className="flex h-14 shrink-0 items-center border-b border-border bg-bg px-3">
        <span className="line-clamp-2 text-[0.84375rem] leading-snug font-semibold break-keep">
          {card.title}
        </span>
      </span>{" "}
      <code className="truncate px-3 pt-2.5 font-mono whitespace-pre text-danger">
        {card.command}
      </code>{" "}
      <span className="mt-auto px-3 pb-2 text-[0.75rem] text-muted">{stageName(stage)}</span>
    </button>
  );
}

function Reader({ entry: { card, mission, stage } }: { entry: Entry }) {
  return (
    <article className="grid min-w-0 grid-cols-[minmax(0,1fr)] gap-4">
      <h2 className="text-[1.3125rem] leading-snug font-semibold break-keep">{card.title}</h2>
      <Figure pieces={card.figure} />
      <Markdown>{card.body}</Markdown>
      {card.more && (
        <div className="border-t border-border pt-4">
          <Markdown scrollCode>{card.more}</Markdown>
        </div>
      )}
      <Button asChild variant="outline" className="mt-2 justify-self-start">
        <Link to={`/missions/${mission.id}`}>{ko.codex.replay(stage)}</Link>
      </Button>
    </article>
  );
}
