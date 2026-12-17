import { Link } from "react-router";
import { ProgressBar } from "@/components/ProgressBar";
import { QueryState } from "@/components/QueryState";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { trackState, useMissions } from "@/lib/missions";
import { cn } from "@/lib/utils";

const card = "rounded-md border border-border bg-panel p-3";
const grid = "grid gap-3 [grid-template-columns:repeat(auto-fit,minmax(min(14.5rem,100%),1fr))]";

/** 랜딩: Hood가 무엇이고, 무엇을 기르고, 어떤 명령을 쓸 수 있는지. */
export function Home() {
  const { data, isError, refetch } = useMissions();
  if (!data) return <QueryState isError={isError} retry={refetch} />;
  const tracks = data.tracks.filter((t) => t.missions.length > 0);

  return (
    <div className="grid gap-6">
      <div className="flex flex-wrap items-center gap-4">
        <img src="/hoodman-icon.svg" alt="HoodMan" className="size-20 shrink-0" />
        <div className="min-w-0 flex-1 basis-64 break-keep">
          <h1 className="text-[1.5rem] leading-snug font-semibold">{ko.home.tagline}</h1>
          <p className="mt-1 text-secondary">
            <span className="mr-2 text-[0.75rem] font-semibold text-danger">HoodMan</span>
            {ko.home.hoodman}
          </p>
        </div>
        <Button asChild size="lg">
          <Link to="/missions">{ko.home.go}</Link>
        </Button>
      </div>

      <section aria-labelledby="home-skills">
        <h2 id="home-skills" className="mb-2.5 text-[1rem] font-semibold">
          {ko.home.skills}
        </h2>
        <div className={grid}>
          {tracks.map((track) => {
            const { status, done, total } = trackState(track, data.completions);
            const boss = track.missions.find((m) => m.placement);
            const s = boss && status.get(boss.id);
            const beaten = s === "solo" || s === "assisted";
            return (
              <section
                key={track.id}
                aria-label={track.title}
                className={cn(card, "flex flex-col border-t-3", beaten && "border-t-accent")}
              >
                <p className="text-[0.6875rem] font-semibold tracking-widest text-muted">
                  {ko.chapter.label(data.tracks.indexOf(track) + 1)}
                </p>
                <div className="flex items-baseline justify-between gap-3">
                  <h3 className="text-[1rem] font-semibold">{track.title}</h3>
                  <span className="text-secondary">{ko.track.count(done, total)}</span>
                </div>
                <ul className="my-2.5 grid gap-1.5 text-secondary break-keep">
                  {ko.home.abilities[track.id]?.map((line) => (
                    <li key={line} className="flex gap-2">
                      <span aria-hidden className="text-muted">
                        ›
                      </span>
                      {line}
                    </li>
                  ))}
                </ul>
                <div className="mt-auto">
                  <ProgressBar value={done} max={total} label={ko.track.progress(track.title)} />
                  {boss && (
                    <p className="mt-1.5 flex justify-between gap-2 text-[0.6875rem]">
                      <span className="text-muted">{ko.chapter.boss[track.id]}</span>
                      <span className={beaten ? "text-success" : "text-muted"}>
                        {beaten ? ko.home.bossDone : ko.home.bossLeft}
                      </span>
                    </p>
                  )}
                </div>
              </section>
            );
          })}
        </div>
      </section>

      <section aria-labelledby="home-commands">
        <h2 id="home-commands" className="text-[1rem] font-semibold">
          {ko.home.commands}
        </h2>
        <p className="mt-0.5 mb-2.5 text-muted break-keep">{ko.home.commandsNote}</p>
        <div className={grid}>
          {tracks.map((track) => (
            <div key={track.id} className={cn(card, "grid content-start gap-3")}>
              <h3 className="text-[0.6875rem] font-semibold tracking-widest text-muted">
                {track.title}
              </h3>
              {Object.entries(
                ko.home.commandGroups[track.id as keyof typeof ko.home.commandGroups] ?? {},
              ).map(([use, rows]) => (
                <div key={use}>
                  <h4 className="border-b border-border pb-1 font-semibold">{use}</h4>
                  <dl className="mt-1.5 grid gap-1.5">
                    {rows.map(([command, meaning]) => (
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
          ))}
        </div>
      </section>

      <p className="text-muted break-keep">{ko.home.safety}</p>
    </div>
  );
}
