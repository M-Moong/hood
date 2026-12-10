import { ConceptCard } from "@/components/ConceptCard";
import { QueryState } from "@/components/QueryState";
import { ko } from "@/i18n/ko";
import { useMissions } from "@/lib/missions";

/** 개념 도감: 직접 끝낸 미션의 카드만 모인다. */
export function Codex() {
  const { data, isError, refetch } = useMissions();
  if (!data) return <QueryState isError={isError} retry={refetch} />;
  const done = new Set(data.completions.map((c) => c.missionId));

  return (
    <section>
      <h1 className="mb-1 text-[1.25rem] font-semibold">{ko.nav.codex}</h1>
      <p className="mb-4 text-muted">{done.size ? ko.codex.intro : ko.codex.empty}</p>
      {data.tracks
        .filter((t) => t.missions.length > 0)
        .map((track) => {
          const cards = track.missions.filter((m) => done.has(m.id)).flatMap((m) => m.cards);
          const locked = track.missions.flatMap((m) => m.cards).length - cards.length;
          return (
            <section key={track.id} aria-label={track.title} className="mb-6">
              <h2 className="mb-2 text-[1rem] font-semibold">{track.title}</h2>
              <div className="grid items-start gap-3 [grid-template-columns:repeat(auto-fill,minmax(min(20rem,100%),1fr))]">
                {cards.map((c) => (
                  <ConceptCard key={c.id} card={c} />
                ))}
              </div>
              {locked > 0 && <p className="mt-2 text-muted">{ko.codex.locked(locked)}</p>}
            </section>
          );
        })}
    </section>
  );
}
