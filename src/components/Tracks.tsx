import { ProgressBar } from "@/components/ProgressBar";
import { ko } from "@/i18n/ko";
import type { Overview } from "@/lib/api";
import { trackState } from "@/lib/missions";

/** 트랙별 진행 막대. */
export function Tracks({ data }: { data: Overview }) {
  return (
    <div className="grid grid-cols-[repeat(auto-fit,minmax(min(36rem,100%),1fr))] items-start gap-3">
      {data.tracks.map((track) => {
        const { done, total } = trackState(track, data.completions);
        const ready = track.missions.length > 0;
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
          </section>
        );
      })}
    </div>
  );
}
