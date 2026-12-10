import { QueryState } from "@/components/QueryState";
import { Tracks } from "@/components/Tracks";
import { ko } from "@/i18n/ko";
import { useMissions } from "@/lib/missions";

export function Missions() {
  const { data, isError, refetch } = useMissions();
  if (!data) return <QueryState isError={isError} retry={refetch} />;
  return (
    <section className="max-w-2xl">
      <h1 className="mb-1 text-[1.25rem] font-semibold">{ko.nav.missions}</h1>
      <p className="mb-4 text-muted">{ko.mission.safety}</p>
      <Tracks data={data} />
    </section>
  );
}
