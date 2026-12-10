import { QueryState } from "@/components/QueryState";
import { Tracks } from "@/components/Tracks";
import { ko } from "@/i18n/ko";
import { useMissions } from "@/lib/missions";

export function Progress() {
  const { data, isError, refetch } = useMissions();

  if (!data) return <QueryState isError={isError} retry={refetch} />;

  return (
    <section>
      <h1 className="mb-4 text-[1.25rem] font-semibold">{ko.nav.progress}</h1>

      <Tracks data={data} />
    </section>
  );
}
