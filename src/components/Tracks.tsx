import { Check, Lock, SquareTerminal } from "lucide-react";
import { Link } from "react-router";
import { ProgressBar } from "@/components/ProgressBar";
import { ko } from "@/i18n/ko";
import type { Overview } from "@/lib/api";
import { trackState, type Status } from "@/lib/missions";
import { HollowCheck } from "@/components/HollowCheck";
import { cn } from "@/lib/utils";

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

/** 트랙별 진행 막대. `compact`가 아니면 미션 목록까지 보여 준다. */
export function Tracks({ data, compact }: { data: Overview; compact?: boolean }) {
  return (
    <div className="grid grid-cols-[repeat(auto-fit,minmax(min(36rem,100%),1fr))] items-start gap-3">
      {data.tracks.map((track) => {
        const { status, done, total } = trackState(track, data.completions);
        const ready = track.missions.length > 0;
        let n = 0;
        return (
          <section
            key={track.id}
            aria-label={track.title}
            className="rounded-md border border-border bg-panel p-4"
          >
            <div className="flex items-baseline justify-between gap-3">
              <h2 className="text-[1rem] font-semibold">{track.title}</h2>
              <span className="shrink-0 text-secondary">
                {ready ? ko.track.count(done, total) : ko.track.soon}
              </span>
            </div>
            <p className="mb-2 text-secondary">{track.description}</p>
            {ready && (
              <ProgressBar value={done} max={total} label={ko.track.progress(track.title)} />
            )}
            {ready && !compact && (
              <ol className="mt-3">
                {track.missions.map((m) => {
                  const s = status.get(m.id)!;
                  const Icon = icons[s];
                  const body = (
                    <>
                      <Icon className={cn("size-4 shrink-0", tone[s])} aria-hidden />
                      <span className="min-w-0 flex-1">
                        <span
                          className={cn(
                            "block text-[0.6875rem] font-semibold text-accent-hover",
                            m.placement && "font-bold tracking-widest",
                          )}
                        >
                          {m.placement ? ko.mission.boss : ko.mission.stage(++n)}
                        </span>
                        <span className="text-[0.9375rem]">{m.title}</span>
                        <span className="ml-2 text-muted">{ko.common.minutes(m.minutes)}</span>
                        {m.placement && (
                          <span className="block text-muted">{ko.track.placementNote}</span>
                        )}
                      </span>
                      <span className={cn("shrink-0", tone[s])}>
                        {m.placement && (s === "solo" || s === "assisted")
                          ? ko.track.beaten
                          : ko.track.status[s]}
                      </span>
                    </>
                  );
                  const row = "flex items-center gap-3 rounded-md px-2 py-2";
                  return (
                    <li key={m.id} className="border-t border-border">
                      {s === "locked" ? (
                        <div className={cn(row, "text-muted")}>{body}</div>
                      ) : (
                        <Link to={`/missions/${m.id}`} className={cn(row, "hover:bg-raised")}>
                          {body}
                        </Link>
                      )}
                    </li>
                  );
                })}
              </ol>
            )}
          </section>
        );
      })}
    </div>
  );
}
