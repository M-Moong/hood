import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useNavigate } from "react-router";
import { QueryState } from "@/components/QueryState";
import { Tracks } from "@/components/Tracks";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { getAppInfo, markIntroSeen, type Overview } from "@/lib/api";
import { nextMission, useMissions } from "@/lib/missions";

export function Home() {
  const { data, isError, refetch } = useMissions();
  const info = useQuery({ queryKey: ["app_info"], queryFn: getAppInfo });

  return (
    <section className="max-w-2xl">
      <h1 className="mb-4 text-[1.25rem] font-semibold">{ko.nav.home}</h1>
      {!data ? (
        <QueryState isError={isError} retry={refetch} />
      ) : !data.introSeen && data.completions.length === 0 ? (
        <Intro data={data} />
      ) : (
        <div className="grid gap-4">
          <Resume data={data} />
          <Tracks data={data} compact />
        </div>
      )}
      {info.data && (
        <p data-testid="app-info" className="mt-4 text-muted">
          {info.data.name} v{info.data.version}
        </p>
      )}
    </section>
  );
}

const face = <img src="/hoodman-icon.svg" alt="HoodMan" className="size-24 shrink-0" />;

/** 첫 실행: HoodMan이 짧게 나타나고 바로 첫 미션으로 간다. */
function Intro({ data }: { data: Overview }) {
  const client = useQueryClient();
  const navigate = useNavigate();
  const first = nextMission(data)?.mission;
  const placement = data.tracks[0]?.missions.find((m) => m.placement);
  const go = useMutation({
    mutationFn: ({ missionId }: { missionId: string }) => markIntroSeen().then(() => missionId),
    // 표시를 저장하지 못해도 시작은 한다(다음 실행에 소개가 한 번 더 나올 뿐이다).
    onSettled: (_data, _error, { missionId }) => {
      void client.invalidateQueries({ queryKey: ["missions"] });
      void navigate(`/missions/${missionId}`);
    },
  });

  return (
    <div className="grid justify-items-start gap-4 rounded-md border border-accent bg-panel p-6">
      {face}
      <div className="text-[1.125rem] leading-relaxed">
        {ko.intro.lines.map((line) => (
          <p key={line}>{line}</p>
        ))}
      </div>
      <div className="flex flex-wrap gap-3">
        {first && (
          <Button size="lg" autoFocus onClick={() => go.mutate({ missionId: first.id })}>
            {ko.intro.start}
          </Button>
        )}
        {placement && (
          <Button
            size="lg"
            variant="outline"
            onClick={() => go.mutate({ missionId: placement.id })}
          >
            {ko.intro.placement}
          </Button>
        )}
      </div>
    </div>
  );
}

function Resume({ data }: { data: Overview }) {
  const next = nextMission(data);
  return (
    <div className="flex flex-wrap items-center gap-4 rounded-md border border-accent bg-panel p-6">
      {face}
      {next ? (
        <div className="min-w-0 flex-1">
          <p className="text-secondary">{next.track.title}</p>
          <h2 className="mb-3 text-[1.5rem] font-semibold">
            {next.mission.title}
            <span className="ml-2 text-[0.875rem] font-normal text-muted">
              {ko.common.minutes(next.mission.minutes)}
            </span>
          </h2>
          <Button asChild size="lg">
            <Link to={`/missions/${next.mission.id}`}>{ko.home.resume}</Link>
          </Button>
        </div>
      ) : (
        <div className="min-w-0 flex-1">
          <p className="mb-3 text-[1rem]">{ko.home.allDone}</p>
          <Button asChild variant="outline">
            <Link to="/missions">{ko.mission.toList}</Link>
          </Button>
        </div>
      )}
    </div>
  );
}
